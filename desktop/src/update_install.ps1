$ErrorActionPreference = 'Stop'
$stage = $env:DISISCRAFT_STAGE
$target = $env:DISISCRAFT_TARGET
$stageDirectory = [IO.Path]::GetDirectoryName($stage)
$log = Join-Path $stageDirectory 'install.log'
try {
    Wait-Process -Id ([int]$env:DISISCRAFT_PID) -ErrorAction SilentlyContinue
    $hash = (Get-Content -LiteralPath (Join-Path $stageDirectory 'expected.sha256') -Raw).Trim()
    Install-VerifiedRelease -StagePath $stage -TargetPath $target -Hash $hash -ReleaseTag $env:DISISCRAFT_RELEASE_TAG

} catch {
    $_ | Out-String | Set-Content -LiteralPath $log
    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.MessageBox]::Show("Update failed. Your previous executable is retained. See $log", 'DisIsCraft update') | Out-Null
}
