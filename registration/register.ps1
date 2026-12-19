<#
.SYNOPSIS
    Registers the bare MarkdownViewer.exe as a user-scope .md handler (HKCU).

.DESCRIPTION
    Architecture C7 / FR-010's Windows bare-executable path: registration
    material lives in repo-owned scripts, never in the running application
    (architecture's runtime boundary). Writes under HKCU\Software\Classes —
    no admin rights needed:

      - .md\OpenWithProgids gains the value "MarkdownViewer.Markdown"
      - MarkdownViewer.Markdown          (friendly name)
      - MarkdownViewer.Markdown\DefaultIcon
      - MarkdownViewer.Markdown\shell\open\command = "<exe>" "%1"
        (the same command line the NSIS installer's verb emits)

    The extension's *default* handler is left to the OS "Open with -> Always" /
    Default-apps UI: the app registers, the user designates (FR-010).

    Mirror pair: unregister.ps1 removes exactly this material.

.EXAMPLE
    .\register.ps1 -ExecutablePath C:\apps\MarkdownViewer.exe
#>
[CmdletBinding()]
param(
    # Workspace build output: the cargo workspace target dir is at the REPO
    # ROOT (`cargo build --release --workspace` from any member lands here —
    # there is no src-tauri/target/ on a workspace build).
    [string]$ExecutablePath = (Join-Path $PSScriptRoot "..\target\release\MarkdownViewer.exe")
)

$ErrorActionPreference = "Stop"

$ProgId = "MarkdownViewer.Markdown"

if (-not (Test-Path -LiteralPath $ExecutablePath)) {
    throw "MarkdownViewer executable not found: $ExecutablePath (build it first: cargo build --release --workspace)"
}
$Exe = (Resolve-Path -LiteralPath $ExecutablePath).Path
$Command = '"{0}" "%1"' -f $Exe

# 1) The ProgId tree: friendly name, icon, and the open verb.
$ProgIdKey = "HKCU:\Software\Classes\$ProgId"
New-Item -Path $ProgIdKey -Force | Out-Null
Set-Item -Path $ProgIdKey -Value "MarkdownViewer Markdown Document"
New-Item -Path "$ProgIdKey\DefaultIcon" -Force | Out-Null
Set-Item -Path "$ProgIdKey\DefaultIcon" -Value ('"{0}",0' -f $Exe)
New-Item -Path "$ProgIdKey\shell\open\command" -Force | Out-Null
Set-Item -Path "$ProgIdKey\shell\open\command" -Value $Command
Write-Host "registered: $ProgIdKey"

# 2) Each extension lists the ProgId as an Open-with candidate - the accepted
#    document set since O49/FR-046: .md, .mmd, .mermaid.
#    (Only our value is added; the extension's default value is untouched -
#    designating the default handler is the user's OS action.)
foreach ($Ext in @(".md", ".mmd", ".mermaid")) {
    $ExtOpenWith = "HKCU:\Software\Classes\$Ext\OpenWithProgids"
    New-Item -Path $ExtOpenWith -Force | Out-Null
    New-ItemProperty -Path $ExtOpenWith -Name $ProgId -PropertyType String -Value "" -Force | Out-Null
    Write-Host "registered: $ExtOpenWith [$ProgId]"
}

Write-Host ""
Write-Host "Done. Make MarkdownViewer the default via: Settings > Default apps (or right-click > Open with > Always)."
