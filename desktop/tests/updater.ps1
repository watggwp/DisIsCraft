$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
foreach ($file in Get-ChildItem "$root/src/update_*.ps1") {
    $tokens = $null; $errors = $null
    [System.Management.Automation.Language.Parser]::ParseFile($file.FullName, [ref]$tokens, [ref]$errors) | Out-Null
    if ($errors.Count) { throw "$($file.Name): $errors" }
}
. "$root/src/update_verify.ps1"
function Expect-Rejected {
    param([scriptblock]$Action, [string]$Expected)
    try { & $Action } catch { if ($_ -notmatch $Expected) {throw}; return }
    throw "Expected rejection: $Expected"
}
$node = (Get-Command node.exe).Source
$signature = Get-AuthenticodeSignature -LiteralPath $node
$env:DISISCRAFT_UPDATE_POLICY = 'authenticode'
$env:DISISCRAFT_SIGNER_SHA256 = ''
Expect-Rejected { Assert-ReleaseSignature $node 'v99.0.0' } 'Missing trusted'
$env:DISISCRAFT_SIGNER_SHA256 = '0' * 64
Expect-Rejected { Assert-ReleaseSignature "$root/src/update_download.ps1" 'v99.0.0' } 'Invalid Authenticode'
if ($signature.Status -eq 'Valid' -and $signature.SignatureType -eq 'Authenticode') {
    Expect-Rejected { Assert-ReleaseSignature $node 'v99.0.0' } 'Unexpected signing key'
    $sha = [Security.Cryptography.SHA256]::Create()
    $env:DISISCRAFT_SIGNER_SHA256 = [BitConverter]::ToString($sha.ComputeHash($signature.SignerCertificate.GetPublicKey())).Replace('-','')
    $sha.Dispose()
    Expect-Rejected { Assert-ReleaseSignature $node 'v99.0.0' } 'product or version mismatch'
    Write-Output 'PASS: real signed Node executable rejected for wrong pin and product'
}
# An invalid, missing or conflicting policy must not be interpreted as a checksum build.
$env:DISISCRAFT_UPDATE_POLICY = $null
Expect-Rejected { Assert-UpdatePackage $node 'v99.0.0' } 'Invalid update policy'
$env:DISISCRAFT_UPDATE_POLICY = 'github-sha256'
$env:DISISCRAFT_SIGNER_SHA256 = '1' * 64
Expect-Rejected { Assert-UpdatePackage $node 'v99.0.0' } 'Invalid update policy'
$env:DISISCRAFT_SIGNER_SHA256 = $null
Expect-Rejected { Assert-UpdatePackage $node 'v99.0.0' } 'product or version mismatch'
$env:DISISCRAFT_UPDATE_POLICY = 'authenticode'
Expect-Rejected { Assert-UpdatePackage $node 'v99.0.0' } 'Missing trusted'
$env:DISISCRAFT_SIGNER_SHA256 = '1' * 64
Expect-Rejected { Assert-UpdatePackage "$root/src/update_download.ps1" 'v99.0.0' } 'Invalid Authenticode'
# Exercise network, staging and recovery independently from the certificate chain.
$global:verified = 0
function Assert-ReleaseSignature {
    param($Path,$Tag)
    if (!(Test-Path -LiteralPath $Path) -or $Tag -cne 'v99.0.0') { throw 'Invalid verification inputs' }
    $global:verified++
}
$env:DISISCRAFT_RELEASE_TAG = 'v99.0.0'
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
$original = $env:DISISCRAFT_RELEASE
$release = $original | ConvertFrom-Json
$release.assets[0] | Add-Member NoteProperty digest ('sha256:' + '0' * 64)
$env:DISISCRAFT_RELEASE = $release | ConvertTo-Json -Depth 5 -Compress
Expect-Rejected { & "$root/src/update_download.ps1" } 'digest mismatch'
$release.assets[0].digest = $null
$release.assets[0].size = 3
$env:DISISCRAFT_RELEASE = $release | ConvertTo-Json -Depth 5 -Compress
Expect-Rejected { & "$root/src/update_download.ps1" } 'size mismatch'
$env:DISISCRAFT_RELEASE = $original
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
. "$root/src/update_replace.ps1"
function Wait-Process { param($Id) }
function Start-Process {
    param($FilePath, $WorkingDirectory, [switch]$PassThru)
    [IO.File]::WriteAllLines($launchRecord, @($FilePath, $WorkingDirectory))
    $mock = [pscustomobject]@{ HasExited = $false; Responding = $true; MainWindowHandle = [IntPtr]1 }
    $mock | Add-Member ScriptMethod Refresh { }
    $mock | Add-Member ScriptMethod Dispose { }
    $mock
}
try {
    [IO.File]::WriteAllText($renamed, 'old')
    [IO.File]::WriteAllText($stage, 'new')
    [IO.File]::WriteAllText($checksum, (Get-FileHash -LiteralPath $stage -Algorithm SHA256).Hash)
    $env:DISISCRAFT_TARGET = $renamed
    $env:DISISCRAFT_STAGE = $stage
    $env:DISISCRAFT_UPDATE_SHA256 = (Get-FileHash -LiteralPath $stage).Hash
    $env:DISISCRAFT_PID = $PID
    # Replacing both the staged file and the sidecar cannot change the hash held by Rust.
    [IO.File]::WriteAllText($stage, 'modified')
    [IO.File]::WriteAllText($checksum, (Get-FileHash -LiteralPath $stage).Hash)
    Expect-Rejected { Install-VerifiedRelease $stage $renamed $env:DISISCRAFT_UPDATE_SHA256 $env:DISISCRAFT_RELEASE_TAG } 'SHA256 mismatch'
    if ([IO.File]::ReadAllText($renamed) -cne 'old') { throw 'Changed target after invalid hash' }
    [IO.File]::WriteAllText($stage, 'new')
    # Leave the stale sidecar in place. Installation must use the original in-memory hash.
    & "$root/src/update_install.ps1"
    if ([IO.File]::ReadAllText($renamed) -cne 'new') { throw 'Renamed EXE was not updated' }
    $launch = [IO.File]::ReadAllLines($launchRecord)
    if ($launch[0] -cne $renamed -or $launch[1] -cne $folder) { throw 'Renamed EXE path did not survive restart' }
    if ([IO.File]::Exists($renamed + '.update-backup') -or [IO.File]::Exists($stage)) { throw 'Install files were not cleaned up' }
    if ($global:verified -ne 2) {throw 'Missing signature checks'}
    Write-Output 'PASS: renamed EXE replaced and same path passed for restart (mock launch)'
} finally {
    foreach ($path in @($renamed, $stage, $checksum, $launchRecord, ($renamed + '.update-backup'), (Join-Path $folder 'install.log'))) {
        [IO.File]::Delete($path)
    }
    [IO.Directory]::Delete($folder)
}
