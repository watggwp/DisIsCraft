import { readFileSync, writeFileSync } from 'node:fs'
import { createHash } from 'node:crypto'

const manifest = JSON.parse(readFileSync('latest.json', 'utf8'))
const release = JSON.parse(readFileSync('assets.json', 'utf8'))
const tag = process.env.GITHUB_REF_NAME
if (!release.draft || tag !== 'v' + manifest.version) throw Error('Unexpected release version or state')
const names = new Set(release.assets.map(asset => asset.name))
if (![...names].some(name => name.endsWith('.dmg'))) throw Error('Missing macOS installer')
const native = 'DisIsCraft-' + manifest.version + '-Windows-x64-Native-Portable.exe'
if (!names.has(native) || !names.has(native + '.sha256')) throw Error('Missing native portable or checksum')
const expected = readFileSync('DisIsCraft.exe.sha256', 'utf8').trim()
const actual = createHash('sha256').update(readFileSync('DisIsCraft.exe')).digest('hex')
if (!/^[a-fA-F0-9]{64}$/.test(expected) || actual !== expected.toLowerCase()) throw Error('Native checksum mismatch')
const platforms = manifest.platforms
const universal = Object.entries(platforms).find(([key]) => key.startsWith('darwin-'))?.[1]
// Both macOS architectures are built into the same application bundle.
for (const arch of ['aarch64', 'x86_64']) platforms['darwin-' + arch] ??= universal
for (const [key, suffix] of Object.entries({
  'windows-x86_64': '.exe', 'linux-x86_64': '.AppImage',
  'darwin-aarch64': '.app.tar.gz', 'darwin-x86_64': '.app.tar.gz',
})) {
  const entry = platforms[key]
  if (!entry?.signature?.trim()) throw Error('Missing signed update for ' + key)
  const url = new URL(entry.url)
  const prefix = '/' + process.env.GITHUB_REPOSITORY + '/releases/download/' + tag + '/'
  if (url.origin !== 'https://github.com' || !url.pathname.startsWith(prefix)) throw Error('Invalid update URL for ' + key)
  const file = decodeURIComponent(url.pathname.slice(prefix.length))
  if (!file.endsWith(suffix) || !names.has(file) || !names.has(file + '.sig')) throw Error('Missing release asset for ' + key)
}
writeFileSync('latest.json', JSON.stringify(manifest, null, 2))
