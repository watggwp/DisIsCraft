$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
. "$root/src/update_verify.ps1"
. "$root/../.github/windows-package.ps1"
function Assert-Blocked {
    param([scriptblock]$Run, [string]$Why)
    try { & $Run } catch { if ($_.Exception.Message -notlike "*$Why*") { throw }; return }
    throw "Expected rejection for $Why"
}

# No key material is used, even if the caller already has a signing environment.
$env:WINDOWS_SIGNING_PFX = $env:WINDOWS_SIGNING_PASSWORD = $null
$env:DISISCRAFT_SIGNER_SHA256 = $null
$dir = New-Item -ItemType Directory -Path (Join-Path $root "target/signing-check-$([Guid]::NewGuid())")
$file = Join-Path $dir.FullName 'test.exe'
Copy-Item -LiteralPath "$root/target/debug/disiscraft-native.exe" -Destination $file
$tag = 'v' + [Diagnostics.FileVersionInfo]::GetVersionInfo($file).ProductVersion
$hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash
Set-Content -LiteralPath "$file.sha256" -Value ('0'*64)
Assert-Blocked { Protect-WindowsPackage $file $tag } 'checksum mismatch'
Set-Content -LiteralPath "$file.sha256" -Value $hash
Assert-Blocked { Protect-WindowsPackage $file $tag } 'Missing publisher pin'
$env:DISISCRAFT_SIGNER_SHA256 = '0'*64
Assert-Blocked { Protect-WindowsPackage $file $tag } 'Missing signing configuration'
Assert-Blocked { Assert-WindowsPackage $file $tag } 'Invalid Authenticode'
if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $hash) { throw 'Changed unsigned artifact' }
Remove-Item -LiteralPath $file, "$file.sha256"
Remove-Item -LiteralPath $dir.FullName
Write-Output 'PASS Windows packaging rejects hash mismatch, missing configuration and unsigned EXE'
