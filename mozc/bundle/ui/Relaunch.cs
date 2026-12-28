// 入れ終わった後に、変換エンジンと候補の窓を起動しておく。
using System;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Security.Principal;

namespace Asteria.Setup
{
    internal static class Relaunch
    {
        private const int TokenElevationType = 18;
        private const int ElevationTypeFull = 2;

        [DllImport("advapi32.dll", SetLastError = true)]
        private static extern bool GetTokenInformation(IntPtr token, int kind, out int value, int size, out int needed);

        /// <summary>
        /// ログオンのときと同じ起動役(mozc_broker.exe)を、利用者の権限で動かす。入れる間に止めた候補の窓は、v5.18.0 までの部品を
        /// 読み込んだまま開いているアプリからは起動し直せないことがあり、そのアプリでは候補が出なくなるため。
        /// 「管理者として実行」したときは、利用者のものと権限がちがうので起動しない(次に打ったときに、アプリが起動する)。
        /// </summary>
        public static string Start()
        {
            try
            {
                using (var me = WindowsIdentity.GetCurrent())
                {
                    if (me.IsSystem) return "skipped (system)";
                    if (!GetTokenInformation(me.Token, TokenElevationType, out int type, sizeof(int), out _)) return "skipped (unknown rights)";
                    if (type == ElevationTypeFull) return "skipped (elevated)";
                }
                string dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86), "Asteria");
                string broker = Path.Combine(dir, "mozc_broker.exe");
                if (!File.Exists(broker)) return "not found";
                var start = new ProcessStartInfo(broker, "--mode=prelaunch_processes")
                {
                    UseShellExecute = false,
                    WorkingDirectory = Environment.SystemDirectory,
                };
                using (Process.Start(start)) return "started";
            }
            catch (Exception e)
            {
                return "error " + e.GetType().Name;
            }
        }
    }
}
