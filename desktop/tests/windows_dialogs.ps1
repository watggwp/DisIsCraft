# Run interactively with Windows PowerShell -STA. Only close this thread's dialog.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class DialogCheck {
    [DllImport("user32.dll")] public static extern IntPtr GetActiveWindow();
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]
    static extern int GetClassName(IntPtr w, StringBuilder s, int len);
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr w, uint msg, IntPtr a, IntPtr b);
    public static bool Cancel() {
        var w=GetActiveWindow();
        var name = new StringBuilder(64);
        if (GetClassName(w,name,64)==0 || name.ToString()!="#32770") return false;
        return PostMessage(w,0x10,IntPtr.Zero,IntPtr.Zero);
    }
}
"@
$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 300
$check = @{seen = $false}
$timer.add_Tick({
    if ([DialogCheck]::Cancel()) {
        $check.seen = $true
        $timer.Stop()
    }
})
try {
    foreach ($mode in '0','1') {
        $env:DISISCRAFT_SAVE = $mode
        $check.seen = $false
        $timer.Start()
        $result = & "$PSScriptRoot/../src/file_dialog.ps1"
        if (!$check.seen -or $result) { throw "Dialog cancel failed for mode $mode" }
        Write-Output "PASS Windows file dialog cancel mode $mode"
    }
} finally {
    $timer.Dispose()
}
