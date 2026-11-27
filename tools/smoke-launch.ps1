# T-016 measurement harness (test-system, mine): smoke-launch — spawn the
# release exe with a fixture, report time-to-window, then close it cleanly.
# Usage: powershell -File tools/smoke-launch.ps1 [fixturePath]
param(
    [string]$Fixture = "fixtures\basic.md",
    [int]$TimeoutMs = 10000
)

$repo = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $repo "target\release\MarkdownViewer.exe"
$doc = if ([System.IO.Path]::IsPathRooted($Fixture)) { $Fixture } else { Join-Path $repo $Fixture }

if (-not (Test-Path $exe)) { Write-Error "missing $exe"; exit 1 }
if (-not (Test-Path $doc)) { Write-Error "missing $doc"; exit 1 }

$sw = [Diagnostics.Stopwatch]::StartNew()
$proc = Start-Process -FilePath $exe -ArgumentList "`"$doc`"" -PassThru

while ($sw.ElapsedMilliseconds -lt $TimeoutMs) {
    if ($proc.HasExited) { break }
    $proc.Refresh()
    if ($proc.MainWindowHandle -ne 0) { break }
    Start-Sleep -Milliseconds 25
}
$windowAt = $sw.ElapsedMilliseconds
$handle = $proc.MainWindowHandle
Write-Output "window handle after $windowAt ms (handle=$handle, exited=$($proc.HasExited))"

Start-Sleep -Seconds 2
$proc.Refresh()
Write-Output "still running: $(-not $proc.HasExited)"

# Clean close: WM_CLOSE to the main window, then wait for exit.
if (-not $proc.HasExited -and $handle -ne 0) {
    Add-Type @"
using System;
using System.Runtime.InteropServices;
public class Win32Close {
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")] public static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam, uint flags, uint timeout, out IntPtr result);
}
"@
    [Win32Close]::PostMessage($handle, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null  # WM_CLOSE
    if (-not $proc.WaitForExit(5000)) {
        Write-Output "WM_CLOSE did not exit within 5s; killing"
        $proc.Kill()
        $proc.WaitForExit(5000) | Out-Null
    }
}
$proc.Refresh()
Write-Output "exit code: $(if ($proc.HasExited) { $proc.ExitCode } else { 'running' })"
