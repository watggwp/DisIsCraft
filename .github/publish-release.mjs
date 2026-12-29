import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { releaseName } from './release-names.mjs';

// The Actions token is provided expressly for this release job. Never print it.
export async function publishRelease({repo, tag, releaseId, token, request = fetch, dir = process.cwd()}) {
  if (!/^[\w.-]+\/[\w.-]+$/.test(repo) || !/^v\d+\.\d+\.\d+$/.test(tag) || !/^\d+$/.test(String(releaseId)) || !token) throw Error('Missing or invalid release configuration');
  const base = `https://api.github.com/repos/${repo}`;
  const uploadBase = `https://uploads.github.com/repos/${repo}/releases/${releaseId}/assets`;
  const call = async (url, method = 'GET', body, binary = false) => {
    const headers = {Authorization: `Bearer ${token}`, 'User-Agent': 'DisIsCraft-release', Accept: binary ? 'application/octet-stream' : 'application/vnd.github+json'};
    if (body) headers['Content-Type'] = Buffer.isBuffer(body) ? 'application/octet-stream' : 'application/json';
    const response = await request(url, {method, headers, body: body && (Buffer.isBuffer(body) ? body : JSON.stringify(body)), signal: AbortSignal.timeout(120000)});
    if (!response.ok) throw Error(`${method} ${new URL(url).pathname}: HTTP ${response.status}`);
    if (binary) return Buffer.from(await response.arrayBuffer());
    return response.status === 204 ? null : response.json();
  };
  let release = await call(`${base}/releases/${releaseId}`);
  const version = tag.slice(1);
  if (!release.draft || release.tag_name !== tag || release.id !== Number(releaseId)) throw Error('Unexpected release ID, tag or state');
  const manifestAsset = release.assets.find(a => a.name === 'latest.json');
  if (!manifestAsset) throw Error('Draft is missing latest.json');
  const manifest = JSON.parse((await call(`${base}/releases/assets/${manifestAsset.id}`, 'GET', undefined, true)).toString('utf8'));
  if (manifest.version !== version) throw Error('Updater version mismatch');
  // Validate all existing names before changing any remote assets.
  for (const asset of release.assets) releaseName(asset.name, version);
  const nativeBytes = readFileSync(join(dir, 'DisIsCraft.exe'));
  const checksum = readFileSync(join(dir, 'DisIsCraft.exe.sha256'), 'utf8').trim();
  if (!/^[a-fA-F0-9]{64}$/.test(checksum) || createHash('sha256').update(nativeBytes).digest('hex') !== checksum.toLowerCase()) throw Error('Native checksum mismatch');
  for (const source of ['DisIsCraft.exe', 'DisIsCraft.exe.sha256']) {
    const name = releaseName(source, version);
    const existing = release.assets.find(a => a.name === name);
    if (existing) await call(`${base}/releases/assets/${existing.id}`, 'DELETE');
    const asset = await call(`${uploadBase}?name=${encodeURIComponent(name)}`, 'POST', readFileSync(join(dir, source)));
    release.assets = release.assets.filter(a => a.name !== name); release.assets.push(asset);
  }
  const renamed = new Map(release.assets.map(a => [a.name, releaseName(a.name, version)]));
  if (new Set(renamed.values()).size !== renamed.size) throw Error('Duplicate asset names');
  for (const entry of Object.values(manifest.platforms)) {
    const url = new URL(entry.url);
    const prefix = `/${repo}/releases/download/${tag}/`;
    if (url.origin !== 'https://github.com' || !url.pathname.startsWith(prefix)) throw Error('Unexpected updater URL');
    const original = decodeURIComponent(url.pathname.slice(prefix.length));
    const name = renamed.get(original) ?? releaseName(original, version);
    if (!release.assets.some(a => renamed.get(a.name) === name)) throw Error('Updater asset is missing');
    entry.url = `https://github.com${prefix}${name}`;
  }
  for (const asset of release.assets) {
    const name = renamed.get(asset.name);
    if (name !== asset.name) await call(`${base}/releases/assets/${asset.id}`, 'PATCH', {name});
    asset.name = name;
  }
  writeFileSync(join(dir, 'latest.json'), JSON.stringify(manifest, null, 2));
  writeFileSync(join(dir, 'assets.json'), JSON.stringify(release));
  execFileSync(process.execPath, [fileURLToPath(new URL('./verify-release.mjs', import.meta.url))], {
    cwd: dir, env: {...process.env, GITHUB_REPOSITORY: repo, GITHUB_REF_NAME: tag}, stdio: 'pipe',
  });
  await call(`${base}/releases/assets/${manifestAsset.id}`, 'DELETE');
  await call(`${uploadBase}?name=latest.json`, 'POST', readFileSync(join(dir, 'latest.json')));
  const body = readFileSync(join(dir, '.github/release-notes.md'), 'utf8').replace(/^\uFEFF/, '');
  await call(`${base}/releases/${releaseId}`, 'PATCH', {body, draft: false});
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  publishRelease({repo: process.env.GITHUB_REPOSITORY, tag: process.env.GITHUB_REF_NAME, releaseId: process.env.RELEASE_ID, token: process.env.GH_TOKEN})
    .then(() => console.log('Windows release published and updater manifest verified'))
    .catch(error => { console.error(error.message); process.exitCode = 1; });
}
