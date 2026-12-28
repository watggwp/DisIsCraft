using System;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Security.AccessControl;
using System.Security.Principal;
using System.Windows.Forms;

internal static class Launcher
{
    [STAThread]
    private static void Main()
    {
        try
        {
            var assembly = Assembly.GetExecutingAssembly();
            var cache = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "DisIsCraft", "portable");
            Directory.CreateDirectory(cache);
            var target = Path.Combine(cache, assembly.ManifestModule.ModuleVersionId.ToString("N"));
            if (!Directory.Exists(target))
            {
                var stage = Path.Combine(cache, Guid.NewGuid().ToString("N"));
                Directory.CreateDirectory(stage);
                try
                {
                    using (var stream = assembly.GetManifestResourceStream("payload.zip"))
                    using (var archive = new ZipArchive(stream, ZipArchiveMode.Read))
                        archive.ExtractToDirectory(stage);
                    var runtime = new DirectoryInfo(Path.Combine(stage, "runtime"));
                    var acl = runtime.GetAccessControl();
                    foreach (var sid in new[] { "S-1-15-2-1", "S-1-15-2-2" })
                        acl.AddAccessRule(new FileSystemAccessRule(new SecurityIdentifier(sid),
                            FileSystemRights.ReadAndExecute, InheritanceFlags.ContainerInherit | InheritanceFlags.ObjectInherit,
                            PropagationFlags.None, AccessControlType.Allow));
                    runtime.SetAccessControl(acl);
                    try { Directory.Move(stage, target); }
                    catch (IOException) { if (!Directory.Exists(target)) throw; }
                }
                finally { if (Directory.Exists(stage)) Directory.Delete(stage, true); }
            }
            var start = new ProcessStartInfo(Path.Combine(target, "DisIsCraft.exe"));
            start.UseShellExecute = false;
            start.WorkingDirectory = target;
            start.EnvironmentVariables["WEBVIEW2_BROWSER_EXECUTABLE_FOLDER"] = Path.Combine(target, "runtime");
            Process.Start(start);
        }
        catch (Exception error) { MessageBox.Show(error.Message, "DisIsCraft"); }
    }
}
