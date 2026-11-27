# One-off probe (T-016): does a synthetic keystroke reach the app when we
# FORCE foreground (AttachThreadInput trick)? Ctrl+F must open the find bar
# (W7's chord, page-level) - observable over CDP. Distinguishes "SendKeys not
# delivered" from "Ctrl+O specifically not handled".
#
# T-023 extension (disclosed on the ticket): parameters added so the SAME
# launch + ForceForeground + key-send harness can drive Ctrl+O. Defaults
# reproduce the original T-016 behaviour exactly (Ctrl+F, 400 ms before the
# key, 6 s hold, window closed at the end); -Chord '' sends no key, -NoClose
# leaves the launched window up for follow-up probes.
param(
    [string]$Chord = "^f",
    [int]$PreKeyDelayMs = 400,
    [int]$PostWaitMs = 6000,
    [switch]$NoClose
)
$repo = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $repo "target\release\MarkdownViewer.exe"
$doc = Join-Path $repo "fixtures\basic.md"
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class T016P {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
    [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint idAttach, uint idAttachTo, bool fAttach);
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);
    public static bool ForceForeground(IntPtr hWnd) {
        IntPtr fg = GetForegroundWindow();
        uint fgPid; uint fgThread = GetWindowThreadProcessId(fg, out fgPid);
        uint myThread = GetCurrentThreadId();
        bool attached = AttachThreadInput(fgThread, myThread, true);
        bool ok = SetForegroundWindow(hWnd) | BringWindowToTop(hWnd);
        if (attached) AttachThreadInput(fgThread, myThread, false);
        return ok;
    }
}
"@
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9790'
taskkill /IM MarkdownViewer.exe /F 2>$null | Out-Null
Start-Sleep -Milliseconds 800
$proc = Start-Process -FilePath $exe -ArgumentList "`"$doc`"" -PassThru
$sw = [Diagnostics.Stopwatch]::StartNew()
while ($sw.ElapsedMilliseconds -lt 10000 -and $proc.MainWindowHandle -eq 0) { $proc.Refresh(); Start-Sleep -Milliseconds 25 }
$proc.Refresh()
"window after $($sw.ElapsedMilliseconds) ms"
$forced = [T016P]::ForceForeground($proc.MainWindowHandle)
Start-Sleep -Milliseconds $PreKeyDelayMs
$fg = [T016P]::GetForegroundWindow()
"foreground ours: $($fg -eq $proc.MainWindowHandle) (forced=$forced)"
# Find state BEFORE / AFTER the chord is read by the Node probe below.
if ($Chord -ne "") {
    "sending chord: $Chord at $((Get-Date).ToString('HH:mm:ss.fff'))"
    [System.Windows.Forms.SendKeys]::SendWait($Chord)
}
Start-Sleep -Milliseconds 1000
"sendkeys done; leaving app up for the node probe"
Start-Sleep -Milliseconds $PostWaitMs
if (-not $NoClose) {
    [T016P]::PostMessage($proc.MainWindowHandle, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
    if (-not $proc.WaitForExit(6000)) { $proc.Kill() }
    "closed"
} else {
    "no-close requested; window stays up (pid=$($proc.Id))"
}
Remove-Item Env:\WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
"done"
