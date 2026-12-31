$ErrorActionPreference = 'Stop'
$stage = $env:DISISCRAFT_STAGE
$target = $env:DISISCRAFT_TARGET
$backup = $target + '.update-backup'
$stageDirectory = [IO.Path]::GetDirectoryName($stage)
$targetDirectory = [IO.Path]::GetDirectoryName($target)
$log = Join-Path $stageDirectory 'install.log'
try {
    Wait-Process -Id ([int]$env:DISISCRAFT_PID) -ErrorAction SilentlyContinue
    $hash = (Get-Content -LiteralPath (Join-Path $stageDirectory 'expected.sha256') -Raw).Trim()
    if ($hash -notmatch '^[a-fA-F0-9]{64}$' -or (Get-FileHash -LiteralPath $stage -Algorithm SHA256).Hash -ne $hash) { throw 'SHA256 mismatch' }
    Assert-ReleaseSignature -Path $stage -Tag $env:DISISCRAFT_RELEASE_TAG
    [IO.File]::Copy($target, $backup, $true)
    try {
        [IO.File]::Copy($stage, $target, $true)
        Start-Process -FilePath $target -WorkingDirectory $targetDirectory
    } catch {
        [IO.File]::Copy($backup, $target, $true)
        throw
    }
    Remove-Item -LiteralPath $backup -Force
    Remove-Item -LiteralPath $stage -Force
} catch {
    $_ | Out-String | Set-Content -LiteralPath $log
    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.MessageBox]::Show("Update failed. Your previous executable is retained. See $log", 'DisIsCraft update') | Out-Null
}
