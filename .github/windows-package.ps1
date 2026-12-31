# Signing runs only inside the protected publish environment, after the build.
$ErrorActionPreference = 'Stop'
function Assert-ArtifactHash {
    param([string]$Path)
    $expected = (Get-Content -LiteralPath "$Path.sha256" -Raw).Trim()
    if ($expected -notmatch '\A[0-9a-fA-F]{64}\z' -or (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash -ne $expected) {
        throw 'Native checksum mismatch'
    }
}

function Assert-WindowsPackage {
    param([string]$Path, [string]$Tag)
    Assert-ArtifactHash -Path $Path
    Assert-ReleaseSignature -Path (Resolve-Path -LiteralPath $Path).Path -Tag $Tag
}

function Protect-WindowsPackage {
    param([string]$Path, [string]$Tag)
    Assert-ArtifactHash -Path $Path
    if ($env:DISISCRAFT_SIGNER_SHA256 -notmatch '\A[0-9a-fA-F]{64}\z') { throw 'Missing publisher pin' }
    if (!$env:WINDOWS_SIGNING_PFX -or !$env:WINDOWS_SIGNING_PASSWORD) { throw 'Missing signing configuration' }
    if ($env:WINDOWS_TIMESTAMP_SERVER -notmatch '\Ahttps?://[a-zA-Z0-9.-]+(/.*)?\z') { throw 'Missing timestamp server' }
    $file = (Resolve-Path -LiteralPath $Path).Path
    $bytes = [Convert]::FromBase64String($env:WINDOWS_SIGNING_PFX)
    $cert = $null
    try {
        $cert = [Security.Cryptography.X509Certificates.X509Certificate2]::new($bytes,$env:WINDOWS_SIGNING_PASSWORD)
        $env:WINDOWS_SIGNING_PFX = $env:WINDOWS_SIGNING_PASSWORD = $null
        $sha = [Security.Cryptography.SHA256]::Create()
        try {
            $pin = [BitConverter]::ToString($sha.ComputeHash($cert.GetPublicKey())).Replace('-','')
        } finally { $sha.Dispose() }
        if (!$cert.HasPrivateKey -or $pin -ne $env:DISISCRAFT_SIGNER_SHA256) { throw 'Signing key mismatch' }
        $signed = Set-AuthenticodeSignature -LiteralPath $file -Certificate $cert -HashAlgorithm SHA256 -TimestampServer $env:WINDOWS_TIMESTAMP_SERVER
        if ($signed.Status -ne 'Valid' -or !$signed.TimeStamperCertificate) { throw 'Expected trusted timestamped Authenticode signature' }
    } finally {
        [Array]::Clear($bytes,0,$bytes.Length)
        if ($null -ne $cert) { $cert.Dispose() }
    }
    Assert-ReleaseSignature -Path $file -Tag $Tag
    (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -LiteralPath "$Path.sha256" -Encoding ascii
    Assert-WindowsPackage -Path $file -Tag $Tag
}
