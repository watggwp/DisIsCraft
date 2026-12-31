# Windows desktop session, Python Playwright + Chromium required. No live bot profiles.
$ErrorActionPreference = 'Stop'
$desktop = Split-Path $PSScriptRoot
$after = Join-Path $desktop 'target/review-after'
$light = Join-Path $desktop 'target/review-cloud'
$env:DISISCRAFT_SCREENSHOTS = $after
cargo test --locked --manifest-path "$desktop/Cargo.toml" windows_screenshots -- --ignored --nocapture
if ($LASTEXITCODE) { throw 'Native screenshots failed' }
$env:DISISCRAFT_PREVIEW_LIGHT = $null
python "$PSScriptRoot/lan_layout.py" $after
if ($LASTEXITCODE) { throw 'LAN Pine failed' }
$env:DISISCRAFT_PREVIEW_LIGHT = '1'
python "$PSScriptRoot/lan_layout.py" $light
if ($LASTEXITCODE) { throw 'LAN Cloud failed' }
$env:DISISCRAFT_PREVIEW_LIGHT = $null
if ((Get-ChildItem -LiteralPath $after -Filter 'native-*.png').Count -ne 56) {
    throw 'Incomplete native screenshot matrix'
}
Write-Output "Review $after and $light"
