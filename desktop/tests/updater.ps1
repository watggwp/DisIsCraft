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

$folder = Join-Path ([IO.Path]::GetTempPath()) ('DisIsCraft [rename test] ' + [guid]::NewGuid().ToString('N'))
[IO.Directory]::CreateDirectory($folder) | Out-Null
$renamed = Join-Path $folder ("My Bot [1] " + [char]0x0E01 + '.exe')
$stage = Join-Path $folder 'download.exe'
$checksum = Join-Path $folder 'expected.sha256'
$launchRecord = Join-Path $folder 'launched.txt'
function Wait-Process { param($Id) }
function Start-Process {
    param($FilePath, $WorkingDirectory)
    [IO.File]::WriteAllLines($launchRecord, @($FilePath, $WorkingDirectory))
}
try {
    [IO.File]::WriteAllText($renamed, 'old')
    [IO.File]::WriteAllText($stage, 'new')
    [IO.File]::WriteAllText($checksum, (Get-FileHash -LiteralPath $stage -Algorithm SHA256).Hash)
    $env:DISISCRAFT_TARGET = $renamed
    $env:DISISCRAFT_STAGE = $stage
    $env:DISISCRAFT_PID = $PID
    & "$root/src/update_install.ps1"
    if ([IO.File]::ReadAllText($renamed) -cne 'new') { throw 'Renamed EXE was not updated' }
    $launch = [IO.File]::ReadAllLines($launchRecord)
    if ($launch[0] -cne $renamed -or $launch[1] -cne $folder) { throw 'Renamed EXE path did not survive restart' }
    if ([IO.File]::Exists($renamed + '.update-backup') -or [IO.File]::Exists($stage)) { throw 'Install files were not cleaned up' }
    Write-Output 'PASS: renamed EXE replaced and same path passed for restart (mock launch)'
} finally {
    foreach ($path in @($renamed, $stage, $checksum, $launchRecord, ($renamed + '.update-backup'), (Join-Path $folder 'install.log'))) {
        [IO.File]::Delete($path)
    }
    [IO.Directory]::Delete($folder)
}
