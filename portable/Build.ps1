param(
    [Parameter(Mandatory)] [string] $RuntimeCab,
    [string] $App,
    [string] $OutputFile
)
$ErrorActionPreference = 'Stop'
if (!$App) { $App = "$PSScriptRoot/../src-tauri/target/release/disiscraft-desktop.exe" }
if (!$OutputFile) { $OutputFile = "$PSScriptRoot/../DisIsCraft-Portable.exe" }
$cab = (Resolve-Path -LiteralPath $RuntimeCab).Path
$appFile = (Resolve-Path -LiteralPath $App).Path
$stage = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
$null = New-Item -ItemType Directory -Path "$stage/unpacked","$stage/payload"
try {
    & expand.exe $cab '-F:*' -R (Join-Path $stage unpacked) | Out-Null
    if ($LASTEXITCODE) { throw 'Invalid fixed runtime CAB' }
    $runtime = @(Get-ChildItem "$stage/unpacked" -Recurse -Filter msedgewebview2.exe)
    if ($runtime.Count -ne 1) { throw 'Expected one WebView2 Fixed Version runtime' }
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($runtime[0].FullName))
    try {
        $reader.BaseStream.Position = 60
        $reader.BaseStream.Position = $reader.ReadInt32() + 4
        if ($reader.ReadUInt16() -ne 0x8664) { throw 'Expected x64 runtime' }
    } finally { $reader.Dispose() }
    Move-Item -LiteralPath $runtime[0].DirectoryName -Destination "$stage/payload/runtime"
    Copy-Item -LiteralPath $appFile -Destination "$stage/payload/DisIsCraft.exe"
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [IO.Compression.ZipFile]::CreateFromDirectory("$stage/payload","$stage/payload.zip")
    $compiler = "$env:WINDIR/Microsoft.NET/Framework64/v4.0.30319/csc.exe"
    & $compiler /nologo /target:winexe /platform:x64 /optimize+ /r:System.IO.Compression.dll /r:System.IO.Compression.FileSystem.dll "/win32icon:$PSScriptRoot\..\src-tauri\icons\icon.ico" "/resource:$stage\payload.zip,payload.zip" "/out:$stage\DisIsCraft-Portable.exe" "$PSScriptRoot\Launcher.cs"
    if ($LASTEXITCODE) { throw 'Portable launcher build failed' }
    Copy-Item "$stage/DisIsCraft-Portable.exe" $OutputFile -Force
} finally {
    if ([IO.Path]::GetDirectoryName($stage) -eq [IO.Path]::GetTempPath().TrimEnd('\')) {
        Remove-Item -LiteralPath $stage -Recurse -Force
    }
}
