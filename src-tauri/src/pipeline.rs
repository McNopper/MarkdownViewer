//! The open pipeline's shell glue (architecture component C3): the one
//! `open_path → to_payload → state → render` path that W2 steps 4–6, W3
//! steps 3–4, W4 step 3, W6(a) and W11's accepted drop all share, the
//! drag-drop intake's gate routing (FR-015), plus the `webview-to-shell`
//! dispatch. Decision logic lives in [`crate::open`] and [`crate::state`]
//! (headless, gate command 4); this module only wires them to the Tauri
//! handles (QA-003: keep the testable logic out of the framework glue).

use std::path::{Path, PathBuf};

use ipc_contract::{ReadError, RenderPayload, ShellToWebview, WebviewToShell};
use tauri::{AppHandle, Emitter, Manager};

use crate::clipboard::{self, PluginClipboard};
use crate::open::{drop_intake, open_path, to_payload};
use crate::state::{RefreshAnswer, SharedShellState, ShellState, Staged};

/// Design C4's two event channels, one per direction.
pub const SHELL_TO_WEBVIEW: &str = "shell-to-webview";
pub const WEBVIEW_TO_SHELL: &str = "webview-to-shell";

/// Run the single open pipeline on `path`: read → parse → project → state
/// transition → stage the render payload (presentation gate decides whether
/// it emits now or flushes at page load).
///
/// Callers: cold-start argv intake, the single-instance forward, the
/// File→Open dialog, refresh (the user's F5 **or** the bridge's
/// post-subscription startup request), the watcher's re-read, and the
/// accepted drag-drop (W11 step 5) — there is exactly one place a document
/// enters the app (architecture).
pub fn run_open(app: &AppHandle, path: &Path) {
    let result = open_path(path);
    // Arm the watcher only for a document that will be presented, and only
    // when the state does not already hold a live watch for this same path
    // (W4's re-read keeps the existing handle — design C3's one-handle
    // invariant, `ShellState::needs_fresh_watch`). C2's accepted edge: a
    // registration failure leaves `watch: None` — the document stays
    // presented, File→Open and refresh keep working, no error UI is invented
    // (Q-006), and the non-success outcome is logged here.
    let watch = if result.is_ok() {
        let needs_fresh = shell_state(app)
            .lock()
            .expect("shell state lock poisoned")
            .needs_fresh_watch(path);
        if !needs_fresh {
            None // the live same-path handle is carried by open_succeeded
        } else {
            match watcher::watch(path, watcher_sink(app.clone(), path.to_path_buf())) {
                Ok(handle) => Some(handle),
                Err(error) => {
                    eprintln!(
                        "shell: auto-refresh unavailable for {}: {error}",
                        path.display()
                    );
                    None
                }
            }
        }
    } else {
        None
    };
    let payload = to_payload(result);
    let unreadable = match &payload {
        RenderPayload::Unreadable(error) => Some(*error),
        RenderPayload::Document(_) => None,
    };
    present(
        app,
        |shell| match unreadable {
            None => shell.open_succeeded(path.to_path_buf(), watch),
            Some(error) => shell.open_failed(error),
        },
        payload,
    );
}

/// W11 steps 3–6 (FR-015, architecture AD-009): the drag-drop intake — the
/// shell-side route the native `DragDropEvent::Drop { paths }` feeds from
/// main.rs's builder callback (the webview never holds a path, so the drop
/// never crosses the contract). [`drop_intake`] decides **before any file
/// access**: an accepted single document re-enters the one open pipeline —
/// [`run_open`], where the old `WatchHandle` drops with the replaced state
/// and `watcher::watch` re-arms on the dropped path (step 5) — while a
/// rejected drop reaches `Unreadable` with no read behind it (step 4).
pub fn run_drop(app: &AppHandle, paths: Vec<PathBuf>) {
    match drop_intake(paths) {
        Ok(path) => run_open(app, &path),
        Err(error) => run_rejected_drop(app, error),
    }
}

/// W11 step 4: present a gate refusal — FR-006's one failure rule for drop
/// and dialog alike. The error replaces whatever is displayed (the state
/// moves to `Unreadable`, releasing the old document's watch — W6(a) step 2)
/// and rides the existing `render` message to `present`. No `open_path`, no
/// watcher registration: the gate already decided, so nothing here reads,
/// writes or arms anything.
fn run_rejected_drop(app: &AppHandle, error: ReadError) {
    present(
        app,
        |shell| shell.open_failed(error),
        to_payload(Err(error)),
    );
}

/// The state-transition + presentation tail [`run_open`] and the rejected
/// drop share: apply the transition, stage the payload, hand it to the
/// presentation gate (emit now or hold until page load — design C3). One
/// tail for both routes is what keeps FR-015's "one operation, one failure
/// rule" literal: accepted and refused differ only in the transition.
fn present(app: &AppHandle, transition: impl FnOnce(&mut ShellState), payload: RenderPayload) {
    let staged = {
        let mut shell = shell_state(app).lock().expect("shell state lock poisoned");
        transition(&mut shell);
        shell.stage(payload)
    };
    if let Staged::Emit(payload) = staged {
        emit_render(app, payload);
    }
}

/// The watcher's sink: both [`watcher::WatchEvent`]s run the same re-read
/// (W4 step 3) — a `Removed` event's re-read fails straight into W6(a)'s
/// `RenderPayload::Unreadable`, so the error channel already exists and no
/// new one is created. The handle is owned by the state; dropping it from
/// inside this very callback is safe by construction (the watcher's drop
/// never joins its thread).
fn watcher_sink(app: AppHandle, path: PathBuf) -> impl Fn(watcher::WatchEvent) + Send + 'static {
    move |_event| run_open(&app, &path)
}

/// Deliver one `webview-to-shell` message (the bridge's fire-and-forget
/// signals; four messages since O8 — DS-009). Matching on the borrowed
/// message keeps `message` itself available to the clipboard arm, which
/// hands the whole message to [`clipboard::deliver`] — the same function
/// gate command 4 drives with a recording fake.
pub fn handle_webview_message(app: &AppHandle, message: WebviewToShell) {
    match &message {
        WebviewToShell::Refresh => {
            // The user's F5 **or** the bridge's post-subscription startup
            // request (design C3's presentation gate, W4 step 5 / W2 step 9),
            // both answered by the SAME state-derived re-presentation:
            // `Document` ⇒ re-run the one open pipeline (the live same-path
            // watch is carried inside `run_open` — no re-arm), `Unreadable`
            // ⇒ rebuild the stored `ReadError` as the same payload and hand
            // it to the gate — no path held, so no re-read, no fs call —
            // `Empty` ⇒ silent no-op (nothing was ever held).
            let answer = shell_state(app)
                .lock()
                .expect("shell state lock poisoned")
                .refresh_answer();
            match answer {
                RefreshAnswer::Reread(path) => run_open(app, &path),
                RefreshAnswer::RePresent(payload) => {
                    // No state transition: the state already holds this exact
                    // `Unreadable` — only the payload is rebuilt (staged) and
                    // presented through the gate, exactly like every other arm.
                    present(app, |_shell| {}, payload);
                }
                RefreshAnswer::NoOp => {}
            }
        }
        WebviewToShell::BlockError(error) => {
            // FR-007's shell-side record: the signal's terminal home, in
            // memory only (SW-007); the visible badge is render-surface's.
            let recorded = shell_state(app)
                .lock()
                .expect("shell state lock poisoned")
                .record_block_error(*error);
            if !recorded {
                eprintln!("shell: block-error signal arrived for no presented document; ignored");
            }
        }
        WebviewToShell::WriteClipboard(_) => {
            // O8's fourth message (DS-009) — W8 step 6: the one arm with an
            // outside side effect, routed through `ClipboardPort` to the
            // plugin (AD-006). Nothing else in this function touches state,
            // so AC-018's "no file changes" leg holds by construction.
            clipboard::deliver(&message, &PluginClipboard::new(app));
        }
    }
}

/// The page-load hook's half of the presentation gate: hand the held first
/// payload to the webview at page load. In the measured interleaving this
/// lands BEFORE the bridge's `listen()` registration resolves (+717 ms vs
/// +718-720 ms), so the flush can emit into no listener — that loss is
/// repaired by the bridge's post-subscription startup request, answered
/// through the state-derived `Refresh` arm above (design C3's second half).
pub fn flush_pending_after_page_load(app: &AppHandle) {
    let held = shell_state(app)
        .lock()
        .expect("shell state lock poisoned")
        .page_loaded();
    if let Some(payload) = held {
        emit_render(app, payload);
    }
}

/// Emit one render payload on the `shell-to-webview` channel; every
/// non-success outcome is logged where it happens.
fn emit_render(app: &AppHandle, payload: RenderPayload) {
    if let Err(error) = app.emit(SHELL_TO_WEBVIEW, ShellToWebview::Render(payload)) {
        eprintln!("shell: cannot emit render payload: {error}");
    }
}

/// The managed state behind one `Mutex` (see [`crate::state`]).
fn shell_state(app: &AppHandle) -> &'_ SharedShellState {
    app.state::<SharedShellState>().inner()
}
