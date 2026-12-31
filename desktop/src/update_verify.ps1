# Embedded in both commands. The trust anchor comes from the running binary.
function Assert-ReleaseSignature {
    param([string]$Path, [string]$Tag)
    $pin = $env:DISISCRAFT_SIGNER_SHA256
    if ($pin -notmatch '\A[0-9a-fA-F]{64}\z') { throw 'Missing trusted signing key pin' }
    if ($Tag -cnotmatch '\Av[0-9]+\.[0-9]+\.[0-9]+\z') { throw 'Invalid release version' }
    $signature = Get-AuthenticodeSignature -LiteralPath $Path
    if ($signature.Status -ne 'Valid' -or $signature.SignatureType -ne 'Authenticode' -or !$signature.SignerCertificate) {
        throw 'Invalid Authenticode signature'
    }
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        $keyHash = [BitConverter]::ToString($sha.ComputeHash($signature.SignerCertificate.GetPublicKey())).Replace('-','')
    } finally { $sha.Dispose() }
    if ($keyHash -ne $pin) { throw 'Unexpected signing key' }
    $info = [Diagnostics.FileVersionInfo]::GetVersionInfo($Path)
    if ($info.ProductName -cne 'disiscraft-native' -or $info.ProductVersion -cne $Tag.Substring(1)) {
        throw 'Signed product or version mismatch'
    }
}
