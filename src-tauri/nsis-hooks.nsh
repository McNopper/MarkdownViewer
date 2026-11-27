; T-019 - the repo-owned NSIS uninstall-cleanup hook (architecture's
; per-OS association table, cleanup-ownership cell: "a repo-owned NSIS hook
; ... removes them in its own uninstall macro"). Wired through
; `bundle.windows.nsis.installerHooks` in tauri.conf.json, so the bundler
; includes this file into installer.nsi at its NSIS_HOOK_* hook points -
; the supported customization surface (tauri-utils `NsisConfig::installer_hooks`
; docs: "A path to a `.nsh` file that contains special NSIS macros to be
; hooked into the main installer.nsi script").
;
; Why it exists: the bundler's FileAssociation.nsh is only half a pair for
; uninstall. APP_ASSOCIATE writes a `<ProgId>_backup` value into
; `Software\Classes\.md` (the previous default, kept for the restore) and
; the shell records the association's ProgId under
; `Explorer\FileExts\.md\OpenWithProgids`; APP_UNASSOCIATE restores the
; default FROM that backup but never deletes the backup value itself and
; knows nothing about the FileExts entry. T-016's packaging e2e (finding F4,
; reviewer-live) therefore found three residues after uninstall:
;   1. `Markdown_backup` (REG_SZ) under HKCU\Software\Classes\.md,
;   2. the empty (default) value of that same key - the restore writing ""
;      where no prior association existed (T-016's Pre baseline: no `.md`
;      key at all), and
;   3. `OpenWithProgids\Markdown` (REG_NONE, Explorer's per-user FileExts
;      hive) - the shell's own record of the association we registered.
; This hook deletes exactly what our install caused, and it runs as
; NSIS_HOOK_POSTUNINSTALL - the last hook of the Uninstall section, i.e.
; AFTER the template's `APP_UNASSOCIATE "md" "Markdown"` has restored the
; default from the backup (deleting the backup earlier would destroy the
; restore).
;
; Guard rails: everything is name-precise (our value names only). The `.md`
; key itself is dropped only when it is inert by then - empty default
; (nothing to restore: there was no prior association), no subkeys and no
; named values - so a key carrying a restored ProgId, a ShellNew subkey or
; anything the user's machine had before the install survives untouched.

!macro NSIS_HOOK_POSTUNINSTALL
  ; 1. The backup value APP_ASSOCIATE wrote (ours; APP_UNASSOCIATE reads it
  ;    back but never removes it).
  DeleteRegValue SHELL_CONTEXT "Software\Classes\.md" "Markdown_backup"

  ; 2. The extension's Open-with ProgId entry the shell recorded for our
  ;    association. Explorer's FileExts hive is per-user (HKCU) by Windows'
  ;    design regardless of install mode - the same hive the packaging gate
  ;    queries. Drop our value, then the key only if it is empty so other
  ;    applications' ProgIds stay listed.
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md\OpenWithProgids" "Markdown"
  DeleteRegKey /ifempty HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.md\OpenWithProgids"

  ; 3. The `.md` key shell APP_ASSOCIATE created when no key existed (T-016's
  ;    Pre baseline: absent). APP_UNASSOCIATE has by now written the restored
  ;    default back - an empty string when the backup was empty - so what is
  ;    left of the residue is the KEY shell itself: it must be removed as a
  ;    whole, because a value-addressed instruction never reaches a key. For
  ;    THIS toolchain (the NSIS 3.13 Tauri bundles), `DeleteRegValue ... ""`
  ;    does not even clear the default value - MEASURED, complete tool result
  ;    archived (T-019 probe6: session store part call_976a93c7facd4935bfc7e1e8,
  ;    2026-11-27, truncated=false - the default AND a named value both
  ;    survived); the NSIS manual's empty-string rule names the KEY parameter,
  ;    so for DeleteRegValue's value_name this observation is the datum for the
  ;    shipped version. Clearing values one by one would in any case be wrong
  ;    when the default holds a RESTORED prior association. Removal therefore
  ;    stays guarded: only when the restore produced nothing AND nothing else
  ;    lives in it - the default is empty, no subkey at index 0, no named value
  ;    at index 0 or 1 (enumeration yields one entry per value, so a non-default
  ;    value cannot hide behind the default's slot).
  ReadRegStr $R4 SHELL_CONTEXT "Software\Classes\.md" ""
  EnumRegKey $R5 SHELL_CONTEXT "Software\Classes\.md" 0
  EnumRegValue $R6 SHELL_CONTEXT "Software\Classes\.md" 0
  EnumRegValue $R7 SHELL_CONTEXT "Software\Classes\.md" 1
  ${If} $R4 == ""
  ${AndIf} $R5 == ""
  ${AndIf} $R6 == ""
  ${AndIf} $R7 == ""
    DeleteRegKey SHELL_CONTEXT "Software\Classes\.md"
  ${EndIf}
!macroend
