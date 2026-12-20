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
//             window keydown → Alt+ArrowLeft → emit Back (FR-031's chord
//             route — AR-3 granted at T-079, O36 row 13: exactly Alt held,
//             no Ctrl/Cmd/Shift; `ArrowLeft` is unclaimed elsewhere)
//             window keydown → Ctrl/Cmd+W → emit CloseDocument (FR-032's
//             chord route — AR-3 granted at T-079, O36 row 21: the Ctrl+O /
//             Ctrl+F family rule; `w` is unclaimed elsewhere)
//             document listener for "mv:block-error" (C5's CustomEvent — not
//             a module edge; DS-007)
//             document listener for "mv:write-clipboard" (C5's copy
//             CustomEvent - not a module edge; DS-009's second use of the
//             DS-007 pattern)
//             document listener for "mv:tab-action" (O41's tab strip - the
//             third use of the DS-007 pattern; the detail IS the contract's
//             TabAction {action, tab} forwarded unchanged as the EIGHTH
//             crossing message, AR-4 at T-095 - an ordinal, never a path)
//             document listener for "mv:escape" (O36 item 2, DS-030 (1)'s
//             SEAM 3: render-surface's unconsumed Esc reflex — find bar
//             closed first, fullscreen second; `isFullscreen()` gates
//             `setFullscreen(false)` on the ALREADY-GRANTED
//             core:window:allow-set-fullscreen entry — no message, no
//             capability, no second export, the window API stays bridge-side)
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
  type TabAction,
  type WebviewToShell,
} from "../contract/messages";
import { present } from "../render-surface/render-surface";

/** Design C4's two channels — the same literal names the shell emits on. */
const SHELL_TO_WEBVIEW = "shell-to-webview";
const WEBVIEW_TO_SHELL = "webview-to-shell";

/** Wire the page once: the subscription plus its startup request, the
 *  F5/Ctrl+R reload chord, the fullscreen chord, the Ctrl+O open-dialog
 *  chord (AR-1, T-039), AR-3's two granted chords (Alt+← → Back, Ctrl+W →
 *  CloseDocument, T-079), the `mv:escape` reflex (DS-030 (1) seam 3), and
 *  the two CustomEvent forwards. */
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
    // Same message, second trigger (F5/Ctrl+R is the user side) - the set
    // is eight since AR-4's grant (T-095), and this arm adds none of them.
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
  // message, same spelling, no variant of its own; eight messages since
  // AR-4's grant, T-095; W4 step 5).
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
    // crossing set stays eight since AR-4's grant, T-095 - this chord asks
    // for none of them). Logging is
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

  // AR-3's granted sixth chord (O36 row 13, FR-031's chord half — GRANTED at
  // T-079, `26bbdc2`): Alt+← — "exactly Alt held, no Ctrl/Cmd/Shift" (row
  // 13's modifier spelling) — emits the FIELD-LESS `Back` request, wire
  // `"back"`, a bare string on the wire like `Refresh`/`open_dialog`. The
  // shell re-runs the same state-derived history step File→Back runs (one
  // implementation, two triggers); no path, no history entry and no window
  // flag cross, so C4's no-path rule and the two-entry capability floor both
  // stand. `ArrowLeft` is claimed by no other keydown arm (the chords above
  // and render-surface's find/print/zoom handler), so no keydown matches two
  // handlers. The listener is unconditional, like every chord here; row 13's
  // platform note (WebView2's browser accelerators may swallow `Alt+←` on a
  // target) is the owner-run probe's datum — a chord that cannot arrive is a
  // finding carried up, never a silently dead arm (DS-030 (2)'s quoted class).
  window.addEventListener("keydown", (keyboardEvent) => {
    const backChord =
      keyboardEvent.altKey &&
      !keyboardEvent.ctrlKey &&
      !keyboardEvent.metaKey &&
      !keyboardEvent.shiftKey &&
      keyboardEvent.key === "ArrowLeft";
    if (!backChord) return;
    keyboardEvent.preventDefault();
    // Outcome logging, the SAME convention the chords above follow (success
    // `console.log`, failure `console.error`); what the shell answers with
    // (the history step, or its inert end) is shell-side and unlogged here.
    const message: WebviewToShell = "back";
    void emit(WEBVIEW_TO_SHELL, message)
      .then(() => {
        console.log("bridge: Alt+ArrowLeft chord -> back emitted");
      })
      .catch((error) => {
        console.error("bridge: Alt+ArrowLeft chord emit failed:", error);
      });
  });

  // AR-8's granted NINTH chord (O47 / FR-045): Alt+ArrowRight - the exact
  // mirror of the Back chord above (Alt held, no Ctrl/Cmd/Shift;
  // `ArrowRight` is claimed by no other keydown arm), emitting the
  // field-less `"forward"` the mirror step runs on.
  window.addEventListener("keydown", (keyboardEvent) => {
    const forwardChord =
      keyboardEvent.altKey &&
      !keyboardEvent.ctrlKey &&
      !keyboardEvent.metaKey &&
      !keyboardEvent.shiftKey &&
      keyboardEvent.key === "ArrowRight";
    if (!forwardChord) return;
    keyboardEvent.preventDefault();
    const message: WebviewToShell = "forward";
    void emit(WEBVIEW_TO_SHELL, message)
      .then(() => {
        console.log("bridge: Alt+ArrowRight chord -> forward emitted");
      })
      .catch((error) => {
        console.error("bridge: Alt+ArrowRight chord emit failed:", error);
      });
  });

  // AR-9's granted TENTH chord (P1's browser-parity keys, T-167):
  // Ctrl+Shift+T - the browser's "reopen closed tab", the exact family rule
  // Ctrl+O / Ctrl+W use (exactly one of Ctrl/Cmd held) plus Shift. Emits the
  // field-less `"reopen_closed_tab"`; the shell pops its CLOSED-TAB stack
  // (its own memory - no path crosses, C4) and runs the one open pipeline.
  // `t` is claimed by no other keydown arm, so no keydown matches two
  // handlers; the empty-stack press is the shell's logged no-op.
  window.addEventListener("keydown", (keyboardEvent) => {
    const reopenChord =
      (keyboardEvent.ctrlKey !== keyboardEvent.metaKey) &&
      keyboardEvent.shiftKey &&
      !keyboardEvent.altKey &&
      keyboardEvent.key.toLowerCase() === "t";
    if (!reopenChord) return;
    keyboardEvent.preventDefault();
    const message: WebviewToShell = "reopen_closed_tab";
    void emit(WEBVIEW_TO_SHELL, message)
      .then(() => {
        console.log("bridge: Ctrl+Shift+T chord -> reopen_closed_tab emitted");
      })
      .catch((error) => {
        console.error("bridge: Ctrl+Shift+T chord emit failed:", error);
      });
  });

  // AR-8's navbar BUTTON routes (O47 / FR-045): the navbar's Back/Forward/
  // Reload buttons dispatch `mv:nav-back` / `mv:nav-forward` /
  // `mv:nav-reload` (DS-007's CustomEvent pattern, the mv:tab-action
  // family's fourth use) and this bridge forwards the FIELD-LESS messages -
  // the same spellings the chords emit (one primitive, three routes).
  document.addEventListener("mv:nav-back", () => {
    const message: WebviewToShell = "back";
    void emit(WEBVIEW_TO_SHELL, message).catch((error) => {
      console.error("bridge: mv:nav-back emit failed:", error);
    });
  });
  document.addEventListener("mv:nav-forward", () => {
    const message: WebviewToShell = "forward";
    void emit(WEBVIEW_TO_SHELL, message).catch((error) => {
      console.error("bridge: mv:nav-forward emit failed:", error);
    });
  });
  document.addEventListener("mv:nav-reload", () => {
    const message: WebviewToShell = "refresh";
    void emit(WEBVIEW_TO_SHELL, message).catch((error) => {
      console.error("bridge: mv:nav-reload emit failed:", error);
    });
  });

  // AR-3's granted seventh chord (O36 row 21, FR-032's chord half - GRANTED
  // at T-079, `26bbdc2`): Ctrl+W - "the family rule Ctrl+O / Ctrl+F already
  // use" (exactly one of Ctrl/Cmd held, no shift/alt) — emits the FIELD-LESS
  // `CloseDocument` request, wire `"close_document"`. The shell re-runs the
  // same close step File→Close runs: the document closes, the window STAYS
  // (FR-032's ruling holds by construction — the variant is field-less, so
  // there is no window flag to carry: the chord means "close the document",
  // never "quit"). `w` is claimed by no other keydown arm, so no keydown
  // matches two handlers; Cmd+W's availability on macOS is the owner-run
  // probe's datum (row 21 says so).
  window.addEventListener("keydown", (keyboardEvent) => {
    const closeChord =
      (keyboardEvent.ctrlKey !== keyboardEvent.metaKey) &&
      !keyboardEvent.shiftKey &&
      !keyboardEvent.altKey &&
      keyboardEvent.key.toLowerCase() === "w";
    if (!closeChord) return;
    keyboardEvent.preventDefault();
    // Outcome logging, the SAME convention the chords above follow.
    const message: WebviewToShell = "close_document";
    void emit(WEBVIEW_TO_SHELL, message)
      .then(() => {
        console.log("bridge: Ctrl+W chord -> close_document emitted");
      })
      .catch((error) => {
        console.error("bridge: Ctrl+W chord emit failed:", error);
      });
  });

  // DS-030 (1) SEAM 3 (O36 item 2, FR-016): Esc priority is three seams in
  // ONE order — the query box consumes the press while it has focus
  // (`stopPropagation` added to its Escape branch, seam 1),
  // `onDocumentKeyDown` closes an open find bar first and dispatches the
  // `"mv:escape"` CustomEvent only when nothing consumed it (seam 2, the
  // render-surface side of this DS-007 pattern), and THIS arm is the third:
  // `mv:escape` → `isFullscreen()` → true ⇒ `setFullscreen(false)` (logged by
  // the arm's own convention), false ⇒ no-op. So in "fullscreen + find open"
  // the FIRST Esc closes the bar and the window STAYS fullscreen, and the
  // NEXT press exits — the stopPropagation guarantee at seam 1 is what keeps
  // seam 2 from reading a just-closed bar as "closed" on that first press.
  // Window state lives only shell/bridge-side: the page does not know and
  // need not know. The exit rides the ALREADY-GRANTED
  // core:window:allow-set-fullscreen entry — no new message, no new
  // capability, no second export, the window API stays bridge-side (D4/D5,
  // row 2's C6 surface pin: this listener is the allowed-surface line).
  document.addEventListener("mv:escape", () => {
    void (async () => {
      try {
        const currentWindow = getCurrentWindow();
        if (await currentWindow.isFullscreen()) {
          await currentWindow.setFullscreen(false);
          console.log("bridge: mv:escape -> exited fullscreen");
        }
      } catch (error) {
        console.error("bridge: mv:escape fullscreen exit failed:", error);
      }
    })();
  });

  // C5's block-error CustomEvent → `WebviewToShell.BlockError`, forwarded
  // unchanged (the detail already is the contract's BlockError).
  document.addEventListener("mv:block-error", (event) => {
    const detail = (event as CustomEvent<BlockError>).detail;
    const message: WebviewToShell = { block_error: detail };
    void emit(WEBVIEW_TO_SHELL, message);
  });

  // O8's fourth message (W8 step 5): C5's `mv:write-clipboard` CustomEvent →
  // `WebviewToShell.WriteClipboard`, forwarded unchanged - no inspection, no
  // conversion, no plugin import (DS-009 / D4/D5 literal).
  document.addEventListener("mv:write-clipboard", (event) => {
    const detail = (event as CustomEvent<ClipboardWrite>).detail;
    const message: WebviewToShell = { write_clipboard: detail };
    void emit(WEBVIEW_TO_SHELL, message);
  });

  // AR-4's EIGHTH message (T-095, O41): C5's `mv:tab-action` CustomEvent →
  // `WebviewToShell.TabAction`, forwarded unchanged - the detail already IS
  // the contract's TabAction ({action, tab}: an ORDINAL, never a path -
  // AR-4's ruling-2 bound held on this side too). Outcome logging follows
  // the chords' convention; what the shell answers (the present that carries
  // the new tab list) is state and stays unlogged here.
  document.addEventListener("mv:tab-action", (event) => {
    const detail = (event as CustomEvent<TabAction>).detail;
    const message: WebviewToShell = { tab_action: detail };
    void emit(WEBVIEW_TO_SHELL, message)
      .then(() => {
        console.log(`bridge: mv:tab-action -> ${detail.action} ${detail.tab}`);
      })
      .catch((error) => {
        console.error("bridge: mv:tab-action emit failed:", error);
      });
  });
}
