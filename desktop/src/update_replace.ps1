function Install-VerifiedRelease {
    param([string]$StagePath, [string]$TargetPath, [string]$Hash, [string]$ReleaseTag)
    $backup = $TargetPath + '.update-backup'
    if ([IO.File]::Exists($backup)) { throw "Recovery copy already exists: $backup" }
    if ($Hash -notmatch '\A[a-fA-F0-9]{64}\z') { throw 'Invalid SHA256' }
    $directory = [IO.Path]::GetDirectoryName($TargetPath)
    $candidate = [IO.Path]::Combine($directory, 'DisIsCraft-' + [guid]::NewGuid().ToString('N') + '.exe')
    # Validate the actual same-volume file that will replace the running binary.
    [IO.File]::Copy($StagePath, $candidate, $false)
    try {
        if ((Get-FileHash -LiteralPath $candidate -Algorithm SHA256).Hash -ne $Hash) { throw 'SHA256 mismatch' }
        Assert-ReleaseSignature -Path $candidate -Tag $ReleaseTag
        [IO.File]::Replace($candidate, $TargetPath, $backup)
    } finally {
        if ([IO.File]::Exists($candidate)) { [IO.File]::Delete($candidate) }
    }
    $child = $null
    try {
        $child = Start-Process -FilePath $TargetPath -WorkingDirectory $directory -PassThru
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $ready = 0
        while ($clock.Elapsed.TotalSeconds -lt 30) {
            Start-Sleep -Milliseconds 250
            $child.Refresh()
            if ($child.HasExited) { throw 'Updated application exited during startup' }
            if ($child.MainWindowHandle -ne [IntPtr]::Zero -and $child.Responding) {
                $ready++
                if ($ready -ge 12) { break }
            } else { $ready = 0 }
        }
        if ($ready -lt 12) { throw 'Updated application did not open a responsive window' }
    } catch {
        if ($null -ne $child -and !$child.HasExited) {
            [void]$child.CloseMainWindow()
            if (!$child.WaitForExit(3000)) { $child.Kill(); $child.WaitForExit() }
        }
        [IO.File]::Copy($backup, $TargetPath, $true)
        if ((Get-FileHash -LiteralPath $backup).Hash -eq (Get-FileHash -LiteralPath $TargetPath).Hash) {
            [IO.File]::Delete($backup)
        }
        throw
    } finally {
        if ($null -ne $child) { $child.Dispose() }
    }
    [IO.File]::Delete($backup)
    [IO.File]::Delete($StagePath)
}
