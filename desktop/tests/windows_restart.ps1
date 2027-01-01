# Interactive Windows fixture. All writes are confined to new temporary files.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
. "$root/src/update_verify.ps1"
. "$root/src/update_replace.ps1"
$env:DISISCRAFT_UPDATE_POLICY = 'github-sha256'
$env:DISISCRAFT_SIGNER_SHA256 = $null
$work = Join-Path ([IO.Path]::GetTempPath()) ('DisIsCraft-' + [guid]::NewGuid().ToString('N'))
[IO.Directory]::CreateDirectory($work) | Out-Null
$target = Join-Path $work 'sample.exe'
$stage = Join-Path $work 'candidate.exe'
try {
    [IO.File]::WriteAllText($target, 'fixture baseline')
    foreach ($n in 1..3) {
        $name = "Preview$n"
        $code = @"
using System.Windows.Forms;
[assembly: System.Reflection.AssemblyVersion("90.0.$n.0")]
[assembly: System.Reflection.AssemblyProduct("disiscraft-native")]
[assembly: System.Reflection.AssemblyInformationalVersion("90.0.$n")]
class $name {
    [System.STAThread]
    public static void Main() {
        if (System.Reflection.Assembly.GetExecutingAssembly().GetName().Version.Build == 3) return;
        var form = new Form { Text = "DisIsCraft test $n", Width = 360, Height = 180 };
        var timer = new Timer { Interval = 4800 };
        timer.Tick += delegate { form.Close(); };
        timer.Start();
        Application.Run(form);
    }
}
"@
        $options = [System.CodeDom.Compiler.CompilerParameters]::new()
        $options.CompilerOptions = '/platform:x64 /target:winexe'
        $options.GenerateExecutable = $true
        $options.OutputAssembly = $stage
        [void]$options.ReferencedAssemblies.Add('System.dll')
        [void]$options.ReferencedAssemblies.Add('System.Drawing.dll')
        [void]$options.ReferencedAssemblies.Add('System.Windows.Forms.dll')
        # Add-Type loads the assembly and keeps the test EXE locked until PowerShell exits.
        $compiler = [Microsoft.CSharp.CSharpCodeProvider]::new()
        try {
            $result = $compiler.CompileAssemblyFromSource($options, $code)
            if ($result.Errors.HasErrors) { throw ($result.Errors -join [Environment]::NewLine) }
        } finally { $compiler.Dispose() }
        $old = (Get-FileHash -LiteralPath $target).Hash
        $hash = (Get-FileHash -LiteralPath $stage).Hash
        try {
            Install-VerifiedRelease $stage $target $hash "v90.0.$n"
            if ($n -eq 3) { throw 'Failed startup accepted' }
            if ((Get-FileHash -LiteralPath $target).Hash -ne $hash) {throw 'Incorrect target'}
            if (Test-Path -LiteralPath ($target+'.update-backup')) {throw 'Backup left after healthy startup'}
            Write-Output "PASS: real Windows fixture upgrade $n opened a responsive window"
        } catch {
            if ($n -ne 3 -or $_ -notmatch 'exited during startup') { throw }
            if ((Get-FileHash -LiteralPath $target).Hash -ne $old) {throw 'Rollback did not restore previous binary'}
            Write-Output 'PASS: early exit restored previous Windows fixture byte-for-byte'
        }
        Start-Sleep -Seconds 3
    }
} finally {
    foreach ($file in @($target,$stage,($target+'.update-backup'))) {
        if ([IO.File]::Exists($file)) { [IO.File]::Delete($file) }
    }
    [IO.Directory]::Delete($work)
}
