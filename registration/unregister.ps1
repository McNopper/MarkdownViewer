<#
.SYNOPSIS
    Removes the registration created by register.ps1 — exactly those keys.

.DESCRIPTION
    The bare-executable path's uninstall-cleanup counterpart (architecture's
    association table): unregister.ps1 deletes the MarkdownViewer.Markdown
    ProgId tree, our value under .md\OpenWithProgids, and the .md keys only
    where they are empty afterwards. Nothing else under HKCU\Software\Classes
    is touched. Idempotent: absent keys are reported, not an error.

.EXAMPLE
    .\unregister.ps1
#>
[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"

$ProgId = "MarkdownViewer.Markdown"
$ProgIdKey = "HKCU:\Software\Classes\$ProgId"

# 1) The ProgId tree (register.ps1 created it wholesale).
if (Test-Path -LiteralPath $ProgIdKey) {
    Remove-Item -Path $ProgIdKey -Recurse -Force
    Write-Host "removed: $ProgIdKey"
}
else {
    Write-Host "absent (nothing to do): $ProgIdKey"
}

# 2+3) Per extension - the accepted set since O49/FR-046 (.md, .mmd,
#    .mermaid): only our value under OpenWithProgids, and the extension key
#    itself only where it ends up empty - an extension may pre-exist with
#    other handlers, which must survive untouched.
foreach ($Ext in @(".md", ".mmd", ".mermaid")) {
    $ExtOpenWith = "HKCU:\Software\Classes\$Ext\OpenWithProgids"
    $ExtKey = "HKCU:\Software\Classes\$Ext"
    if (Test-Path -LiteralPath $ExtOpenWith) {
        if (Get-ItemProperty -Path $ExtOpenWith -Name $ProgId -ErrorAction SilentlyContinue) {
            Remove-ItemProperty -Path $ExtOpenWith -Name $ProgId -Force
            Write-Host "removed: $ExtOpenWith [$ProgId]"
        }
        $remaining = (Get-Item -Path $ExtOpenWith).Property
        if (($remaining | Measure-Object).Count -eq 0 -and
            (Get-ChildItem -Path $ExtOpenWith -ErrorAction SilentlyContinue | Measure-Object).Count -eq 0) {
            Remove-Item -Path $ExtOpenWith -Force
            Write-Host "removed (empty): $ExtOpenWith"
        }
    }
    if (Test-Path -LiteralPath $ExtKey) {
        $item = Get-Item -Path $ExtKey
        $hasValues = ($item.Property | Measure-Object).Count -gt 0
        $hasChildren = (Get-ChildItem -Path $ExtKey -ErrorAction SilentlyContinue | Measure-Object).Count -gt 0
        if (-not $hasValues -and -not $hasChildren) {
            Remove-Item -Path $ExtKey -Force
            Write-Host "removed (empty): $ExtKey"
        }
    }
}
