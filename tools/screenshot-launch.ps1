# T-016 control (mine): launch WITHOUT any debug/CDP env var and capture the
# window with PrintWindow (works even when occluded) - evidence of what a
# plain CLI/association launch actually shows. Optionally press F5 afterwards
# (real keyboard event into the focused window) and capture again.
# Usage: powershell -File tools/screenshot-launch.ps1 [-Fixture path]
#        [-WaitMs 3000] [-Out png] [-PressF5] [-Out2 png2]
param(
    [string]$Fixture = "fixtures\basic.md",
    [int]$WaitMs = 3000,
    [string]$Out = "$env:LOCALAPPDATA\Temp\opencode\t016-plain-launch.png",
    [switch]$PressF5,
    [string]$Out2 = "$env:LOCALAPPDATA\Temp\opencode\t016-plain-launch-after-f5.png"
)

$repo = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $repo "target\release\MarkdownViewer.exe"
$doc = if ([System.IO.Path]::IsPathRooted($Fixture)) { $Fixture } else { Join-Path $repo $Fixture }
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms

Add-Type @"
using System;
using System.Runtime.InteropServices;
public class T016Win {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hWnd, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
}
"@

function Save-Window([IntPtr]$handle, [string]$path) {
    $rect = New-Object T016Win+RECT
    [void][T016Win]::GetWindowRect($handle, [ref]$rect)
    $w = $rect.Right - $rect.Left
    $h = $rect.Bottom - $rect.Top
    $bmp = New-Object System.Drawing.Bitmap $w, $h
    $gfx = [System.Drawing.Graphics]::FromImage($bmp)
    $hdc = $gfx.GetHdc()
    # 2 = PW_RENDERFULLCONTENT (captures the webview's composited content)
    $ok = [T016Win]::PrintWindow($handle, $hdc, 2)
    $gfx.ReleaseHdc($hdc)
    $gfx.Dispose()
    $outDir = Split-Path -Parent $path
    if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Path $outDir | Out-Null }
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    Write-Output "screenshot ($ok, ${w}x${h} at $($rect.Left),$($rect.Top)): $path"
}

$proc = Start-Process -FilePath $exe -ArgumentList "`"$doc`"" -PassThru
$sw = [Diagnostics.Stopwatch]::StartNew()
while ($sw.ElapsedMilliseconds -lt 15000) {
    $proc.Refresh()
    if ($proc.MainWindowHandle -ne 0) { break }
    if ($proc.HasExited) { break }
    Start-Sleep -Milliseconds 25
}
$windowAtMs = $sw.ElapsedMilliseconds
Start-Sleep -Milliseconds $WaitMs
$proc.Refresh()
$handle = $proc.MainWindowHandle
if ($handle -eq 0) { Write-Output "no window after $windowAtMs ms"; exit 1 }
Write-Output "window handle after $windowAtMs ms from spawn"
Save-Window $handle $Out

if ($PressF5) {
    [void][T016Win]::ShowWindow($handle, 9)    # SW_RESTORE
    [void][T016Win]::SetForegroundWindow($handle)
    Start-Sleep -Milliseconds 300
    [System.Windows.Forms.SendKeys]::SendWait("{F5}")
    Start-Sleep -Milliseconds 1500
    Save-Window $handle $Out2
}

[T016Win]::PostMessage($handle, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
if (-not $proc.WaitForExit(5000)) { $proc.Kill(); $proc.WaitForExit(3000) | Out-Null }
Write-Output "closed (exit=$(if ($proc.HasExited) { $proc.ExitCode } else { 'running' }))"
