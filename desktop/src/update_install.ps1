$ErrorActionPreference = 'Stop'
$stage = $env:DISISCRAFT_STAGE
$target = $env:DISISCRAFT_TARGET
$stageDirectory = [IO.Path]::GetDirectoryName($stage)
$log = Join-Path $stageDirectory 'install.log'
try {
    Wait-Process -Id ([int]$env:DISISCRAFT_PID) -ErrorAction SilentlyContinue
    # Use the digest retained by the running app, independent of files in the staging directory.
    $hash = $env:DISISCRAFT_UPDATE_SHA256
    Install-VerifiedRelease -StagePath $stage -TargetPath $target -Hash $hash -ReleaseTag $env:DISISCRAFT_RELEASE_TAG

} catch {
    $_ | Out-String | Set-Content -LiteralPath $log
    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.MessageBox]::Show("Update failed. Your previous executable is retained. See $log", 'DisIsCraft update') | Out-Null
}
