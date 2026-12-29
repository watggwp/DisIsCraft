import { test } from 'node:test';
import assert from 'node:assert/strict';
import { releaseName } from './release-names.mjs';
test('release names describe OS, architecture and package and retain signature pairs', () => {
  const cases = {
    'DisIsCraft.exe': 'Windows-x64-Native-Portable.exe',
    'DisIsCraft.exe.sha256': 'Windows-x64-Native-Portable.exe.sha256',
    'DisIsCraft_0.3.0_x64-setup.exe': 'Windows-x64-Tauri-Setup.exe',
    'DisIsCraft_0.3.0_amd64.AppImage': 'Linux-x64-Tauri-Portable.AppImage',
    'DisIsCraft_0.3.0_universal.dmg': 'macOS-universal-Tauri-Installer.dmg',
    'DisIsCraft_universal.app.tar.gz': 'macOS-universal-Tauri-Update.app.tar.gz',
    'DisIsCraft-Portable.exe': 'Windows-x64-Tauri-Portable-WebView2.exe',
  };
  for (const [original, suffix] of Object.entries(cases)) {
    const expected = 'DisIsCraft-0.3.0-' + suffix;
    assert.equal(releaseName(original, '0.3.0'), expected);
    assert.equal(releaseName(expected, '0.3.0'), expected);
    if (!original.endsWith('.sha256')) assert.equal(releaseName(original + '.sig', '0.3.0'), expected + '.sig');
  }
  assert.equal(releaseName('latest.json', '0.3.0'), 'latest.json');
  assert.throws(() => releaseName('surprise.exe', '0.3.0'));
});

import { mkdtempSync, writeFileSync, unlinkSync, rmdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
test('release verifier accepts renamed manifest and rejects missing native checksum', () => {
  const dir = mkdtempSync(join(tmpdir(), 'DisIsCraft-release-test-'));
  const repo = 'watggwp/DisIsCraft';
  const prefix = `https://github.com/${repo}/releases/download/v0.3.0/`;
  const platforms = {};
  const assets = [];
  for (const [key, original] of Object.entries({
    'windows-x86_64': 'DisIsCraft_0.3.0_x64-setup.exe',
    'linux-x86_64': 'DisIsCraft_0.3.0_amd64.AppImage',
    'darwin-aarch64': 'DisIsCraft_universal.app.tar.gz',
  })) {
    const name = releaseName(original, '0.3.0');
    assets.push({name}, {name: name + '.sig'});
    platforms[key] = {signature: 'mock-signature', url: prefix + name};
  }
  assets.push({name: releaseName('DisIsCraft_0.3.0_universal.dmg', '0.3.0')});
  assets.push({name: releaseName('DisIsCraft.exe', '0.3.0')});
  assets.push({name: releaseName('DisIsCraft.exe.sha256', '0.3.0')});
  const bytes = Buffer.from('mock executable');
  const write = (name, data) => writeFileSync(join(dir, name), data);
  const verify = () => spawnSync(process.execPath, [fileURLToPath(new URL('./verify-release.mjs', import.meta.url))], {
    cwd: dir, env: {...process.env, GITHUB_REF_NAME: 'v0.3.0', GITHUB_REPOSITORY: repo}, encoding: 'utf8',
  });
  try {
    write('DisIsCraft.exe', bytes);
    write('DisIsCraft.exe.sha256', createHash('sha256').update(bytes).digest('hex'));
    write('latest.json', JSON.stringify({version: '0.3.0', platforms}));
    write('assets.json', JSON.stringify({draft: true, assets}));
    const good = verify();
    assert.equal(good.status, 0, good.stderr);
    assets.pop();
    write('assets.json', JSON.stringify({draft: true, assets}));
    assert.notEqual(verify().status, 0);
  } finally {
    for (const name of ['DisIsCraft.exe','DisIsCraft.exe.sha256','latest.json','assets.json']) unlinkSync(join(dir, name));
    rmdirSync(dir);
  }
});
