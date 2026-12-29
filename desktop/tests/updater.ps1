$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
foreach ($file in Get-ChildItem "$root/src/update_*.ps1") {
    $tokens = $null; $errors = $null
    [System.Management.Automation.Language.Parser]::ParseFile($file.FullName, [ref]$tokens, [ref]$errors) | Out-Null
    if ($errors.Count) { throw "$($file.Name): $errors" }
}
function Invoke-RestMethod { [pscustomobject]@{tag_name='v99.0.0';body='mock release';assets=@();draft=$false;prerelease=$false} }
$r = (& "$root/src/update_check.ps1") | ConvertFrom-Json
if ($r.tag_name -ne 'v99.0.0') { throw 'Check failed' }
$prefix = 'https://github.com/watggwp/DisIsCraft/releases/download/v99.0.0/'
$env:DISISCRAFT_RELEASE = @{tag_name='v99.0.0';assets=@(@{name='DisIsCraft-99.0.0-Windows-x64-Native-Portable.exe';size=2;browser_download_url=$prefix+'DisIsCraft-99.0.0-Windows-x64-Native-Portable.exe'},@{name='DisIsCraft-99.0.0-Windows-x64-Native-Portable.exe.sha256';size=64;browser_download_url=$prefix+'DisIsCraft-99.0.0-Windows-x64-Native-Portable.exe.sha256'})} | ConvertTo-Json -Depth 5 -Compress
$global:disiscraftTestCorrupt = $false
function Invoke-WebRequest {
    param($Uri,$OutFile,[switch]$UseBasicParsing,$TimeoutSec)
    if ($Uri.EndsWith('.sha256')) {
        $sha = [Security.Cryptography.SHA256]::Create()
        $hash = [BitConverter]::ToString($sha.ComputeHash([byte[]](77,90))).Replace('-','')
        [IO.File]::WriteAllText($OutFile,$hash)
        $sha.Dispose()
    } else { [IO.File]::WriteAllBytes($OutFile, [byte[]](77, $(if ($global:disiscraftTestCorrupt) { 0 } else { 90 }))) }
}
$result = (& "$root/src/update_download.ps1") | ConvertFrom-Json
if (!(Test-Path -LiteralPath $result.path)) { throw 'Staged file missing' }
Remove-Item -LiteralPath $result.path
Remove-Item -LiteralPath (Join-Path (Split-Path $result.path) 'expected.sha256')
Remove-Item -LiteralPath (Split-Path $result.path)
$global:disiscraftTestCorrupt = $true
$rejected = $false
try { & "$root/src/update_download.ps1" | Out-Null } catch { if ($_ -notmatch 'SHA256 mismatch') { throw }; $rejected = $true }
if (!$rejected) { throw 'Corrupt download accepted' }
$env:DISISCRAFT_RELEASE = $env:DISISCRAFT_RELEASE.Replace('https://github.com/', 'https://example.com/')
$rejected = $false
try { & "$root/src/update_download.ps1" | Out-Null } catch { if ($_ -notmatch 'invalid asset') { throw }; $rejected = $true }
if (!$rejected) { throw 'Untrusted URL accepted' }
Write-Output 'PASS: script parsing, mocked release check, valid download, corrupt download rejection, URL rejection'
