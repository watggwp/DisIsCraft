import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, unlinkSync, rmdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { publishRelease } from './publish-release.mjs';

for (const variant of ["fresh", "corrupt", "renamed"]) test(`publish uses release ID for drafts (${variant}) and ${variant === "corrupt" ? 'keeps bad checksum private' : 'publishes renamed Windows assets'}`, async () => {
  const corrupt = variant === "corrupt";
  const dir = mkdtempSync(join(tmpdir(), 'DisIsCraft-publish-test-'));
  mkdirSync(join(dir, '.github'));
  const bytes = Buffer.from('mock native exe');
  writeFileSync(join(dir, 'DisIsCraft.exe'), bytes);
  writeFileSync(join(dir, 'DisIsCraft.exe.sha256'), corrupt ? '0'.repeat(64) : createHash('sha256').update(bytes).digest('hex'));
  writeFileSync(join(dir, '.github/release-notes.md'), 'Windows release notes');
  const manifest = {version: '1.0.0', platforms: {'windows-x86_64': {signature: 'mock-signature', url: 'https://github.com/watggwp/DisIsCraft/releases/download/v1.0.0/DisIsCraft_1.0.0_x64-setup.exe'}}};
  manifest.platforms['windows-x86_64-nsis'] = {...manifest.platforms['windows-x86_64']};
  const release = {id: 123, tag_name: 'v1.0.0', draft: true, assets: [
    {id: 1, name: 'latest.json'}, {id: 2, name: 'DisIsCraft_1.0.0_x64-setup.exe'}, {id: 3, name: 'DisIsCraft_1.0.0_x64-setup.exe.sig'},
  ]};
  if (variant === "renamed") {
    release.assets[1].name = 'DisIsCraft-1.0.0-Windows-x64-Tauri-Setup.exe';
    release.assets[2].name = 'DisIsCraft-1.0.0-Windows-x64-Tauri-Setup.exe.sig';
  }
  let nextId = 10;
  const calls = [];
  let uploadedManifest;
  const request = async (url, options) => {
    const u = new URL(url); const path = u.pathname; const method = options.method;
    calls.push([method, path]);
    assert.ok(!path.includes('/tags/'), 'Draft lookup must not use the tag endpoint');
    let result;
    if (method === 'GET' && path.endsWith('/releases/123')) result = structuredClone(release);
    else if (method === 'GET' && path.endsWith('/releases/assets/1')) return new Response(JSON.stringify(manifest));
    else if (method === 'POST' && u.hostname === 'uploads.github.com') {
      result = {id: nextId++, name: u.searchParams.get('name')}; release.assets.push(result);
      if (result.name === 'latest.json') uploadedManifest = JSON.parse(options.body.toString());
    } else if (path.includes('/releases/assets/')) {
      const id = Number(path.split('/').at(-1)); const asset = release.assets.find(a => a.id === id);
      assert.ok(asset, 'Asset exists');
      if (method === 'DELETE') {release.assets = release.assets.filter(a => a.id !== id); return new Response(null, {status: 204});}
      assert.equal(method, 'PATCH'); Object.assign(asset, JSON.parse(options.body)); result = asset;
    } else if (method === 'PATCH' && path.endsWith('/releases/123')) {
      Object.assign(release, JSON.parse(options.body)); result = release;
    } else throw Error(`Unexpected API call: ${method} ${path}`);
    return new Response(JSON.stringify(result), {headers: {'Content-Type': 'application/json'}});
  };
  try {
    const run = () => publishRelease({repo: 'watggwp/DisIsCraft', tag: 'v1.0.0', releaseId: '123', token: 'mock-token', request, dir});
    if (corrupt) {
      await assert.rejects(run); assert.equal(release.draft, true); assert.equal(uploadedManifest, undefined);
    } else {
      await run(); assert.equal(release.draft, false);
      assert.equal(release.body, 'Windows release notes');
      assert.equal(uploadedManifest.platforms['windows-x86_64'].url, 'https://github.com/watggwp/DisIsCraft/releases/download/v1.0.0/DisIsCraft-1.0.0-Windows-x64-Tauri-Setup.exe');
      assert.deepEqual(uploadedManifest.platforms['windows-x86_64-nsis'], uploadedManifest.platforms['windows-x86_64']);
      assert.ok(release.assets.some(a => a.name === 'DisIsCraft-1.0.0-Windows-x64-Native-Portable.exe.sha256'));
      assert.ok(release.assets.every(a => a.name === 'latest.json' || a.name.includes('Windows-x64')));
      assert.equal(JSON.parse(readFileSync(join(dir, 'latest.json'))).version, '1.0.0');
    }
    assert.deepEqual(calls[0], ['GET', '/repos/watggwp/DisIsCraft/releases/123']);
  } finally {
    for (const file of ['DisIsCraft.exe', 'DisIsCraft.exe.sha256', 'latest.json', 'assets.json', '.github/release-notes.md']) {
      try {unlinkSync(join(dir, file));} catch (e) {if (e.code !== 'ENOENT') throw e;}
    }
    rmdirSync(join(dir, '.github')); rmdirSync(dir);
  }
});
