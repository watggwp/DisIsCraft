import { readFileSync, writeFileSync } from 'node:fs'
import { createHash } from 'node:crypto'

const manifest = JSON.parse(readFileSync('latest.json', 'utf8'))
const release = JSON.parse(readFileSync('assets.json', 'utf8'))
const tag = process.env.GITHUB_REF_NAME
if (!release.draft || tag !== 'v' + manifest.version) throw Error('Unexpected release version or state')
const names = new Set(release.assets.map(asset => asset.name))
const native = 'DisIsCraft-' + manifest.version + '-Windows-x64-Native-Portable.exe'
if (!names.has(native) || !names.has(native + '.sha256')) throw Error('Missing native portable or checksum')
const expected = readFileSync('DisIsCraft.exe.sha256', 'utf8').trim()
const actual = createHash('sha256').update(readFileSync('DisIsCraft.exe')).digest('hex')
if (!/^[a-fA-F0-9]{64}$/.test(expected) || actual !== expected.toLowerCase()) throw Error('Native checksum mismatch')
const platforms = manifest.platforms
const requiredPlatform = 'windows-x86_64'
const allowedPlatforms = new Set([requiredPlatform, 'windows-x86_64-nsis'])
if (!Object.hasOwn(platforms, requiredPlatform)) throw Error('Missing Windows x64 update')
const installer = 'DisIsCraft-' + manifest.version + '-Windows-x64-Tauri-Setup.exe'
for (const [key, entry] of Object.entries(platforms)) {
  if (!allowedPlatforms.has(key)) throw Error('Unexpected updater platform: ' + key)
  if (!entry?.signature?.trim()) throw Error('Missing signed update for ' + key)
  const url = new URL(entry.url)
  const prefix = '/' + process.env.GITHUB_REPOSITORY + '/releases/download/' + tag + '/'
  if (url.origin !== 'https://github.com' || !url.pathname.startsWith(prefix)) throw Error('Invalid update URL for ' + key)
  const file = decodeURIComponent(url.pathname.slice(prefix.length))
  if (file !== installer || !names.has(file) || !names.has(file + '.sig')) throw Error('Missing signed Windows installer for ' + key)
}
writeFileSync('latest.json', JSON.stringify(manifest, null, 2))
