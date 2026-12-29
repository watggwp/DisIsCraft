$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot/.."
try {
    npx.cmd tauri icon assets/logo.png --output src-tauri/icons
    if ($LASTEXITCODE) { throw 'Icon conversion failed' }
    Add-Type -AssemblyName System.Drawing
    $bitmap = [Drawing.Bitmap]::new((Resolve-Path 'src-tauri/icons/128x128@2x.png').Path)
    try {
        $bytes = [byte[]]::new(256*256*4)
        for ($y=0; $y -lt 256; $y++) {
            for ($x=0; $x -lt 256; $x++) {
                $c = $bitmap.GetPixel($x,$y)
                $i = ($y*256+$x)*4
                $bytes[$i]=$c.R; $bytes[$i+1]=$c.G; $bytes[$i+2]=$c.B; $bytes[$i+3]=$c.A
            }
        }
        [IO.File]::WriteAllBytes("$PSScriptRoot/icon-256.rgba", $bytes)
    } finally { $bitmap.Dispose() }
} finally { Pop-Location }
