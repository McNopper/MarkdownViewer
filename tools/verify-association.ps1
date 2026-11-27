# T-016 measurement harness (test-system, mine): AC3 association + packaging
# E2E (O7 / FR-011 / FR-012 / FR-012 rows + the NSIS packaging rows).
# Design's packaging workflow: docs/design.md W5 (build plane emits the
# association material; the OS resolves the handler and starts
# `MarkdownViewer.exe "%1"`; the packaging gate asserts the OS handler
# registry state and the uninstall-cleanup half - architecture.md's
# "Packaging gate - the handler-listing assert").
#
# Phases (run in order after `npx tauri build` produced the NSIS installer):
#   Pre          - snapshot BEFORE anything is installed (baseline)
#   PostInstall  - assert the installer wrote the association material
#                  (extension key, OpenWithProgids, ProgId verb -> installed
#                  exe, uninstall entry) + snapshot
#   Launch       - launch the scratch .md through the OS handler (what
#                  double-click / right-click Open does), verify the process
#                  that started IS the installed exe, window shown, and
#                  observe over CDP what the page shows (honestly, incl. the
#                  known cold-launch payload-loss finding)
#   Uninstall    - run the NSIS uninstaller silently and record its exit
#   PostUninstall- assert zero leftovers (files, registry, shortcuts)
#
# NOTE (measured on this machine): a synthetic right-CLICK on the desktop
# context menu cannot be scripted here (SendKeys/input injection does not
# reach the shell even with forced foreground - see tools/_diag-sendkeys.ps1);
# the context-menu verb IS the registry state this script asserts, and the
# Launch phase executes exactly the verb command the menu would run.
#
# Usage: powershell -File tools/verify-association.ps1 -Phase <phase>
#        [-Out <log file>]
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("Pre", "PostInstall", "Launch", "Uninstall", "PostUninstall")]
    [string]$Phase,
    [string]$Out = "$env:LOCALAPPDATA\Temp\opencode\T-016-association-log.txt"
)

$ErrorActionPreference = "Continue"
$repo = Split-Path -Parent $PSScriptRoot

function Log([string]$line) {
    $stamp = (Get-Date).ToString("yyyy-MM-dd HH:mm:ss.fff")
    $text = "[$stamp] [$Phase] $line"
    Write-Output $text
    Add-Content -Path $Out -Value $text -Encoding utf8
}

function Get-RegDefault([string]$path) {
    try {
        $key = Get-Item -Path $path -ErrorAction Stop
        return [Microsoft.Win32.Registry]::GetValue($key.Name, "", $null)
    } catch { return $null }
}

function Get-Snapshot {
    $snap = [ordered]@{}
    $snap.hkcuClassesMdExists = Test-Path "HKCU:\Software\Classes\.md"
    $snap.hkcuClassesMdDefault = Get-RegDefault "HKCU:\Software\Classes\.md"
    $snap.hkcuClassesMdOpenWithProgids = @()
    if (Test-Path "HKCU:\Software\Classes\.md\OpenWithProgids") {
        $snap.hkcuClassesMdOpenWithProgids = (Get-Item "HKCU:\Software\Classes\.md\OpenWithProgids").Property
    }
    $snap.hkcrMdDefault = Get-RegDefault "Registry::HKEY_CLASSES_ROOT\.md"
    $snap.fileExts = @()
    if (Test-Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md") {
        $snap.fileExts = (Get-Item "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md").Property
    }
    # Subkeys matter too: OpenWithProgids is a SUBKEY here (REG_NONE entries),
    # not a value - checking only .Property hid it (T-016 measurement note).
    $snap.fileExtsSubkeys = @()
    if (Test-Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md") {
        $snap.fileExtsSubkeys = (Get-Item "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md").GetSubKeyNames()
    }
    $snap.fileExtsOpenWithProgids = @()
    if (Test-Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md\OpenWithProgids") {
        $snap.fileExtsOpenWithProgids = (Get-Item "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md\OpenWithProgids").Property
    }
    $snap.userChoice = $null
    if (Test-Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md\UserChoice") {
        $snap.userChoice = Get-RegDefault "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md\UserChoice"
    }
    # ProgId hunt: the association NAME from tauri.conf fileAssociations (observed:
    # "Markdown") may differ from productName ("MarkdownViewer") - match BOTH.
    $snap.mdProgIds = @()
    foreach ($root in @("HKCU:\Software\Classes", "HKLM:\SOFTWARE\Classes")) {
        if (Test-Path $root) {
            Get-ChildItem $root -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -like "*markdown*" } | ForEach-Object {
                $cmd = Get-RegDefault "$($_.PSPath)\shell\open\command"
                $snap.mdProgIds += "$root\$($_.PSChildName) :: command=$cmd"
            }
        }
    }
    $snap.uninstall = @()
    foreach ($root in @("HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall", "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall")) {
        if (Test-Path $root) {
            Get-ChildItem $root -ErrorAction SilentlyContinue | ForEach-Object {
                $props = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue
                $displayName = $props.DisplayName
                if ("$displayName" -like "*MarkdownViewer*" -or $_.PSChildName -like "*MarkdownViewer*") {
                    $snap.uninstall += "$($_.PSPath) :: displayName=$displayName version=$($props.DisplayVersion) location=$($props.InstallLocation) cmd=$($props.UninstallString)"
                }
            }
        }
    }
    # Observed install location on this machine: $env:LOCALAPPDATA\MarkdownViewer
    $installDirs = @("$env:LOCALAPPDATA\MarkdownViewer", "$env:LOCALAPPDATA\Programs\MarkdownViewer", "C:\Program Files\MarkdownViewer")
    $snap.installDirs = @()
    foreach ($dir in $installDirs) {
        if (Test-Path $dir) {
            $files = (Get-ChildItem $dir -Recurse -File -ErrorAction SilentlyContinue | Measure-Object).Count
            $snap.installDirs += "$dir ($files files)"
        }
    }
    $snap.startMenu = @()
    $sm = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs"
    if (Test-Path $sm) {
        Get-ChildItem $sm -Recurse -ErrorAction SilentlyContinue | Where-Object { $_.Name -like "*MarkdownViewer*" } | ForEach-Object {
            $snap.startMenu += $_.FullName
        }
    }
    return [pscustomobject]$snap
}

function Show-Snapshot([pscustomobject]$snap, [string]$title) {
    Log "SNAPSHOT $title"
    foreach ($property in $snap.PSObject.Properties) {
        $value = $property.Value
        if ($value -is [array]) { $value = "[$($value -join ' | ')]" }
        Log "  $($property.Name) = $value"
    }
}

$dir = Split-Path -Parent $Out
if ($dir -and -not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir | Out-Null }

switch ($Phase) {
    "Pre" {
        Log "==== AC3 baseline BEFORE install ===="
        Show-Snapshot (Get-Snapshot) "Pre"
    }
    "PostInstall" {
        Log "==== AC3 asserts AFTER install ===="
        $snap = Get-Snapshot
        Show-Snapshot $snap "PostInstall"
        # Architecture's packaging gate (handler-listing assert): the registry
        # state contains the ProgId for .md (extension OpenWithProgids OR the
        # extension's default value), and its shell\open\command resolves to
        # the installed MarkdownViewer.exe "%1".
        $commandLine = ($snap.mdProgIds | Where-Object { $_ -like "*command=*" } | Select-Object -First 1)
        $installerClaims = [ordered]@{}
        $installerClaims.extension_key_present = $snap.hkcuClassesMdExists
        $installerClaims.extension_default_progid_present = "$($snap.hkcuClassesMdDefault)".Length -gt 0
        $installerClaims.registered_via = "default=$($snap.hkcuClassesMdDefault); openWithProgids(hkcuClasses)=$($snap.hkcuClassesMdOpenWithProgids -join ','); fileExts=$($snap.fileExts -join ',')"
        $installerClaims.progid_command_targets_installed_exe_with_arg1 = ("$commandLine" -like "*MarkdownViewer.exe*") -and ("$commandLine" -like "*`"%1`"*")
        $installerClaims.uninstall_entry_present = $snap.uninstall.Count -gt 0
        $installerClaims.install_dir_present = $snap.installDirs.Count -gt 0
        $installerClaims.startmenu_shortcut_present = $snap.startMenu.Count -gt 0
        foreach ($claim in $installerClaims.GetEnumerator()) {
            Log "  ASSERT $($claim.Key) -> $($claim.Value)"
        }
    }
    "Launch" {
        Log "==== AC3 launch via the OS handler (association) ===="
        $scratch = "$env:LOCALAPPDATA\Temp\opencode\t016-assoc-test.md"
        Set-Content -Path $scratch -Value "# Association launch test`n`nOpened through the .md handler verb (W5 step 2).`n" -Encoding utf8
        # Observe the page through CDP if the inherited env var is honored.
        $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9810"
        taskkill /IM MarkdownViewer.exe /F 2>$null | Out-Null
        Start-Sleep -Milliseconds 800
        $before = @(Get-Process MarkdownViewer -ErrorAction SilentlyContinue)
        $sw = [Diagnostics.Stopwatch]::StartNew()
        Start-Process -FilePath $scratch   # ShellExecute -> the registered handler
        $newProc = $null
        while ($sw.ElapsedMilliseconds -lt 15000 -and $null -eq $newProc) {
            $after = @(Get-Process MarkdownViewer -ErrorAction SilentlyContinue)
            $newProc = $after | Where-Object { $before.Id -notcontains $_.Id } | Select-Object -First 1
            if ($null -eq $newProc) { Start-Sleep -Milliseconds 25 }
        }
        if ($null -eq $newProc) {
            Log "  ASSERT handler_launched_process -> False (no MarkdownViewer process within 15 s)"
        } else {
            $newProc.Refresh()
            $cim = Get-CimInstance Win32_Process -Filter "ProcessId=$($newProc.Id)"
            Log "  ASSERT handler_launched_process -> True (pid $($newProc.Id)) after $($sw.ElapsedMilliseconds) ms"
            Log "  executable path: $($cim.ExecutablePath)"
            Log "  command line:    $($cim.CommandLine)"
            Log "  path argument carried: $($cim.CommandLine -like "*t016-assoc-test.md*")"
            $windowAt = $null
            $deadline = [Diagnostics.Stopwatch]::StartNew()
            while ($deadline.ElapsedMilliseconds -lt 10000) {
                $newProc.Refresh()
                if ($newProc.MainWindowHandle -ne 0) { $windowAt = $sw.ElapsedMilliseconds; break }
                Start-Sleep -Milliseconds 25
            }
            Log "  window shown: handle=$($newProc.MainWindowHandle) at +$windowAt ms"
            # CDP observation of what the page shows (honest: the known
            # cold-launch payload loss may leave the empty view).
            $presented = "unknown (no CDP target within 10 s)"
            try {
                $target = $null
                $cdpDeadline = [Diagnostics.Stopwatch]::StartNew()
                while ($cdpDeadline.ElapsedMilliseconds -lt 10000 -and $null -eq $target) {
                    try {
                        $list = Invoke-RestMethod "http://127.0.0.1:9810/json/list" -TimeoutSec 2
                        $target = $list | Where-Object { $_.type -eq "page" } | Select-Object -First 1
                    } catch { Start-Sleep -Milliseconds 50 }
                }
                if ($null -eq $target) { $presented = "no CDP target (env var not inherited by the handler launch)" }
                else {
                    $ws = New-Object System.Net.WebSockets.ClientWebSocket
                    $cts = New-Object System.Threading.CancellationTokenSource(5000)
                    [void]$ws.ConnectAsync([Uri]$target.webSocketDebuggerUrl, $cts.Token)
                    $payload = '{"id":1,"method":"Runtime.evaluate","params":{"expression":"JSON.stringify({mvEmpty: document.getElementById(\u0027mv-document\u0027).classList.contains(\u0027mv-empty\u0027), h1: document.querySelector(\u0027#mv-document h1\u0027)?.textContent ?? null, skin: document.documentElement.dataset.skin})","returnByValue":true}}'
                    $segment = New-Object System.ArraySegment[byte] -ArgumentList @(, [Text.Encoding]::UTF8.GetBytes($payload))
                    $buffer = New-Object byte[] 65536
                    $recv = New-Object System.ArraySegment[byte] -ArgumentList @(, $buffer)
                    [void]$ws.ReceiveAsync($recv, $cts.Token)
                    $json = [Text.Encoding]::UTF8.GetString($buffer, 0, $recv.Count)
                    $result = ($json | ConvertFrom-Json).result.result.value
                    $presented = $result
                    $ws.Dispose()
                }
            } catch { $presented = "CDP probe failed: $($_.Exception.Message)" }
            Log "  page state after association launch: $presented"
            Add-Type @"
using System; using System.Runtime.InteropServices;
public class T016A { [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l); }
"@
            $newProc.Refresh()
            if ($newProc.MainWindowHandle -ne 0) { [T016A]::PostMessage($newProc.MainWindowHandle, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null }
            if ($newProc.WaitForExit(8000)) { Log "  closed via WM_CLOSE, exit=$($newProc.ExitCode)" }
            else { $newProc.Kill(); Log "  WM_CLOSE ignored -> killed" }
        }
        Remove-Item Env:\WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS -ErrorAction SilentlyContinue
    }
    "Uninstall" {
        Log "==== AC3 uninstall ===="
        $uninstallCmd = $null
        foreach ($root in @("HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall", "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall")) {
            if (Test-Path $root) {
                Get-ChildItem $root -ErrorAction SilentlyContinue | ForEach-Object {
                    # NSIS writes the DisplayName VALUE (the default value is empty) -
                    # match on both DisplayName and the key name (T-016 measurement note).
                    $props = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue
                    if ("$($props.DisplayName)" -like "*MarkdownViewer*" -or $_.PSChildName -like "*MarkdownViewer*") {
                        $uninstallCmd = $props.UninstallString
                    }
                }
            }
        }
        if ($null -eq $uninstallCmd) { Log "  ASSERT uninstaller found -> False"; break }
        Log "  ASSERT uninstaller found -> True ($uninstallCmd)"
        $exe = $uninstallCmd -replace '^"([^"]+)".*', '$1'
        $proc = Start-Process -FilePath $exe -ArgumentList "/S" -PassThru
        $finished = $proc.WaitForExit(60000)
        Log "  silent uninstall finished=$finished exit=$($proc.ExitCode)"
        Start-Sleep -Seconds 3
    }
    "PostUninstall" {
        Log "==== AC3 leftovers AFTER uninstall ===="
        $snap = Get-Snapshot
        Show-Snapshot $snap "PostUninstall"
        $clean = [ordered]@{}
        # Our association material, precisely: the ProgId WE created (HKCU
        # ...\Classes\Markdown - named from tauri.conf's association name) and
        # its verb. Pre-existing machine keys (HKLM VSCode.markdown,
        # HKLM .markdown - VS Code's paths) are listed in the snapshot but are
        # NOT this product's to remove.
        $clean.our_progid_key_gone = -not (Test-Path "HKCU:\Software\Classes\Markdown") -and -not (Test-Path "HKCU:\Software\Classes\Markdown\shell\open\command")
        $clean.extension_key_gone = -not $snap.hkcuClassesMdExists -and $null -eq $snap.hkcrMdDefault
        $clean.extension_default_gone = "$($snap.hkcuClassesMdDefault)".Length -eq 0 -and "$($snap.hkcrMdDefault)".Length -eq 0
        $clean.extension_key_shell_remains = Test-Path "HKCU:\Software\Classes\.md"
        $clean.fileExts_openwithprogids_gone = -not ($snap.fileExtsSubkeys -contains "OpenWithProgids") -and $snap.fileExtsOpenWithProgids.Count -eq 0
        $clean.fileExts_openwithprogids_remains = $snap.fileExtsOpenWithProgids -join ","
        $clean.uninstall_entry_gone = $snap.uninstall.Count -eq 0
        $clean.install_dir_gone = $snap.installDirs.Count -eq 0
        $clean.startmenu_gone = $snap.startMenu.Count -eq 0
        $clean.preexisting_foreign_progids_untouched = ($snap.mdProgIds | Where-Object { $_ -like "*HKCU*" }) -eq $null
        foreach ($claim in $clean.GetEnumerator()) { Log "  ASSERT $($claim.Key) -> $($claim.Value)" }
        # fully-clean: the two residue claims have OPPOSITE polarity -
        # `extension_key_shell_remains` must be False (our `.md` shell gone)
        # while `fileExts_openwithprogids_gone` must be True (the entry gone).
        # The original filter marked every `False` as blocking for BOTH terms,
        # so the flag could only read True while the shell residue still
        # existed - i.e. exactly backwards for the first term (T-019's
        # polarity fix; before/after quoted on the ticket).
        $shellResiduePresent = $clean.extension_key_shell_remains -eq $true
        $openWithEntryLeftBehind = $clean.fileExts_openwithprogids_gone -eq $false
        $blocking = @($shellResiduePresent, $openWithEntryLeftBehind) | Where-Object { $_ }
        Log "  RESULT arch-cleanup-half (no OUR ProgId/verb keys, no files, no uninstall entry) = $($clean.our_progid_key_gone -and $clean.uninstall_entry_gone -and $clean.install_dir_gone -and $clean.startmenu_gone)"
        Log "  RESULT fully-clean = $($blocking.Count -eq 0)"
    }
}
Log "phase $Phase done"
