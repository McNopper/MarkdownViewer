// bridge — the frontend's sole Tauri importer (architecture component C6 /
// design C6, D5).
//
// Allowed surface, exhaustive (design C5/C6 — nothing else may appear):
//   imports:  @tauri-apps/api/event (listen, emit)  — Tauri frontend API — D5
//             @tauri-apps/api/window (getCurrentWindow → isFullscreen,
//               setFullscreen)  — O11 fullscreen chord — D5 (C6's fourth
//               import entry; v2 exposes the two operations as Window methods)
//             frontend/contract/*   (the TS mirror) — C4 mirror          — D5
//             render-surface        (only `present`) — D5, literally one entry
//   exports:  start(): void         — called once by the page's entry script
//   DOM:      window keydown → F5 / Ctrl+R (explicit refresh, SW-004 / Q-002,
//             FR-021 — Ctrl+R joins F5 in the same listener, W4 step 5)
//             window keydown → F11 / Ctrl+Cmd+F (fullscreen chord, since O11)
//             window keydown → Ctrl+O / Cmd+O → emit OpenDialog (FR-001's
//             keyboard route — AR-1 granted at T-039, W3 step 1; no keydown
//             matches two handlers: `o` is unclaimed elsewhere)
//             document listener for "mv:block-error" (C5's CustomEvent — not
//             a module edge; DS-007)
//             document listener for "mv:write-clipboard" (C5's copy
//             CustomEvent — not a module edge; DS-009's second use of the
//             DS-007 pattern)
//
// `start()` routes `ShellToWebview.Render` to `present(view)` with no
// interpretation and no conversion (DS-001 puts conversion on the Rust side;
// the mirror type is the same type on both sides — the whole `RenderView`
// (payload + view) passes through the parse unmodified, which is exactly
// C5's widened `present` contract: one entry, D5's edge unchanged). The
// bridge never inspects the clipboard
// payload either: it forwards it unchanged, and it never imports the
// plugin's JS package — the message *is* the only path to the clipboard
// (D4/D5, architecture's copy section).

import { emit, listen } from "@tauri-apps/api/event";
// O11's fourth import entry (C6, D5): in Tauri v2 the design-named
// operations are Window methods, reached through the module's
// `getCurrentWindow()` (verified in node_modules/@tauri-apps/api/window.d.ts:
// `isFullscreen(): Promise<boolean>` / `setFullscreen(fullscreen: boolean)`),
// so one import line, same module, same bridge-only surface.
import { getCurrentWindow } from "@tauri-apps/api/window";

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

/** Wire the page once: the subscription plus its startup request, the
 *  F5/Ctrl+R reload chord, the fullscreen chord, the Ctrl+O open-dialog
 *  chord (AR-1, T-039), and the two CustomEvent forwards. */
export function start(): void {
  // shell → webview: the closed one-message channel (design C4, its shape
  // widened by DS-020 — the message now carries `RenderView`). The parse
  // is this side's serde (the mirror's contract): anything off-contract
  // throws here instead of reaching the surface, and what reaches `present`
  // is the untouched `render` value (payload and view alike).
  void listen(SHELL_TO_WEBVIEW, (event) => {
    present(parseShellToWebview(event.payload).render);
  })
    // Startup request (design C3's presentation gate, W2 step 9): emit the
    // EXISTING Refresh strictly AFTER the registration completed — listen()
    // resolves only after its `plugin:event|listen` invoke returns (measured
    // from the vendored node_modules/@tauri-apps/api/event.js), so this emit
    // reaches the listener by construction. The shell answers by re-deriving
    // the presentation from state, which repairs any earlier emission that
    // raced ahead of this subscription (the measured page-load flush case).
    // Same message, second trigger (F5/Ctrl+R is the user side) — the set
    // is five since AR-1's grant (T-039), and this arm adds none of them.
    .then(() => {
      const message: WebviewToShell = "refresh";
      void emit(WEBVIEW_TO_SHELL, message);
    })
    // A rejected subscription is logged console-local only: with no listener
    // no message can reach the page, so there is nothing to replay and no
    // retry loop is invented (Q-006 — design's stated residual).
    .catch((error) => {
      console.error("bridge: shell-to-webview listen failed:", error);
    });

  // F5 **or Ctrl+R** = the user's explicit re-open (SW-004 / Q-002; FR-021
  // joined the browser-typical reload chord into this SAME listener — same
  // message, same spelling, no variant of its own; five messages since
  // AR-1's grant, T-039; W4 step 5).
  // Both keys are consumed so the webview never reloads the page underneath
  // the shell (FR-021: reloading re-reads the DOCUMENT — the application
  // view itself never reloads or restarts, no blank flash, no state reset).
  // Ctrl+R is matched with exactly one modifier held and no shift/alt, so
  // it cannot be a devtools-ish variant of it; every other key — and every
  // other modifier combination — falls through untouched, including find's
  // and zoom's chords (render-surface's handler) and the fullscreen pair.
  //
  // Outcome logging, the SAME convention the fullscreen arm below already
  // follows (success `console.log`, failure `console.error`): T-030 added
  // this arm as a bare `void emit(...)`, so a rejected emit was an unhandled
  // rejection with no log at the failure site and a fired chord left no
  // trace — the reload route was then indistinguishable from a dead one in
  // devtools, which is how T-033's owner report came in. The log records the
  // CHORD FIRING and the emit's outcome; what the shell answers with (a
  // silent `NoOp` for the empty view, an identical `Render` for an unchanged
  // file) is shell-side state and stays unlogged here (C6's surface).
  window.addEventListener("keydown", (keyboardEvent) => {
    const reloadChord =
      keyboardEvent.key === "F5" ||
      ((keyboardEvent.ctrlKey !== keyboardEvent.metaKey) &&
        !keyboardEvent.shiftKey &&
        !keyboardEvent.altKey &&
        keyboardEvent.key.toLowerCase() === "r");
    if (!reloadChord) return;
    keyboardEvent.preventDefault();
    const message: WebviewToShell = "refresh";
    void emit(WEBVIEW_TO_SHELL, message)
      .then(() => {
        console.log("bridge: reload chord -> refresh emitted");
      })
      .catch((error) => {
        console.error("bridge: reload chord emit failed:", error);
      });
  });

  // O11 fullscreen chord (W10 step 1, FR-016): F11 on Windows/Linux,
  // Ctrl+Cmd+F on macOS — the listener is UNCONDITIONAL (no ViewerState, no
  // document condition: the chord behaves the same in the empty view). The
  // match is exact on modifiers: F11 involves none, the macOS chord requires
  // BOTH ctrl and cmd, while W7's find binds exactly ONE modifier
  // (render-surface's handler), so no keydown event matches both handlers —
  // in either direction. The bridge consumes only its own chord; every other
  // shortcut (including find's Ctrl/Cmd+F) falls through untouched.
  const isMacPlatform = navigator.platform.toUpperCase().startsWith("MAC");
  window.addEventListener("keydown", (keyboardEvent) => {
    const fullscreenChord =
      keyboardEvent.key === "F11" ||
      (isMacPlatform &&
        keyboardEvent.ctrlKey &&
        keyboardEvent.metaKey &&
        keyboardEvent.key.toLowerCase() === "f");
    if (!fullscreenChord) return;
    keyboardEvent.preventDefault();
    // W10 step 2: read, then toggle — the getter is authoritative state (no
    // mirrored boolean that could drift), and setFullscreen(!current) is the
    // same capability-gated core command in both directions. The calls run
    // over Tauri's own IPC from the bridge, gated by DS-002's
    // core:window:allow-set-fullscreen; no contract message crosses (the
    // crossing set stays five since AR-1's grant, T-039). Logging is
    // console-local (design follow-up 4);
    // every non-success outcome is logged where it happens.
    void (async () => {
      try {
        const currentWindow = getCurrentWindow();
        const current = await currentWindow.isFullscreen();
        await currentWindow.setFullscreen(!current);
        console.log(`bridge: fullscreen chord -> ${!current}`);
      } catch (error) {
        console.error("bridge: fullscreen toggle failed:", error);
      }
    })();
  });

  // FR-001's keyboard route (W3 step 1, AR-1 granted at T-039): Ctrl+O on
  // Windows/Linux, Cmd+O on macOS — the frontend-chord class F5/Ctrl+R, F11
  // and render-surface's Ctrl+P/Ctrl+F already ride: exactly one of Ctrl/Cmd
  // held, no shift/alt, matched with `preventDefault()` and with NO menu
  // accelerator anywhere (W12 step 1 retired the accelerator object — the
  // File label SHOWS `Ctrl+O` as text; this arm is what acts on it). The
  // listener is unconditional (an empty view opens the dialog too) and `o`
  // is unclaimed by the other keydown arms, so no keydown is claimed twice.
  // The emission is field-less: `WebviewToShell.OpenDialog` carries no path —
  // the pick stays shell-side (DS-006, C4's no-path rule) — and the request
  // rides the event channel the other webview→shell messages already ride,
  // so the two-entry capability floor is untouched.
  window.addEventListener("keydown", (keyboardEvent) => {
    const openDialogChord =
      (keyboardEvent.ctrlKey !== keyboardEvent.metaKey) &&
      !keyboardEvent.shiftKey &&
      !keyboardEvent.altKey &&
      keyboardEvent.key.toLowerCase() === "o";
    if (!openDialogChord) return;
    keyboardEvent.preventDefault();
    // Outcome logging, the SAME convention the two chords above follow
    // (success `console.log`, failure `console.error`): the log records the
    // CHORD FIRING and the emit's outcome; what the shell answers with (the
    // dialog, or its cancellation) is shell-side and stays unlogged here.
    const message: WebviewToShell = "open_dialog";
    void emit(WEBVIEW_TO_SHELL, message)
      .then(() => {
        console.log("bridge: Ctrl+O chord -> open_dialog emitted");
      })
      .catch((error) => {
        console.error("bridge: Ctrl+O chord emit failed:", error);
      });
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
