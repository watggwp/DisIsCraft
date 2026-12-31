# Interactive Windows fixture. All writes are confined to new temporary files.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
. "$root/src/update_replace.ps1"
function Assert-ReleaseSignature {
    param($Path, $Tag)
    if ($Tag -notin @('v90.0.1','v90.0.2','v90.0.3')) {throw 'Unexpected fixture version'}
}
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
        Add-Type -TypeDefinition $code -ReferencedAssemblies System.Windows.Forms -OutputAssembly $stage -OutputType WindowsApplication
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
