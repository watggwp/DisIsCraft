$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$r = $env:DISISCRAFT_RELEASE | ConvertFrom-Json
if ($r.draft -or $r.prerelease -or $r.tag_name -cnotmatch '\Av[0-9]+\.[0-9]+\.[0-9]+\z') { throw 'Invalid tag' }
$prefix = "https://github.com/watggwp/DisIsCraft/releases/download/$($r.tag_name)/"
$filename = "DisIsCraft-$($r.tag_name.Substring(1))-Windows-x64-Native-Portable.exe"
foreach ($name in @($filename, ($filename + '.sha256'))) {
    $assets = @($r.assets | Where-Object name -CEQ $name)
    if ($assets.Count -ne 1 -or $assets[0].browser_download_url -cne ($prefix + $name)) { throw "Missing or invalid asset: $name" }
    if ($name -ceq $filename) { $exeAsset = $assets[0] }
    $limit = if ($name.EndsWith('.sha256')) { 1024 } else { 134217728 }
    if ($assets[0].size -lt 1 -or $assets[0].size -gt $limit) { throw 'Asset too large' }
}
$target = [IO.Path]::Combine([IO.Path]::GetTempPath(), 'DisIsCraft-update-' + [guid]::NewGuid().ToString('N'))
[IO.Directory]::CreateDirectory($target) | Out-Null
try {
    Invoke-WebRequest ($prefix + $filename + '.sha256') -UseBasicParsing -TimeoutSec 30 -OutFile "$target\expected.sha256"
    if ((Get-Item -LiteralPath "$target\expected.sha256").Length -gt 1024) { throw 'Invalid SHA256 file size' }
    $hash = (Get-Content -LiteralPath "$target\expected.sha256" -Raw).Trim()
    if ($hash -notmatch '^[a-fA-F0-9]{64}$') { throw 'Invalid SHA256' }
    if ($exeAsset.digest -and $exeAsset.digest -ne "sha256:$hash") { throw 'Release digest mismatch' }
    Invoke-WebRequest ($prefix + $filename) -UseBasicParsing -TimeoutSec 300 -OutFile "$target\DisIsCraft.exe"
    if ((Get-Item -LiteralPath "$target\DisIsCraft.exe").Length -ne $exeAsset.size) { throw 'Release size mismatch' }
    if ((Get-FileHash -LiteralPath "$target\DisIsCraft.exe" -Algorithm SHA256).Hash -ne $hash) { throw 'SHA256 mismatch' }
    Assert-UpdatePackage -Path "$target\DisIsCraft.exe" -Tag $r.tag_name
    @{path="$target\DisIsCraft.exe";sha256=$hash;tag=$r.tag_name} | ConvertTo-Json -Compress
} catch {
    foreach ($file in @('DisIsCraft.exe', 'expected.sha256')) {
        Remove-Item -LiteralPath (Join-Path $target $file) -Force -ErrorAction SilentlyContinue
    }
    Remove-Item -LiteralPath $target -Force -ErrorAction SilentlyContinue
    throw
}
