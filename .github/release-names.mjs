export function releaseName(name, version) {
  const prefix = `DisIsCraft-${version}-`;
  if (name === 'latest.json') return name;
  if (name.endsWith('.sig')) return releaseName(name.slice(0, -4), version) + '.sig';
  if (name === 'DisIsCraft.exe') return prefix + 'Windows-x64-Native-Portable.exe';
  if (name === 'DisIsCraft.exe.sha256') return prefix + 'Windows-x64-Native-Portable.exe.sha256';
  if (name === 'DisIsCraft-Portable.exe') return prefix + 'Windows-x64-Tauri-Portable-WebView2.exe';
  if (name === `DisIsCraft_${version}_x64-setup.exe`) return prefix + 'Windows-x64-Tauri-Setup.exe';
  if (name === `DisIsCraft_${version}_amd64.AppImage`) return prefix + 'Linux-x64-Tauri-Portable.AppImage';
  if (name === `DisIsCraft_${version}_universal.dmg`) return prefix + 'macOS-universal-Tauri-Installer.dmg';
  if (name === 'DisIsCraft_universal.app.tar.gz') return prefix + 'macOS-universal-Tauri-Update.app.tar.gz';
  // Already renamed assets make a rerun safe.
  if (name.startsWith(prefix) && !/[\\/]/.test(name)) return name;
  throw new Error('Unexpected release asset: ' + name);
}
