//! The open pipeline's shell glue (architecture component C3): the one
//! `open_path → to_payload → state → render` path that W2 steps 4–6, W3
//! steps 3–4, W4 step 3, W6(a) and W11's accepted drop all share, the
//! drag-drop intake's gate routing (FR-015), plus the `webview-to-shell`
//! dispatch and the file-backed intake trace [`trace`] left at the chain's key
//! points (T-032 - observation only). Decision logic lives in [`crate::open`]
//! and [`crate::state`] (headless, gate command 4); this module only wires them
//! to the Tauri handles (QA-003: keep the testable logic out of the framework
//! glue).

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use ipc_contract::{
    LayoutMode, ReadError, RenderPayload, RenderView, ShellToWebview, ViewSettings, WebviewToShell,
    ZoomCommand,
};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager};

use crate::clipboard::{self, PluginClipboard};
use crate::open::{drop_intake, open_path, to_payload};
use crate::state::{RefreshAnswer, SharedShellState, ShellState, Staged, UnreadableRetry};

/// Design C4's two event channels, one per direction.
pub const SHELL_TO_WEBVIEW: &str = "shell-to-webview";
pub const WEBVIEW_TO_SHELL: &str = "webview-to-shell";

/// Run the single open pipeline on `path`: read → parse → project → state
/// transition → stage the render payload (presentation gate decides whether
/// it emits now or flushes at page load).
///
/// Callers: cold-start argv intake, the single-instance forward, the
/// File→Open dialog, refresh (the user's F5 **or Ctrl+R**, File→Reload, **or**
/// the bridge's post-subscription startup request), the watcher's re-read, and
/// the accepted drag-drop (W11 step 5) — there is exactly one place a document
/// enters the app (architecture).
pub fn run_open(app: &AppHandle, path: &Path) {
    trace(&format!("run_open: entry {}", path.display()));
    let result = open_path(path);
    match result.as_ref() {
        Ok(_) => trace("run_open: read OK"),
        Err(error) => trace(&format!("run_open: read FAILED {:?}", error.kind)),
    }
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
            // W6(a) step 2 / DS-019: an open-path failure records WHAT a
            // reload retries — the `Open` entry — so FR-021's matrix can try
            // this exact document again and the kind never flips across
            // retries (the entry, not just the reason, is retained).
            Some(error) => {
                shell.open_failed(error, Some(UnreadableRetry::Open(path.to_path_buf())))
            }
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
    trace(&format!(
        "run_drop: entry, {} path(s) {paths:?}",
        paths.len()
    ));
    // W11 step 4 / DS-019: the rejection records WHAT to retry alongside the
    // error — a single dropped item names one document (`Gated`), while a
    // multi-item (or empty) drop names none (`None`: there is no "that
    // document" to try, so reload re-presents the recorded error). Decided
    // from the paths alone, before the gate runs; the gate's outcome does not
    // change it.
    let retry = match paths.len() {
        1 => paths
            .first()
            .map(|path| UnreadableRetry::Gated(path.clone())),
        _ => None,
    };
    let verdict = drop_intake(paths);
    trace_gate(&verdict);
    match verdict {
        Ok(path) => run_open(app, &path),
        Err(error) => run_rejected_drop(app, error, retry),
    }
}

/// W11 step 4: present a gate refusal — FR-006's one failure rule for drop
/// and dialog alike. The error replaces whatever is displayed (the state
/// moves to `Unreadable`, releasing the old document's watch — W6(a) step 2)
/// and rides the existing `render` message to `present`, carrying the `retry`
/// entry [`run_drop`] recorded for it (DS-019). No `open_path`, no
/// watcher registration: the gate already decided, so nothing here reads,
/// writes or arms anything.
fn run_rejected_drop(app: &AppHandle, error: ReadError, retry: Option<UnreadableRetry>) {
    present(
        app,
        |shell| shell.open_failed(error, retry),
        to_payload(Err(error)),
    );
}

/// The state-transition + presentation tail [`run_open`] and the rejected
/// drop share: apply the transition, stage the payload, hand it to the
/// presentation gate (emit now or hold until page load — design C3). One
/// tail for both routes is what keeps FR-015's "one operation, one failure
/// rule" literal: accepted and refused differ only in the transition.
fn present(app: &AppHandle, transition: impl FnOnce(&mut ShellState), payload: RenderPayload) {
    let label = payload_label(&payload);
    let staged = {
        let mut shell = shell_state(app).lock().expect("shell state lock poisoned");
        transition(&mut shell);
        shell.stage(payload)
    };
    match staged {
        Staged::Emit(payload) => {
            trace(&format!("present: emit now ({label})"));
            emit_render(app, document_view(payload));
        }
        // The presentation gate's held arm: the payload is parked in `pending`
        // until `flush_pending_after_page_load` delivers it, and that flush's
        // trace line records the delivery.
        Staged::Held => trace(&format!("present: HELD until page load ({label})")),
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
/// signals; five messages since AR-1's grant — DS-009's fourth, T-039's
/// fifth). Matching on the borrowed
/// message keeps `message` itself available to the clipboard arm, which
/// hands the whole message to [`clipboard::deliver`] — the same function
/// gate command 4 drives with a recording fake.
pub fn handle_webview_message(app: &AppHandle, message: WebviewToShell) {
    match &message {
        WebviewToShell::Refresh => {
            // The user's F5 **or Ctrl+R** (FR-021's browser-typical chords),
            // File→Reload (W12 step 7, shell-direct), **or** the bridge's
            // post-subscription startup request (design C3's presentation
            // gate, W4 step 5 / W2 step 9) — ONE state-derived answer for
            // every one of them: no field distinguishes startup from manual,
            // deliberately (`Refresh` carries none — DS-019's
            // no-distinguishable-intent decision), and the arm needs none:
            // the state alone says what to deliver. Per state —
            // `Document` ⇒ re-run the one open pipeline (the live same-path
            // watch is carried inside `run_open` — no re-arm);
            // `Unreadable` ⇒ re-run the RECORDED retry entry (FR-021's
            // matrix): `Open(path)` re-runs the open path — a healed document
            // replaces the error with content, a still-broken one re-enters
            // the failure with the SAME entry, so the visible kind can never
            // flip — `Gated(path)` re-runs the gate (the same gate, the
            // deterministic `NotTextFile`), and `retry: None` (multi-item
            // drop, no document ever named) re-presents the stored reason:
            // THAT cell is T-021's structural-no-fs line, carried forward —
            // the answer carries a payload and no path, so the arm cannot
            // re-read or touch the fs there, only re-deliver; `Empty` ⇒
            // silent no-op (nothing was ever held). Every branch above emits
            // whenever the state holds a presentation — the delivery
            // guarantee W2 step 9 bought, preserved under FR-021.
            let answer = shell_state(app)
                .lock()
                .expect("shell state lock poisoned")
                .refresh_answer();
            match answer {
                RefreshAnswer::Reread(path) => run_open(app, &path),
                RefreshAnswer::Retry(entry) => match entry {
                    // The same entry re-runs: the open path for `Open`, the
                    // acceptance gate for `Gated` (kind stability is why the
                    // entry was recorded — the gate, never `open_path`,
                    // decides `NotTextFile`).
                    UnreadableRetry::Open(path) => run_open(app, &path),
                    UnreadableRetry::Gated(path) => {
                        let verdict = drop_intake(vec![path]);
                        trace_gate(&verdict);
                        match verdict {
                            Ok(accepted) => run_open(app, &accepted),
                            Err(error) => {
                                // Still refused: the deterministic gate error
                                // equals the recorded one — re-present it through
                                // the gate; the state (error + entry) already
                                // holds exactly this, so no transition is needed.
                                present(app, |_shell| {}, to_payload(Err(error)));
                            }
                        }
                    }
                },
                RefreshAnswer::RePresent(payload) => {
                    // `retry: None`: no state transition — the state already
                    // holds this exact `Unreadable` — only the payload is
                    // rebuilt (staged) and presented through the gate,
                    // exactly like every other arm.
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
        WebviewToShell::OpenDialog => {
            // AR-1's granted fifth message (T-039) — W3 step 1: FR-001's
            // Ctrl+O chord's field-less request runs the SAME dialog flow
            // File→Open runs — `main.rs`'s one pick path (DS-006: the
            // dialog, the filter and the path all stay shell-side), whose
            // callback then enters the one open pipeline. No path crosses
            // (C4), no capability entry, no duplicated dialog code, and a
            // cancelled dialog changes nothing (W3 step 2).
            crate::open_file_dialog(app);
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
    match held {
        Some(payload) => {
            trace(&format!(
                "page load: flushing the held payload ({})",
                payload_label(&payload)
            ));
            emit_render(app, document_view(payload));
        }
        None => trace("page load: no held payload"),
    }
}

// ---------------------------------------------------------------------------
// T-032's intake trace (KEPT AS LOGGING - the debugging discipline's "every
// engine outcome that is not success is logged where it happens", made
// durable for the one chain this app cannot exercise headlessly: a real OS
// drag. It writes a FILE, so the owner's live run can be read back after the
// fact without a terminal, and it observes only - it never changes what the
// chain does.
// ---------------------------------------------------------------------------

/// The process-lifetime anchor every line is measured against (so an
/// append-only file still reads as one run per process).
static TRACE_START: OnceLock<Instant> = OnceLock::new();

/// The trace's destination: `MDVIEWER_DROP_TRACE=<path>` redirects it and the
/// value `off` disables it; unset, the platform temp dir keeps the app
/// portable - the trace lands in `markdownviewer-drop-trace.log` under
/// `std::env::temp_dir()` and nowhere else: no evidence-directory
/// preference, no machine-specific path of any kind (T-058's public-share
/// rule). A missing directory is never created and never fails the drop, it
/// only moves the trace.
fn trace_file() -> Option<PathBuf> {
    trace_file_from(std::env::var("MDVIEWER_DROP_TRACE").ok())
}

/// [`trace_file`]'s decision on the raw variable value, extracted so the
/// contract is unit-tested without touching the process environment
/// (`None` = unset or unreadable, `""` = not a redirect).
fn trace_file_from(variable: Option<String>) -> Option<PathBuf> {
    match variable {
        Some(value) if value.eq_ignore_ascii_case("off") => None,
        Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
        _ => Some(std::env::temp_dir().join("markdownviewer-drop-trace.log")),
    }
}

/// One trace line: `[pid <pid> +<ms since start>] <message>`, appended. A
/// trace that cannot be written is logged where it happens (stderr) - never a
/// crash, and never silently swallowed: the drop carries on either way.
pub(crate) fn trace(message: &str) {
    let Some(path) = trace_file() else {
        return;
    };
    let elapsed = TRACE_START.get_or_init(Instant::now).elapsed().as_millis();
    match OpenOptions::new().create(true).append(true).open(&path) {
        Ok(mut file) => {
            if let Err(error) =
                writeln!(file, "[pid {} +{elapsed}ms] {message}", std::process::id())
            {
                eprintln!(
                    "shell: cannot write the intake trace {}: {error}",
                    path.display()
                );
            }
        }
        Err(error) => eprintln!(
            "shell: cannot open the intake trace {}: {error}",
            path.display()
        ),
    }
}

/// The drag-drop probe's line per OS gesture step, from whichever listener
/// saw it (`listener` names the two disjoint sets tauri keeps - see
/// main.rs's builder). `Over` fires once per pointer move and would bury the
/// verdict lines, so it is not traced: `Enter` already proves the drop target
/// is live and the handler chain reached Rust.
pub(crate) fn trace_drag(listener: &str, event: &DragDropEvent) {
    let step = match event {
        DragDropEvent::Over { .. } => return,
        DragDropEvent::Enter { paths, .. } => format!("enter, {} path(s) {paths:?}", paths.len()),
        DragDropEvent::Drop { paths, .. } => format!("drop, {} path(s) {paths:?}", paths.len()),
        DragDropEvent::Leave => "leave".to_string(),
        other => format!("other {other:?}"),
    };
    trace(&format!("drag {listener}: {step}"));
}

/// The gate's verdict as one trace line (the drop's decision, including the
/// refusal kind), shared by this module's two [`drop_intake`] call sites so
/// the trace cannot drift from what the chain actually decided.
fn trace_gate(verdict: &Result<PathBuf, ReadError>) {
    match verdict {
        Ok(path) => trace(&format!("drop_intake: ACCEPT {}", path.display())),
        Err(error) => trace(&format!("drop_intake: REFUSE {:?}", error.kind)),
    }
}

/// What one payload is, as a trace fragment: enough to tell a rendered
/// document from a failure without logging content.
fn payload_label(payload: &RenderPayload) -> String {
    match payload {
        RenderPayload::Document(document) => {
            format!("document, {} html bytes", document.html.len())
        }
        RenderPayload::Unreadable(error) => format!("unreadable {:?}", error.kind),
    }
}

/// The shell's CURRENT layout mode — T-037's session-side copy of the value
/// the View menu marks, with exactly one writer: the menu's layout handler
/// (DS-020's single-writer rule — the frontend keeps no layout store, so the
/// two sides cannot drift). It is stamped on **every** render, per DS-020:
/// "any paint produced by a render already has the stored layout", so a
/// re-read or a refresh can never flip the surface back to the launch default
/// after the owner picked DIN A4. The default `Infinite` (FR-025 / W12 step
/// 8) is what an ABSENT record seeds — since T-038 the value is seeded from
/// the settings record at setup by [`seed_layout`], and T-038's skin arm also
/// READS it to compose its record write (W17 step 4: the record always
/// carries both keys), which is why it is `pub` — still one session copy,
/// still one writer.
static CURRENT_LAYOUT: Mutex<LayoutMode> = Mutex::new(LayoutMode::Infinite);

/// The shell's idea of the current layout — one lock read per render, plus
/// the skin arm's record-write read (W17 step 4).
pub fn current_layout() -> LayoutMode {
    *CURRENT_LAYOUT.lock().expect("current layout lock poisoned")
}

/// T-037's hand-off to T-038 ("T-038 seeds it from the settings record at
/// setup"): the record's stored layout becomes the session value BEFORE any
/// render can be emitted (`launch_from_cold_argv` runs after setup returns),
/// so the first paint already carries `view.layout` from the record —
/// DS-020 startup step 6: "the first paint that shows content shows it in
/// the stored layout". A seed, not a selection: it writes the session copy
/// only — no emit (nothing subscribes until the page loads), no record write
/// (setup writes nothing; W17 step 4 is write-on-SELECT, and step 5: "Quit:
/// writes nothing").
pub fn seed_layout(layout: LayoutMode) {
    *CURRENT_LAYOUT.lock().expect("current layout lock poisoned") = layout;
}

/// One document/error presentation, wrapped the way DS-020's shape carries
/// it: `payload: Some` plus the current `view` (the layout the surface
/// applies with the swap). The `zoom` half of [`ViewSettings`] is `None`
/// here by construction (DS-022 invariant (i)): a document render replays
/// settled state only — a stale step can never ride one.
fn document_view(payload: RenderPayload) -> RenderView {
    RenderView {
        payload: Some(payload),
        view: ViewSettings {
            layout: current_layout(),
            zoom: None,
        },
    }
}

/// W12 step 3b (FR-024 → DS-020): the layout menu click's shell-side motion —
/// record the choice as the shell's current layout, then emit the **view-only**
/// `Render` on the existing `shell-to-webview` channel: `payload: None` +
/// `view.layout` set. No file read, no parse, no `ViewerState` transition: the
/// bridge routes it to `present`, which flips `data-layout` with W15 step 4's
/// anchor rule and swaps nothing — and in `Empty`/`Unreadable` the flip still
/// lands, so the surface can never drift from what the menu marks. The set's
/// count stays five (still one shell→webview message), the capability floor
/// stays two, no eval. The `zoom` field is written `None` here (DS-022
/// invariant (i)): only a menu ZOOM click carries a step, and this layout arm
/// is not it — every other emission replays settled state, byte-identical to
/// the pre-field wire.
///
/// It deliberately bypasses the presentation gate (`ShellState::stage`): that
/// gate holds a PAYLOAD waiting for the page to load, while this message
/// carries none — and if it were emitted into an unsubscribed page, the next
/// document render still stamps the same [`current_layout`], so no drift is
/// possible either way.
pub fn select_layout(app: &AppHandle, layout: LayoutMode) {
    *CURRENT_LAYOUT.lock().expect("current layout lock poisoned") = layout;
    emit_render(
        app,
        RenderView {
            payload: None,
            view: ViewSettings { layout, zoom: None },
        },
    );
}

/// W12 step 3d (O25 → DS-022): the menu ZOOM click's shell-side motion — the
/// SAME view-only `Render` [`select_layout`] emits, carrying DS-022's
/// **one-shot step** beside the record's unchanged layout:
/// `RenderView { payload: None, view: { layout: <record>, zoom: In|Out|Reset } }`
/// on the existing `shell-to-webview` channel. Nothing is written — no mark
/// (the scale is never reported shell-side), no `store_view_settings` (the
/// shell owns no zoom), no `set_theme` — and the set's count stays five
/// (one field on one variant), the capability floor stays two, no eval.
/// `layout` goes along unchanged (the session copy — single writer, so
/// nothing can drift); `zoom` is present ONLY on this click's emission
/// (`Some` here, `None` on every other emission — DS-022 invariant (i)), so
/// the bridge relays it into the very step functions the chords run.
pub fn menu_zoom(app: &AppHandle, zoom: ZoomCommand) {
    emit_render(
        app,
        RenderView {
            payload: None,
            view: ViewSettings {
                layout: current_layout(),
                zoom: Some(zoom),
            },
        },
    );
}

/// Emit one `RenderView` on the `shell-to-webview` channel — the widened shape
/// DS-020 picked: `payload: Some` presents a document/error exactly as before,
/// `payload: None` is the view-only update, and **both ride this one emit
/// path** (design C5's widened `present` is the receiving half). Every
/// non-success outcome is logged where it happens, and the trace line records
/// which form went out.
fn emit_render(app: &AppHandle, view: RenderView) {
    let label = match &view.payload {
        Some(payload) => payload_label(payload),
        None => "view-only update".to_string(),
    };
    match app.emit(SHELL_TO_WEBVIEW, ShellToWebview::Render(view)) {
        Ok(()) => trace(&format!("emit render: delivered ({label})")),
        Err(error) => {
            trace(&format!("emit render: FAILED {error} ({label})"));
            eprintln!("shell: cannot emit render view: {error}");
        }
    }
}

/// The managed state behind one `Mutex` (see [`crate::state`]).
fn shell_state(app: &AppHandle) -> &'_ SharedShellState {
    app.state::<SharedShellState>().inner()
}

// ---------------------------------------------------------------------------
// T-058 (public-share hygiene): trace_file()'s destination contract. The
// machine-specific coordinator preference T-032 left in shipped source is
// gone, and the search that found it found NO pin asserting it (its only
// reader was trace_file itself) - so these are NEW teeth, not a
// re-derivation: two units drive the pure decision (behaviour, no process
// environment mutated), one source pin reads the code the app actually runs
// (sliced before this module, so no string quoted here can satisfy it) and
// keeps the machine path gone. Census delta: +3 units (recorded on T-058).
// ---------------------------------------------------------------------------
#[cfg(test)]
mod trace_destination {
    use super::trace_file_from;

    /// The default the contract names - one file under the platform temp dir.
    fn default_file() -> std::path::PathBuf {
        std::env::temp_dir().join("markdownviewer-drop-trace.log")
    }

    /// `trace_file`'s own region of `pipeline.rs`: from its doc comment to
    /// the next function's, so the pin can only be satisfied by the
    /// declarations in between, never by a neighbouring block.
    fn trace_region() -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/pipeline.rs");
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        let tests_at = source
            .find("#[cfg(test)]")
            .unwrap_or_else(|| panic!("pipeline.rs: expected a `#[cfg(test)]` module"));
        let code = &source[..tests_at];
        let start = code
            .find("/// The trace's destination:")
            .unwrap_or_else(|| panic!("pipeline.rs: expected trace_file's doc comment"));
        let end = code[start..]
            .find("/// One trace line:")
            .map(|offset| start + offset)
            .unwrap_or_else(|| {
                panic!("pipeline.rs: expected trace()'s doc comment after trace_file")
            });
        code[start..end].to_string()
    }

    /// Unset/unreadable ⇒ the platform temp dir and nothing else - the
    /// portable branch is the WHOLE default (T-058: no coordinator directory
    /// preference can win on any machine).
    #[test]
    fn unset_lands_in_the_platform_temp_dir_only() {
        assert_eq!(trace_file_from(None), Some(default_file()));
    }

    /// The environment override still redirects (`<path>` wins, `off`
    /// disables, empty is not a redirect) - the one supported way to point
    /// the trace somewhere else, unchanged by T-058.
    #[test]
    fn the_env_override_still_redirects() {
        let redirected = std::env::temp_dir().join("mdviewer-trace-override-pin.log");
        assert_eq!(
            trace_file_from(Some(redirected.to_string_lossy().into_owned())),
            Some(redirected)
        );
        assert_eq!(trace_file_from(Some(String::from("off"))), None);
        assert_eq!(trace_file_from(Some(String::from("OFF"))), None);
        assert_eq!(trace_file_from(Some(String::new())), Some(default_file()));
    }

    /// The source pin: shipped `trace_file` carries the env override, carries
    /// the temp default, and carries NO machine path, no drive-rooted literal,
    /// no directory-existence preference and no coordinator branch - the
    /// failure mode T-058 removes cannot come back silently.
    #[test]
    fn the_shipped_trace_source_carries_no_machine_path() {
        let region = trace_region();
        assert!(
            region.contains(r#"MDVIEWER_DROP_TRACE"#),
            "trace_file keeps its environment override"
        );
        assert!(
            region.contains(r#"std::env::temp_dir().join("markdownviewer-drop-trace.log")"#),
            "trace_file keeps the platform temp default"
        );
        for banned in [r#"C:\"#, "is_dir()", "coordinator", "HephaestusTest"] {
            assert!(
                !region.contains(banned),
                "trace_file must not carry `{banned}` (machine-specific preference): {region}"
            );
        }
    }
}
