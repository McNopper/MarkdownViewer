// bridge — the frontend's sole Tauri importer (architecture component C6 /
// design C6, D5).
//
// Allowed surface, exhaustive (design C5/C6 — nothing else may appear):
//   imports:  @tauri-apps/api/event (listen, emit)  — Tauri frontend API — D5
//             frontend/contract/*   (the TS mirror) — C4 mirror          — D5
//             render-surface        (only `present`) — D5, literally one entry
//   exports:  start(): void         — called once by the page's entry script
//   DOM:      window keydown → F5 (explicit refresh, SW-004 / Q-002)
//             document listener for "mv:block-error" (C5's CustomEvent — not
//             a module edge; DS-007)
//             document listener for "mv:write-clipboard" (C5's copy
//             CustomEvent — not a module edge; DS-009's second use of the
//             DS-007 pattern)
//
// `start()` routes `ShellToWebview.Render` to `present` with no
// interpretation and no conversion (DS-001 puts conversion on the Rust side;
// the mirror type is the same type on both sides — the payload passes
// through the parse unmodified). The bridge never inspects the clipboard
// payload either: it forwards it unchanged, and it never imports the
// plugin's JS package — the message *is* the only path to the clipboard
// (D4/D5, architecture's copy section).

import { emit, listen } from "@tauri-apps/api/event";

import {
  parseShellToWebview,
  type BlockError,
  type ClipboardWrite,
  type WebviewToShell,
} from "../contract/messages";
import { present } from "../render-surface/render-surface";

/** Design C4's two channels — the same literal names the shell emits on. */
const SHELL_TO_WEBVIEW = "shell-to-webview";
const WEBVIEW_TO_SHELL = "webview-to-shell";

/** Wire the page once: subscription, F5, and the two CustomEvent forwards. */
export function start(): void {
  // shell → webview: the closed one-message channel (design C4). The parse
  // is this side's serde (the mirror's contract): anything off-contract
  // throws here instead of reaching the surface.
  void listen(SHELL_TO_WEBVIEW, (event) => {
    present(parseShellToWebview(event.payload).render);
  });

  // F5 = the user's explicit re-open (SW-004 / Q-002). Consume the key so
  // the webview does not reload the page underneath the shell.
  window.addEventListener("keydown", (keyboardEvent) => {
    if (keyboardEvent.key === "F5") {
      keyboardEvent.preventDefault();
      const message: WebviewToShell = "refresh";
      void emit(WEBVIEW_TO_SHELL, message);
    }
  });

  // C5's block-error CustomEvent → `WebviewToShell.BlockError`, forwarded
  // unchanged (the detail already is the contract's BlockError).
  document.addEventListener("mv:block-error", (event) => {
    const detail = (event as CustomEvent<BlockError>).detail;
    const message: WebviewToShell = { block_error: detail };
    void emit(WEBVIEW_TO_SHELL, message);
  });

  // O8's fourth message (W8 step 5): C5's `mv:write-clipboard` CustomEvent →
  // `WebviewToShell.WriteClipboard`, forwarded unchanged — no inspection, no
  // conversion, no plugin import (DS-009 / D4/D5 literal).
  document.addEventListener("mv:write-clipboard", (event) => {
    const detail = (event as CustomEvent<ClipboardWrite>).detail;
    const message: WebviewToShell = { write_clipboard: detail };
    void emit(WEBVIEW_TO_SHELL, message);
  });
}
