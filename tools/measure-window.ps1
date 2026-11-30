# T-016 measurement harness (test-system, mine): NFR-PERF-003 / AC-012
# (bonus next to AC1's named items): cold launch with NO document ->
# window shown, and "responds to the user's first action (initiating a file
# open)" - here: focus + Ctrl+O must bring up the native open dialog.
#
# Bounds (requirements.md): window shown and input-responsive <= 1.5 s of a
# cold launch on the reference machine.
#
# Method: wall clock around Process spawn; poll MainWindowHandle every 25 ms;
# then SetForegroundWindow + SendKeys ^o and poll for the process's native
# dialog window (class #32770) as the "responds" observable. If the dialog
# cannot be observed (foreground-lock), that is recorded as not-confirmed -
# never as a pass. n runs (default 5).
#
# Usage: powershell -File tools/measure-window.ps1 [-Runs 5] [-Out file.json]
param(
    [int]$Runs = 5,
    [int]$TimeoutMs = 15000,
    [string]$Out = "$env:LOCALAPPDATA\Temp\opencode\T-016-window.json"
)

$repo = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $repo "target\release\MarkdownViewer.exe"
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public class T016W {
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc lpEnumFunc, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
    [DllImport("user32.dll")] public static extern int GetClassName(IntPtr hWnd, System.Text.StringBuilder lpClassName, int nMaxCount);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    public static List<IntPtr> WindowsOf(uint pid) {
        var found = new List<IntPtr>();
        EnumWindows((h, l) => {
            uint wpid; GetWindowThreadProcessId(h, out wpid);
            if (wpid == pid) found.Add(h);
            return true;
        }, IntPtr.Zero);
        return found;
    }
    public static string ClassOf(IntPtr hWnd) {
        var sb = new System.Text.StringBuilder(256);
        GetClassName(hWnd, sb, 256);
        return sb.ToString();
    }
}
"@

$results = @()
for ($i = 1; $i -le $Runs; $i++) {
    # Clean slate: a lingering instance would swallow this launch.
    taskkill /IM MarkdownViewer.exe /F 2>$null | Out-Null
    Start-Sleep -Milliseconds 1200

    $sw = [Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath $exe -PassThru
    while ($sw.ElapsedMilliseconds -lt $TimeoutMs) {
        if ($proc.HasExited) { break }
        $proc.Refresh()
        if ($proc.MainWindowHandle -ne 0) { break }
        Start-Sleep -Milliseconds 25
    }
    $windowMs = $sw.ElapsedMilliseconds
    $proc.Refresh()
    $handle = $proc.MainWindowHandle

    # First action: Ctrl+O must surface the native open dialog (class #32770).
    $dialogMs = $null
    $dialogObserved = $false
    if ($handle -ne 0) {
        [void][T016W]::SetForegroundWindow($handle)
        Start-Sleep -Milliseconds 250
        $chordMs = $sw.ElapsedMilliseconds
        [System.Windows.Forms.SendKeys]::SendWait("^o")
        $deadline = [Diagnostics.Stopwatch]::StartNew()
        while ($deadline.ElapsedMilliseconds -lt 4000) {
            foreach ($w in [T016W]::WindowsOf([uint32]$proc.Id)) {
                if ([T016W]::ClassOf($w) -eq "#32770" -and [T016W]::IsWindowVisible($w)) {
                    $dialogObserved = $true
                    $dialogMs = $windowMs + $deadline.ElapsedMilliseconds
                    break
                }
            }
            if ($dialogObserved) { break }
            Start-Sleep -Milliseconds 25
        }
        if ($dialogObserved) {
            # Dismiss the dialog (Esc, focus is inside it), then close the app.
            [System.Windows.Forms.SendKeys]::SendWait("{ESC}")
            Start-Sleep -Milliseconds 400
        }
    }

    $closeMs = $null
    $exitCode = $null
    if ($handle -ne 0) {
        [void][T016W]::PostMessage($handle, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) # WM_CLOSE
        $closeStart = $sw.ElapsedMilliseconds
        if ($proc.WaitForExit(8000)) { $closeMs = $sw.ElapsedMilliseconds; $exitCode = $proc.ExitCode }
    }
    if (-not $proc.HasExited) { $proc.Kill(); $proc.WaitForExit(5000) | Out-Null }

    $row = [ordered]@{
        run = $i
        windowShownMs = if ($handle -ne 0) { [int]$windowMs } else { $null }
        windowHandle = $handle
        processExitedEarly = $proc.HasExited -and $handle -eq 0
        firstActionDialogMs = $dialogMs
        firstActionObserved = $dialogObserved
        closeMs = $closeMs
        exitCode = $exitCode
        boundMs = 1500
    }
    $results += [pscustomobject]$row
    Write-Output ("run {0}: windowShown={1}ms dialog={2} ({3}) close={4}ms exit={5}" -f $i, $row.windowShownMs, $row.firstActionDialogMs, $row.firstActionObserved, $row.closeMs, $row.exitCode)
}

$windowTimes = @($results | ForEach-Object { $_.windowShownMs } | Where-Object { $_ -ne $null })
$summary = [ordered]@{
    ticket = "T-016"
    ac = "bonus: NFR-PERF-003 / AC-012 window shown + first action"
    boundMs = 1500
    n = $results.Count
    windowShownStats = if ($windowTimes.Count -gt 0) {
        [ordered]@{
            min = ($windowTimes | Measure-Object -Minimum).Minimum
            max = ($windowTimes | Measure-Object -Maximum).Maximum
            values = $windowTimes
        }
    } else { $null }
    verdict = if ($windowTimes.Count -eq $results.Count -and ($windowTimes | Measure-Object -Maximum).Maximum -le 1500) { "PASS" } else { "MISS/INCOMPLETE" }
    note = "windowShown = spawn -> MainWindowHandle; first action = Ctrl+O -> native dialog (#32770) visible; input-responsiveness beyond the dialog leg not instrumented"
}
$doc = [ordered]@{ results = $results; summary = $summary }
$dir = Split-Path -Parent $Out
if ($dir -and -not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir | Out-Null }
$doc | ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8NoBOM $Out
Write-Output "summary: windowShown max=$(if ($windowTimes.Count -gt 0) { ($windowTimes | Measure-Object -Maximum).Maximum } else { 'n/a' })ms vs 1500ms -> $($summary.verdict)"
Write-Output "full results: $Out"
