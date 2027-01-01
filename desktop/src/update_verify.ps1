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
    Assert-ReleaseProduct -Path $Path -Tag $Tag
}

function Assert-ReleaseProduct {
    param([string]$Path, [string]$Tag)
    if ($Tag -cnotmatch '\Av[0-9]+\.[0-9]+\.[0-9]+\z') { throw 'Invalid release version' }
    $info = [Diagnostics.FileVersionInfo]::GetVersionInfo($Path)
    if ($info.ProductName -cne 'disiscraft-native' -or $info.ProductVersion -cne $Tag.Substring(1)) {
        throw 'Release product or version mismatch'
    }
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($Path))
    try {
        if ($reader.ReadUInt16() -ne 0x5A4D) { throw 'Expected Windows executable' }
        $reader.BaseStream.Position = 60
        $offset = $reader.ReadUInt32()
        if ($offset -lt 64 -or $offset -gt $reader.BaseStream.Length - 24) { throw 'Invalid PE header' }
        $reader.BaseStream.Position = $offset
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) { throw 'Expected Windows x64 executable' }
        $reader.BaseStream.Position = $offset + 22
        $flags = $reader.ReadUInt16()
        if (!($flags -band 2) -or ($flags -band 0x2000)) { throw 'Invalid executable flags' }
    } finally { $reader.Dispose() }
}

function Assert-UpdatePackage {
    param([string]$Path, [string]$Tag)
    # Missing or conflicting settings never select checksum-only mode.
    if ($env:DISISCRAFT_UPDATE_POLICY -ceq 'github-sha256' -and [string]::IsNullOrEmpty($env:DISISCRAFT_SIGNER_SHA256)) {
        Assert-ReleaseProduct -Path $Path -Tag $Tag
    } elseif ($env:DISISCRAFT_UPDATE_POLICY -ceq 'authenticode') {
        Assert-ReleaseSignature -Path $Path -Tag $Tag
    } else {
        throw 'Invalid update policy'
    }
}
