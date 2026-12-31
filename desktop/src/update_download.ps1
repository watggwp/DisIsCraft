$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$r = $env:DISISCRAFT_RELEASE | ConvertFrom-Json
if ($r.tag_name -notmatch '^v\d+\.\d+\.\d+$') { throw 'Invalid tag' }
$prefix = "https://github.com/watggwp/DisIsCraft/releases/download/$($r.tag_name)/"
$filename = "DisIsCraft-$($r.tag_name.Substring(1))-Windows-x64-Native-Portable.exe"
foreach ($name in @($filename, ($filename + '.sha256'))) {
    $assets = @($r.assets | Where-Object name -CEQ $name)
    if ($assets.Count -ne 1 -or $assets[0].browser_download_url -cne ($prefix + $name)) { throw "Missing or invalid asset: $name" }
    $limit = if ($name.EndsWith('.sha256')) { 1024 } else { 134217728 }
    if ($assets[0].size -lt 1 -or $assets[0].size -gt $limit) { throw 'Asset too large' }
}
$target = [IO.Path]::Combine([IO.Path]::GetTempPath(), 'DisIsCraft-update-' + [guid]::NewGuid().ToString('N'))
[IO.Directory]::CreateDirectory($target) | Out-Null
try {
    Invoke-WebRequest ($prefix + $filename + '.sha256') -UseBasicParsing -TimeoutSec 30 -OutFile "$target\expected.sha256"
    $hash = (Get-Content "$target\expected.sha256" -Raw).Trim()
    if ($hash -notmatch '^[a-fA-F0-9]{64}$') { throw 'Invalid SHA256' }
    Invoke-WebRequest ($prefix + $filename) -UseBasicParsing -TimeoutSec 300 -OutFile "$target\DisIsCraft.exe"
    if ((Get-FileHash "$target\DisIsCraft.exe" -Algorithm SHA256).Hash -ne $hash) { throw 'SHA256 mismatch' }
    Assert-ReleaseSignature -Path "$target\DisIsCraft.exe" -Tag $r.tag_name
    @{path="$target\DisIsCraft.exe"} | ConvertTo-Json -Compress
} catch {
    foreach ($file in @('DisIsCraft.exe', 'expected.sha256')) {
        Remove-Item -LiteralPath (Join-Path $target $file) -Force -ErrorAction SilentlyContinue
    }
    Remove-Item -LiteralPath $target -Force -ErrorAction SilentlyContinue
    throw
}
