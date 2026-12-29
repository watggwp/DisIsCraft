import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { releaseName } from './release-names.mjs';
const release = JSON.parse(readFileSync('assets.json', 'utf8'));
const manifest = JSON.parse(readFileSync('latest.json', 'utf8'));
const version = manifest.version;
if (process.env.GITHUB_REF_NAME !== 'v' + version || !release.draft) throw Error('Unexpected release state');
const renamed = new Map(release.assets.map(a => [a.name, releaseName(a.name, version)]));
if (new Set(renamed.values()).size !== renamed.size) throw Error('Duplicate asset names');
for (const entry of Object.values(manifest.platforms)) {
  const url = new URL(entry.url);
  const prefix = `/${process.env.GITHUB_REPOSITORY}/releases/download/v${version}/`;
  if (url.origin !== 'https://github.com' || !url.pathname.startsWith(prefix)) throw Error('Unexpected updater URL');
  const name = decodeURIComponent(url.pathname.slice(prefix.length));
  const target = renamed.get(name);
  if (!target) throw Error('Missing updater asset: ' + name);
  entry.url = `https://github.com${prefix}${target}`;
}
for (const asset of release.assets) {
  const name = renamed.get(asset.name);
  if (asset.name !== name) {
    execFileSync('gh', ['api', '--method', 'PATCH', `repos/${process.env.GITHUB_REPOSITORY}/releases/assets/${asset.id}`, '-f', `name=${name}`], {stdio: ['ignore', 'ignore', 'inherit']});
    asset.name = name;
  }
}
writeFileSync('latest.json', JSON.stringify(manifest, null, 2));
writeFileSync('assets.json', JSON.stringify(release, null, 2));
