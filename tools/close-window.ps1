# T-016 measurement harness (test-system, mine): close a window the way a
# user quits - WM_CLOSE to the process's main window - and report the exit
# code (clean exit evidence for NFR-MEM-001 / AC-013's "exits cleanly" leg).
# Usage: powershell -File tools/close-window.ps1 -ProcessId <pid> [-TimeoutSec 8]
param(
    [Parameter(Mandatory = $true)][int]$ProcessId,
    [int]$TimeoutSec = 8
)

$proc = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
if ($null -eq $proc) {
    Write-Output "process $ProcessId already gone"
    exit 0
}

$proc.Refresh()
if ($proc.MainWindowHandle -eq 0) {
    Write-Output "process $ProcessId has no main window (already exiting?)"
    if (-not $proc.WaitForExit($TimeoutSec * 1000)) {
        Write-Output "still running after ${TimeoutSec}s; killing"
        $proc.Kill()
        $proc.WaitForExit(5000) | Out-Null
    }
    exit 0
}

Add-Type @"
using System;
using System.Runtime.InteropServices;
public class T016Win32 {
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);
}
"@

[T016Win32]::PostMessage($proc.MainWindowHandle, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null  # WM_CLOSE
if ($proc.WaitForExit($TimeoutSec * 1000)) {
    # NOTE: .ExitCode on a Get-Process-created object reads empty on this
    # machine (observed, T-016); the CALLER reports the exit code from its
    # own child handle (Node's exit event), which is reliable.
    Write-Output "WM_CLOSE delivered; process exited within $($TimeoutSec)s"
    exit 0
}

Write-Output "WM_CLOSE ignored within ${TimeoutSec}s; killing"
$proc.Kill()
$proc.WaitForExit(5000) | Out-Null
exit 1
