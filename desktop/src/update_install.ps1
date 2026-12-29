$ErrorActionPreference = 'Stop'
$stage = $env:DISISCRAFT_STAGE
$target = $env:DISISCRAFT_TARGET
$backup = $target + '.update-backup'
$log = Join-Path (Split-Path $stage) 'install.log'
try {
    Wait-Process -Id ([int]$env:DISISCRAFT_PID) -ErrorAction SilentlyContinue
    $hash = (Get-Content (Join-Path (Split-Path $stage) 'expected.sha256') -Raw).Trim()
    if ($hash -notmatch '^[a-fA-F0-9]{64}$' -or (Get-FileHash $stage -Algorithm SHA256).Hash -ne $hash) { throw 'SHA256 mismatch' }
    Copy-Item -LiteralPath $target -Destination $backup -Force
    try {
        Copy-Item -LiteralPath $stage -Destination $target -Force
        Start-Process -FilePath $target -WorkingDirectory (Split-Path $target)
    } catch {
        Copy-Item -LiteralPath $backup -Destination $target -Force
        throw
    }
    Remove-Item -LiteralPath $backup -Force
    Remove-Item -LiteralPath $stage -Force
} catch {
    $_ | Out-String | Set-Content -LiteralPath $log
    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.MessageBox]::Show("Update failed. Your previous executable is retained. See $log", 'DisIsCraft update') | Out-Null
}
