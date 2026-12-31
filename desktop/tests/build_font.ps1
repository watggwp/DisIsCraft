# Run in a fresh Windows PowerShell process after the desktop Cargo build.
$ErrorActionPreference = 'Stop'
$desktop = Split-Path $PSScriptRoot
$script = Join-Path $desktop 'build_font.ps1'
$font = Get-ChildItem -LiteralPath "$desktop/target/debug/build" -Recurse -Filter NotoSansThai.ttf -File |
    Select-Object -First 1
if (!$font) { throw 'Build the desktop crate first to obtain the pinned font' }
$dir = [IO.Path]::Combine([IO.Path]::GetTempPath(), "DisIsCraft font $([guid]::NewGuid())")
$file = [IO.Path]::Combine($dir, 'NotoSansThai.ttf')
$bad = [IO.Path]::Combine($dir, 'bad.ttf')
[void][IO.Directory]::CreateDirectory($dir)
try {
    # Match runners where the file cmdlets work but Get-FileHash is missing.
    Remove-Module Microsoft.PowerShell.Utility -ErrorAction SilentlyContinue
    $PSModuleAutoLoadingPreference = 'None'
    if (Get-Command Get-FileHash -ErrorAction SilentlyContinue) { throw 'Expected no Get-FileHash' }
    $env:OUT_DIR = $dir
    $env:DISISCRAFT_THAI_FONT = $font.FullName
    & $script
    if (![IO.File]::Exists($file)) { throw 'Offline font missing' }

    [IO.File]::WriteAllText($bad, 'invalid')
    $env:DISISCRAFT_THAI_FONT = $bad
    & $script # A valid cache should be sufficient even if the source is now bad.
    [IO.File]::WriteAllText($file, 'stale')
    try {
        & $script
        throw 'Accepted a corrupt font'
    } catch {
        if ($_.Exception.Message -ne 'Noto Sans Thai SHA256 mismatch') { throw }
    }
    if ([IO.File]::ReadAllText($file) -ne 'stale' -or [IO.Directory]::GetFiles($dir, '*.tmp').Length) {
        throw 'Invalid input replaced the cache or left a temporary file'
    }
    $env:DISISCRAFT_THAI_FONT = $font.FullName
    & $script
    if (![Linq.Enumerable]::SequenceEqual([IO.File]::ReadAllBytes($file), [IO.File]::ReadAllBytes($font.FullName))) {
        throw 'Failed to repair the cached font'
    }
    'PASS: pinned offline font, cache hit, invalid SHA256 rejection and cache repair without Get-FileHash'
} finally {
    [IO.File]::Delete($bad)
    [IO.File]::Delete($file)
    [IO.Directory]::Delete($dir)
}
