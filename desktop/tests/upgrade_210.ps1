# Run from a full checkout in a separate Windows PowerShell process.
# Default mode simulates GitHub. -Live downloads the public release without credentials.
param([switch]$Live, [string]$ExpectedSha256)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$version = 'v2.3.0'
$assetName = 'DisIsCraft-2.3.0-Windows-x64-Native-Portable.exe'
$prefix = "https://github.com/watggwp/DisIsCraft/releases/download/$version/"
$source = "$root/target/release/disiscraft-native.exe"

function Read-PreviousUpdater([string]$Step) {
    $lines = git -C $root show "509c3d1ae1ce0a0363660c8546d3b0c3ccc650b2:desktop/src/update_$Step.ps1"
    if ($LASTEXITCODE) { throw 'Missing 2.1.0 history' }
    return [scriptblock]::Create($lines -join "`n")
}
$check = Read-PreviousUpdater 'check'
$download = Read-PreviousUpdater 'download'
$install = Read-PreviousUpdater 'install'

if (!$Live) {
    $ExpectedSha256 = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash
    function Get-TestRelease {
        $assets = foreach ($file in @($assetName, "$assetName.sha256", 'DisIsCraft.exe', 'DisIsCraft.exe.sha256')) {
            [pscustomobject]@{name=$file; browser_download_url=$prefix+$file; size=([IO.FileInfo]$source).Length}
        }
        [pscustomobject]@{tag_name=$version; draft=$false; prerelease=$false; assets=$assets; body='Test release'}
    }
    function Copy-TestAsset {
        param($Uri, $OutFile, [switch]$UseBasicParsing, $TimeoutSec)
        if ($Uri -ceq "$prefix$assetName.sha256") { [IO.File]::WriteAllText($OutFile, $ExpectedSha256) }
        elseif ($Uri -ceq "$prefix$assetName") { [IO.File]::Copy($source, $OutFile) }
        else { throw "Unexpected URL $Uri" }
    }
    Set-Alias -Scope Local -Name Invoke-RestMethod -Value Get-TestRelease
    Set-Alias -Scope Local -Name Invoke-WebRequest -Value Copy-TestAsset
}
if ($ExpectedSha256 -notmatch '\A[0-9a-fA-F]{64}\z') { throw 'Supply the verified release SHA256 for -Live' }
$env:DISISCRAFT_RELEASE = & $check
if (($env:DISISCRAFT_RELEASE | ConvertFrom-Json).tag_name -cne $version) { throw 'Latest release mismatch' }
$work = [IO.Path]::Combine([IO.Path]::GetTempPath(), "DisIsCraft old client $([guid]::NewGuid())")
[void][IO.Directory]::CreateDirectory($work)
$targetFile = [IO.Path]::Combine($work, 'Renamed [Bot].exe')
$stageDir = $null
try {
    $env:DISISCRAFT_STAGE = (& $download | ConvertFrom-Json).path
    $stageDir = [IO.Path]::GetDirectoryName($env:DISISCRAFT_STAGE)
    if ((Get-FileHash -LiteralPath $env:DISISCRAFT_STAGE).Hash -ne $ExpectedSha256) { throw 'Unexpected binary' }
    [IO.File]::WriteAllText($targetFile, 'Previous install placeholder')
    $env:DISISCRAFT_TARGET = $targetFile
    $env:DISISCRAFT_PID = '2147483646'
    # Never start an executable or touch a real application profile.
    function Test-RestartRequest {
        param($FilePath, $WorkingDirectory)
        if ($FilePath -cne $targetFile -or $WorkingDirectory -cne $work) { throw 'Wrong restart path' }
        $script:restartRequested = $true
    }
    $script:restartRequested = $false
    Set-Alias -Scope Local -Name Start-Process -Value Test-RestartRequest
    & $install
    $info = [Diagnostics.FileVersionInfo]::GetVersionInfo($targetFile)
    if (!$script:restartRequested -or $info.ProductName -cne 'disiscraft-native' -or
        $info.ProductVersion -cne '2.3.0' -or (Get-FileHash -LiteralPath $targetFile).Hash -ne $ExpectedSha256) {
        throw '2.1.0 failed to install the expected 2.3.0 executable'
    }
    "PASS: 2.1.0 check, download, checksum, replace and mock restart for 2.3.0 (live download: $Live)"
} finally {
    [IO.File]::Delete($targetFile)
    [IO.File]::Delete("$targetFile.update-backup")
    [IO.Directory]::Delete($work)
    if ($stageDir -and [IO.Path]::GetFileName($stageDir) -match '^DisIsCraft-update-[a-f0-9]{32}$' -and
        [IO.Path]::GetDirectoryName($stageDir) -eq [IO.Path]::GetTempPath().TrimEnd('\')) {
        foreach ($item in 'DisIsCraft.exe','expected.sha256','install.log') {
            [IO.File]::Delete([IO.Path]::Combine($stageDir,$item))
        }
        [IO.Directory]::Delete($stageDir)
    }
}
