$ErrorActionPreference='Stop'
[Console]::OutputEncoding=New-Object System.Text.UTF8Encoding
Add-Type -AssemblyName System.Windows.Forms
if ($env:DISISCRAFT_SAVE -eq '1') {
    $d=New-Object System.Windows.Forms.SaveFileDialog
    $d.FileName='DisIsCraft-profiles.json'
    $d.OverwritePrompt=$true
} else { $d=New-Object System.Windows.Forms.OpenFileDialog; $d.CheckFileExists=$true }
$d.Filter='DisIsCraft profiles (*.json)|*.json'
$d.DefaultExt='json'
try { if ($d.ShowDialog() -eq 'OK') { [Console]::Write($d.FileName) } } finally { $d.Dispose() }
