$ErrorActionPreference = 'Stop'
$expected = '5A1C559BB539583C8A1FD99D1C5B9491E5E14478C9CD2BD0970D5C3096CC9EF8'
$url = 'https://raw.githubusercontent.com/google/fonts/8b0a1d0f5983c89bc2b93f1b5fb55f9e252744b5/ofl/notosansthai/NotoSansThai%5Bwdth,wght%5D.ttf'
$file = Join-Path $env:OUT_DIR 'NotoSansThai.ttf'
if ((Test-Path -LiteralPath $file) -and (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -eq $expected) { return }
$tmp = "$file.$([Guid]::NewGuid()).tmp"
try {
    if ($env:DISISCRAFT_THAI_FONT) {
        Copy-Item -LiteralPath $env:DISISCRAFT_THAI_FONT -Destination $tmp
    } else {
        Invoke-WebRequest $url -UseBasicParsing -OutFile $tmp -TimeoutSec 60
    }
    if ((Get-FileHash -LiteralPath $tmp -Algorithm SHA256).Hash -ne $expected) {
        throw 'Noto Sans Thai SHA256 mismatch'
    }
    Move-Item -LiteralPath $tmp -Destination $file -Force
} finally {
    if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp }
}
