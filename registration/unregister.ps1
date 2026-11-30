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
$ExtOpenWith = "HKCU:\Software\Classes\.md\OpenWithProgids"
$ExtKey = "HKCU:\Software\Classes\.md"

# 1) The ProgId tree (register.ps1 created it wholesale).
if (Test-Path -LiteralPath $ProgIdKey) {
    Remove-Item -Path $ProgIdKey -Recurse -Force
    Write-Host "removed: $ProgIdKey"
}
else {
    Write-Host "absent (nothing to do): $ProgIdKey"
}

# 2) Only our value under .md\OpenWithProgids.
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

# 3) The extension key itself only if we emptied it — .md may pre-exist with
#    other handlers, which must survive untouched.
if (Test-Path -LiteralPath $ExtKey) {
    $item = Get-Item -Path $ExtKey
    $hasValues = ($item.Property | Measure-Object).Count -gt 0
    $hasChildren = (Get-ChildItem -Path $ExtKey -ErrorAction SilentlyContinue | Measure-Object).Count -gt 0
    if (-not $hasValues -and -not $hasChildren) {
        Remove-Item -Path $ExtKey -Force
        Write-Host "removed (empty): $ExtKey"
    }
}
