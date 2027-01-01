# Verify the current checksum updater against the built EXE or the public latest release.
# Only the disposable target is replaced. Never launch a downloaded executable.
[CmdletBinding(DefaultParameterSetName='Local')]
param(
    [Parameter(ParameterSetName='Local')][string]$Source,
    [Parameter(ParameterSetName='Live',Mandatory=$true)][switch]$Live,
    [Parameter(ParameterSetName='Live',Mandatory=$true)][ValidatePattern('\A[0-9a-fA-F]{64}\z')][string]$ExpectedSha256,
    [string]$Previous
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$root = Split-Path $PSScriptRoot
. "$root/src/update_verify.ps1"
. "$root/src/update_replace.ps1"
$env:DISISCRAFT_UPDATE_POLICY = 'github-sha256'
$env:DISISCRAFT_SIGNER_SHA256 = $null
if (!$Live) {
    if (!$Source) { $Source = Join-Path $root 'target/debug/disiscraft-native.exe' }
    $exe = Get-Item -LiteralPath $Source
    $version = $exe.VersionInfo.ProductVersion
    $ExpectedSha256 = (Get-FileHash -LiteralPath $exe.FullName -Algorithm SHA256).Hash
    $filename = "DisIsCraft-$version-Windows-x64-Native-Portable.exe"
    $prefix = "https://github.com/watggwp/DisIsCraft/releases/download/v$version/"
    function Invoke-RestMethod {
        param($Uri,$Headers,$TimeoutSec)
        if ($Uri -cne 'https://api.github.com/repos/watggwp/DisIsCraft/releases/latest') { throw 'Unexpected API' }
        [pscustomobject]@{
            tag_name="v$version";draft=$false;prerelease=$false;body='Test release'
            assets=@(
                [pscustomobject]@{name=$filename; browser_download_url=$prefix+$filename; size=$exe.Length; digest="sha256:$ExpectedSha256"}
                [pscustomobject]@{name="$filename.sha256"; browser_download_url="$prefix$filename.sha256"; size=64}
            )
        }
    }
    function Invoke-WebRequest {
        param($Uri,$OutFile,[switch]$UseBasicParsing,$TimeoutSec)
        if ($Uri -ceq "$prefix$filename.sha256") { [IO.File]::WriteAllText($OutFile,$ExpectedSha256) }
        elseif ($Uri -ceq "$prefix$filename") { [IO.File]::Copy($exe.FullName,$OutFile,$false) }
        else { throw 'Unexpected asset URL' }
    }
}
$release = (& "$root/src/update_check.ps1") | ConvertFrom-Json
$env:DISISCRAFT_RELEASE = $release | ConvertTo-Json -Depth 8 -Compress
$tempRoot = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\')
$work = Join-Path $tempRoot ('DisIsCraft-current-' + [guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($work)
$destination = Join-Path $work 'My Bot [rename].exe'
$staged = $null
$script:restarted = $false
function Start-Process {
    param($FilePath,$WorkingDirectory,[switch]$PassThru)
    if ($FilePath -cne $destination -or $WorkingDirectory -cne $work -or !$PassThru) { throw 'Wrong restart location' }
    $script:restarted = $true
    $process = [pscustomobject]@{HasExited=$false; Responding=$true; MainWindowHandle=[IntPtr]1}
    $process | Add-Member ScriptMethod Refresh {}
    $process | Add-Member ScriptMethod Dispose {}
    $process
}
try {
    if ($Previous) { [IO.File]::Copy((Resolve-Path -LiteralPath $Previous).Path,$destination,$false) }
    else { [IO.File]::WriteAllText($destination, 'previous version fixture') }
    $result = (& "$root/src/update_download.ps1") | ConvertFrom-Json
    $staged = $result.path
    if ($result.tag -cne $release.tag_name -or $result.sha256 -ne $ExpectedSha256) { throw 'Wrong staged version or digest' }
    if ((Get-FileHash -LiteralPath $staged).Hash -ne $ExpectedSha256) { throw 'Unexpected staged content' }
    $rejected = $false
    try { Assert-UpdatePackage -Path $staged -Tag 'v0.0.0' } catch {
        if ($_ -notmatch 'product or version mismatch') { throw }
        $rejected = $true
    }
    if (!$rejected) { throw 'Incorrect version accepted' }
    Install-VerifiedRelease -StagePath $staged -TargetPath $destination -Hash $result.sha256 -ReleaseTag $result.tag
    if (!$script:restarted -or (Get-FileHash -LiteralPath $destination).Hash -ne $ExpectedSha256) { throw 'Update failed' }
    if (Test-Path -LiteralPath "$destination.update-backup") { throw 'Stale backup' }
    Write-Output "PASS current updater $($result.tag) SHA256 $ExpectedSha256, live GitHub $Live, real EXE, mock restart"
} finally {
    if ($staged) {
        $dir = [IO.Path]::GetDirectoryName([IO.Path]::GetFullPath($staged))
        if ([IO.Path]::GetFileName($dir) -match '^DisIsCraft-update-[a-f0-9]{32}$' -and
            [IO.Path]::GetDirectoryName($dir) -eq $tempRoot) {
            foreach ($name in 'DisIsCraft.exe','expected.sha256') {
                Remove-Item -LiteralPath (Join-Path $dir $name) -ErrorAction SilentlyContinue
            }
            [IO.Directory]::Delete($dir)
        }
    }
    Remove-Item -LiteralPath $destination,"$destination.update-backup" -ErrorAction SilentlyContinue
    [IO.Directory]::Delete($work)
}
