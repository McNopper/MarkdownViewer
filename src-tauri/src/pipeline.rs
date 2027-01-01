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
    DragCommand, FitCommand, LayoutMode, ReadError, RenderPayload, RenderView, ShellToWebview,
    ViewAction, ViewSettings, WebviewToShell, ZoomCommand,
};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager};

use crate::clipboard::{self, PluginClipboard};
use crate::open::{drop_intake, open_path, to_payload};
use crate::state::{
    CloseOutcome, RefreshAnswer, SharedShellState, ShellState, Staged, UnreadableRetry,
};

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
    run_open_with_anchor(app, path, None);
}

/// AR-7 (FR-044): the anchor-carrying open form - the tab-marker route's
/// fragment half lands with the opened tab's payload (the page jumps after
/// the paint; FR-002's dedupe clause still activates an already-open
/// target). `run_open` (every existing caller) passes none.
pub fn run_open_with_anchor(app: &AppHandle, path: &Path, anchor: Option<&str>) {
    run_open_with(app, path, anchor);
}

/// [`run_open`] over the anchor - the one open pipeline (every route:
/// dialog, argv, drop, recents, refresh, watcher, the tab-marker route).
/// The departure note is unconditional here (a same-path re-read pushes
/// nothing); the HISTORY STEPS do not run this fn at all - they navigate
/// the tab in place (`run_navigate_in_tab`, FR-045/O47), which is what
/// keeps "stepping never grows the stacks" literally true.
fn run_open_with(app: &AppHandle, path: &Path, anchor: Option<&str>) {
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
    let mut payload = to_payload(result);
    if let (Some(anchor), RenderPayload::Document(document)) = (anchor, &mut payload) {
        document.anchor = Some(anchor.to_string());
    }
    let tab_payload = payload.clone();
    let unreadable = match &payload {
        RenderPayload::Unreadable(error) => Some(*error),
        RenderPayload::Document(_) => None,
        // DS-027's third arm: `to_payload` never builds `Empty` from a read
        // (it is the close re-present's payload, built only by
        // [`close_document`]) — matched for exhaustiveness, not reached.
        RenderPayload::Empty => None,
    };
    present(
        app,
        |shell| {
            // The departure rule at the intake seam (DS-028 (2), restated
            // per tab by FR-045/O47): noted BEFORE the transition, because
            // the transition is what replaces `current_path`; the departure
            // is CONSUMED by the transition that reaches the incoming
            // document's tab. It runs for a FAILED open too: the error
            // replaces the displayed document, so that document was left.
            shell.note_departure(Some(path));
            match unreadable {
                None => {
                    shell.open_succeeded(path.to_path_buf(), watch);
                    // DS-031(a): record THIS tab's payload — the activation
                    // source and the strip-only re-present source.
                    shell.set_tab_payload(path, &tab_payload);
                }
                // W6(a) step 2 / DS-019: an open-path failure records WHAT a
                // reload retries — the `Open` entry — so FR-021's matrix can try
                // this exact document again and the kind never flips across
                // retries (the entry, not just the reason, is retained).
                Some(error) => {
                    shell.open_failed(error, Some(UnreadableRetry::Open(path.to_path_buf())))
                }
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
        |shell| {
            // DS-028 (2): the rejected-drop path is the departure rule's
            // SECOND caller — the error replaces whatever is displayed, so
            // the displayed document was left with nothing incoming (`None`
            // ⇒ push, unlike `run_open`'s same-path comparison).
            shell.note_departure(None);
            shell.open_failed(error, retry);
        },
        to_payload(Err(error)),
    );
}

/// O36 item 12 / DS-028 (2) — the ONE Back implementation behind both
/// triggers (File→Back and the granted `WebviewToShell::Back` arm: "one
/// implementation, two triggers"). Pop the history shell-side, then run the
/// SAME one open pipeline in [`HistoryMode::Keep`] — the read, the parse,
/// the render, the state replacement and the watch re-arm are exactly what
/// any open does (every Back step IS an FR-002 switch), while the Keep mode
/// is what makes "stepping back never grows the stack" hold. A stale entry
/// re-enters FR-006's visible error like any open ("the pipeline does not
/// know `history`"), and an EMPTY history is the inert end — logged here,
/// never an error surface (DS-028 (4)'s defensive row: the disabled menu
/// entry prevents the call; the field-less chord is the one that can reach
/// it without the menu).
pub fn open_back(app: &AppHandle) {
    let target = shell_state(app)
        .lock()
        .expect("shell state lock poisoned")
        .step_back();
    match target {
        Some(target) => {
            trace(&format!("open_back: stepping to {}", target.display()));
            run_navigate_in_tab(app, &target, None, false);
        }
        None => {
            trace("open_back: no history to step back to - inert");
            eprintln!("shell: Back requested with an empty history - inert");
        }
    }
}

/// AR-8's granted NINTH message's step (O47 / FR-045): the Forward mirror
/// of [`open_back`] - the ACTIVE tab's own forward stack pops, the current
/// document moves to its back stack, and the popped entry runs the SAME one
/// pipeline in Keep mode. Empty forward stack: the inert end (no-op, never
/// an error), which the disabled menu entry and the disabled BUTTON
/// normally prevent.
pub fn open_forward(app: &AppHandle) {
    let target = shell_state(app)
        .lock()
        .expect("shell state lock poisoned")
        .step_forward();
    match target {
        Some(target) => {
            trace(&format!("open_forward: stepping to {}", target.display()));
            run_navigate_in_tab(app, &target, None, false);
        }
        None => {
            trace("open_forward: no history to step forward to - inert");
            eprintln!("shell: Forward requested with an empty forward stack - inert");
        }
    }
}

/// O36 item 23 / DS-028 (4) + DS-027's `empty` arm, restated for tabs by
/// The shared presentation tail of EVERY close route (File->Close, Ctrl+W
/// and `tab_action`'s Close through `present` / `run_open`): a cached
/// payload presents through the one seam; an unread lazy survivor's path
/// runs through the ONE open pipeline (`run_open` dedupes onto that
/// survivor's existing tab, so the close + activation arrives in ONE
/// delivery with no intermediate `Empty` flash and no duplicate tab).
fn finish_close(app: &AppHandle, outcome: CloseOutcome) {
    match outcome {
        CloseOutcome::Present(payload) => present(app, |_shell| {}, payload),
        CloseOutcome::ReadSurvivor(path) => run_open(app, &path),
    }
}

/// O41 - the ONE close implementation behind File->Close and the granted
/// `WebviewToShell::CloseDocument` (Ctrl+W) (FR-032 as amended, sharing
/// [`ShellState::close_tab`] with AR-4's strip `×`: one close primitive).
/// Closing closes the ACTIVE TAB: with a cached sibling remaining the
/// survivor's own payload presents (the strip shrank - the tabs list must
/// follow - and the view never blanks); with an unread lazy sibling
/// remaining that sibling reads through `run_open`; with the last tab the
/// settled `{"state":"empty"}` re-present runs exactly as before. The closed
/// path's watch is RELEASED with its entry (FR-032's strongest observable,
/// per tab), no departure note and no history push onto the survivor, the
/// title and menu fall out of the seam's snapshot. No tab at all - including
/// the cold error view - keeps the inert end, logged here (DS-028 (4)).
pub fn close_document(app: &AppHandle) {
    let outcome = {
        let mut shell = shell_state(app).lock().expect("shell state lock poisoned");
        shell.close_document() // the ONE close transition (state half, FR-032)
    };
    match outcome {
        // The last tab's close presents RenderPayload::Empty through the seam
        // (DS-027's arm - staged through `present` like every payload).
        Some(CloseOutcome::Present(RenderPayload::Empty)) => {
            present(app, |_shell| {}, RenderPayload::Empty);
        }
        Some(outcome) => finish_close(app, outcome),
        None => {
            trace("close_document: no open tab to close - inert");
            eprintln!("shell: Close requested with no tab open - inert");
        }
    }
}

/// The state-transition + presentation tail every route shares: apply the
/// transition, hang DS-028's **seam side-effects on it** (item 1's window
/// title and the items 11/12/16/23 menu sync — both derived from the state
/// the transition just produced, so they cannot describe a state the seam
/// has not seen), take the pending recents write (DS-028 (3)'s
/// write-on-change), then stage the payload for the presentation gate (emit
/// now or hold until page load — design C3). One tail for every route is
/// what keeps FR-015's "one operation, one failure rule" literal: accepted
/// and refused differ only in the transition.
///
/// The title call sits INSIDE the locked transition section, before
/// `stage`, so a HELD first payload still titles the window (row 1's pin
/// (a)); it is a Rust-side `Window::set_title`, so no message and no
/// capability (FR-027 — DS-028 (1)).
fn present(app: &AppHandle, transition: impl FnOnce(&mut ShellState), payload: RenderPayload) {
    let label = payload_label(&payload);
    // The transition SECTION (the v0.4.0 freeze fix): every state-derived
    // input for this presentation is computed here, under the lock, and the
    // lock is RELEASED before any of it reaches the UI. `set_title` crosses
    // to the UI thread (WM_SETTEXT only completes once that thread pumps),
    // and the UI thread takes this very lock in
    // `flush_pending_after_page_load` - holding the lock across a wait for
    // the UI thread let a page load land inside the wait and deadlocked the
    // cold-start double-click open: the process stayed alive, and the intake
    // trace stopped at `read OK` because BOTH trace points sat behind the
    // block (observed live 2026-11-30).
    let (
        staged,
        recent_changed,
        title,
        menu_back_depth,
        menu_forward_depth,
        menu_presented,
        tabs,
        session,
    ) = {
        let mut shell = shell_state(app).lock().expect("shell state lock poisoned");
        transition(&mut shell);
        // O44 / FR-041: the asset route's resolve root follows the state the
        // transition just produced - the PARENT of the presented document
        // (current_path names the FILE; the route resolves names against its
        // directory). Close/unreadable -> None -> the route fail-closes. A
        // plain Option swap inside the section - the freeze discipline (the
        // handler reads it OFF the UI thread).
        crate::assets::set_current_document_dir(
            shell
                .current_path()
                .as_deref()
                .and_then(std::path::Path::parent),
        );
        // Item 1 - `shell.title()` -> `Window::set_title`: NAME out to the
        // title bar, derived from state (row 1). Captured BEFORE `stage`,
        // so a held first payload still titles; the write itself happens
        // below, outside the section (an `Err` is logged there and ends the
        // write - the presentation itself is untouched).
        let title = shell.title();
        // Items 11/12/16/23's menu inputs - snapshotted from the SAME state
        // the title describes (DS-028 (4): "the menu is rebuilt from the
        // state it describes"), written below outside the section.
        let menu_back_depth = shell.back_depth();
        let menu_forward_depth = shell.forward_depth();
        let menu_presented = shell.current_path().is_some();
        // DS-028 (3): the insert inside the transition may have changed the
        // recents session copy - take the flag (clearing it) so the record
        // write below happens once per real change.
        let recent_changed = shell.take_recent_change();
        // AR-4 ruling 1 (O41): the TAB LIST for this state delivery,
        // snapshotted from the same state the title describes - the page can
        // never receive a strip the shell disagrees with.
        let tabs = shell.tab_infos();
        // AR-11 / P1 item 3 (FR-048): the session snapshot (paths + active),
        // the same in-lock capture discipline - the record's session key is
        // composed from it below, outside the section.
        let session = shell.session_snapshot();
        (
            shell.stage(payload),
            recent_changed,
            title,
            menu_back_depth,
            menu_forward_depth,
            menu_presented,
            tabs,
            session,
        )
    };
    // No state lock is held from here: the cross-thread UI writes may wait
    // for the UI thread without blocking any state reader, so the page-load
    // flush can always run, pump the message that releases the wait, and
    // make progress (concurrent presents write whole snapshots - last
    // writer wins, never a torn title/menu).
    match app.get_webview_window("main") {
        Some(window) => {
            if let Err(error) = window.as_ref().window().set_title(&title) {
                eprintln!("shell: set_title({title:?}) failed: {error}");
            }
        }
        // Logged where it happens; no window - no title to set.
        None => eprintln!("shell: set_title({title:?}) skipped: no main window"),
    }
    crate::sync_file_menu(app, menu_back_depth, menu_forward_depth, menu_presented);
    // AR-11 / P1 item 3: the session copy moves first (its own compare is
    // the write-on-change gate - no flag can miss a mutator), and either
    // change composes ONE record write carrying every key.
    let session_changed = crate::settings::set_session(session.0, session.1);
    if recent_changed || session_changed {
        crate::persist_recent(app);
    }
    match staged {
        Staged::Emit(payload) => {
            trace(&format!("present: emit now ({label})"));
            emit_render(app, document_view(payload, tabs));
        }
        // The presentation gate's held arm: the payload is parked in `pending`
        // until `flush_pending_after_page_load` delivers it, and that flush's
        // trace line records the delivery.
        Staged::Held => trace(&format!("present: HELD until page load ({label})")),
    }
}

/// FR-022 as restated by O41 — IN-TAB NAVIGATION: the link route's placement
/// (FR-038(c)'s navigation class). The read/parse half is the ONE pipeline's;
/// the state half rewrites the ACTIVE tab's entry to the target (its old
/// watch released, its new one armed — DS-031(d)), noting the departure first
/// (FR-031: a link-follow pushes). A target that is ALREADY open in a tab
/// degrades to the dedupe open (FR-002's clause — activate that tab, never a
/// duplicate path in the set).
/// The in-tab link route's placement (FR-038(c)'s navigation class). The
/// read/parse half is the ONE pipeline's; the state half rewrites the ACTIVE
/// tab's entry to the target (its old watch released, its new one armed -
/// DS-031(d)), noting the departure first (FR-031: a link-follow pushes). A
/// target that is ALREADY open in a tab degrades to the dedupe open
/// (FR-002's clause - activate that tab, never a duplicate path in the set).
/// AR-7 (AC-053): the anchor-carrying form - the fragment half of a
/// `page.md#section` link rides the Document payload's optional `anchor`
/// field; the page lands on the heading after the paint.
pub fn run_navigate(app: &AppHandle, path: &Path, anchor: Option<&str>) {
    run_navigate_in_tab(app, path, anchor, true);
}

/// The history steps' route (O47 / FR-045): the SAME in-tab navigate, but
/// NEVER noting a departure (Keep mode - a step must not grow the stacks)
/// and NEVER deduping (a Back/Forward step rewrites THIS tab in place even
/// when the target is open in a sibling tab - the browser habit: stepping
/// never teleports between tabs, and never opens a new one; the owner's
/// live bug report named exactly that).
fn run_navigate_in_tab(app: &AppHandle, path: &Path, anchor: Option<&str>, note_departure: bool) {
    if note_departure {
        let known = shell_state(app)
            .lock()
            .expect("shell state lock poisoned")
            .tab_index(path)
            .is_some();
        if known {
            run_open(app, path); // dedupe: activate the existing tab
            return;
        }
    }
    trace(&format!("run_navigate: entry {}", path.display()));
    let result = open_path(path);
    match result.as_ref() {
        Ok(_) => trace("run_navigate: read OK"),
        Err(error) => trace(&format!("run_navigate: read FAILED {:?}", error.kind)),
    }
    // The target is not in the tab set, so no live handle can cover it:
    // always arm fresh (a registration failure logs and stays `None`, the
    // same C2 edge every route accepts).
    let watch = if result.is_ok() {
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
    } else {
        None
    };
    let mut payload = to_payload(result);
    if let (Some(anchor), RenderPayload::Document(document)) = (anchor, &mut payload) {
        document.anchor = Some(anchor.to_string());
    }
    let tab_payload = payload.clone();
    let unreadable = match &payload {
        RenderPayload::Unreadable(error) => Some(*error),
        RenderPayload::Document(_) => None,
        RenderPayload::Empty => None,
    };
    present(
        app,
        |shell| {
            // FR-031's push rule: a link-follow leaves a document behind -
            // noted BEFORE the transition rewrites the active entry. The
            // history STEPS (Keep mode) skip the note entirely: stepping
            // never grows the stacks.
            if note_departure {
                shell.note_departure(Some(path));
            }
            match unreadable {
                None => shell.navigate_active(path.to_path_buf(), watch, &tab_payload),
                Some(error) => {
                    shell.open_failed(error, Some(UnreadableRetry::Open(path.to_path_buf())))
                }
            }
        },
        payload,
    );
}

/// The watcher's per-TAB re-read (FR-038(a) / DS-031(d)): an event re-reads
/// ITS tab's path — the ACTIVE tab goes through the one open pipeline exactly
/// as before (same-path carry, the seam's present), while a BACKGROUND tab
/// re-reads into its cached payload WITHOUT touching the active view, the tab
/// list or history ("that tab refreshes, the active tab never changes" — the
/// fresh bytes reach the page when the tab is next presented). A raced event
/// for a path with no tab (closed in between) is logged and dropped: closed
/// stays closed, nothing resurrects (FR-032's observable).
pub fn run_watch_refresh(app: &AppHandle, path: &Path) {
    let classification = {
        let shell = shell_state(app).lock().expect("shell state lock poisoned");
        shell
            .tab_index(path)
            .map(|index| index == shell.active_index())
    };
    match classification {
        None => {
            trace(&format!(
                "watch refresh: no tab for {} - ignored",
                path.display()
            ));
            eprintln!(
                "shell: watch event for a path with no tab ({}) - ignored",
                path.display()
            );
        }
        Some(true) => run_open(app, path),
        Some(false) => {
            trace(&format!("watch refresh: background tab {}", path.display()));
            let payload = to_payload(open_path(path));
            let mut shell = shell_state(app).lock().expect("shell state lock poisoned");
            // A failed background read caches the ERROR for that tab (it
            // presents as FR-006 when the tab is activated); the active view
            // and the strip stay untouched.
            shell.set_tab_payload(path, &payload);
        }
    }
}

/// O44 / FR-042 — re-present the ACTIVE tab's cached payload (the security
/// toggle's re-render: blocked/fetched swaps land without a reload, one
/// present through the seam). No-op when nothing is presented.
pub fn represent_active(app: &AppHandle) {
    let payload = shell_state(app)
        .lock()
        .expect("shell state lock poisoned")
        .current_payload();
    if let Some(payload) = payload {
        present(app, |_shell| {}, payload);
    } else {
        eprintln!("shell: re-present skipped - no active payload");
    }
}

/// The watcher's sink: every [`watcher::WatchEvent`] re-reads through the
/// per-tab route above (W4 step 3's classification now decides WHICH tab) —
/// a `Removed` event's re-read fails straight into `RenderPayload::Unreadable`
/// (active tab: presented; background tab: cached for the tab), so the error
/// channel already exists and no new one is created. The handle is owned by
/// the state; dropping it from inside this very callback is safe by
/// construction (the watcher's drop never joins its thread).
fn watcher_sink(app: AppHandle, path: PathBuf) -> impl Fn(watcher::WatchEvent) + Send + 'static {
    move |_event| run_watch_refresh(&app, &path)
}

/// Deliver one `webview-to-shell` message (the bridge's fire-and-forget
/// signals; **eight** messages since AR-4's grant — DS-009's fourth, T-039's
/// fifth `OpenDialog`, AR-3's field-less sixth/seventh `Back` /
/// `CloseDocument` (T-079, `26bbdc2`) and AR-4's payloaded eighth
/// `TabAction` (T-095, O41) — the count AR-4's pin table flips
/// here). Matching on the borrowed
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
        // AR-3's granted SIXTH message (T-079, `26bbdc2`) — O36 rows 12/13:
        // the bridge's `Alt+←` chord and File→Back are ONE implementation,
        // two triggers. The message is field-less, so the pop happens HERE,
        // shell-side: [`open_back`] takes the history's last entry and runs
        // the one open pipeline in Keep mode (no departure note — stepping
        // back never grows the stack, row 12's depth rule). An empty
        // history is the inert end (no-op, never an error — DS-028 (4)'s
        // defensive row), which the disabled menu entry normally prevents.
        WebviewToShell::Back => open_back(app),
        // AR-8's granted NINTH message (O47 / FR-045) - the Forward mirror:
        // the `Alt+ArrowRight` chord, File→Forward and the navbar's Forward
        // button are ONE implementation, three triggers, on the ACTIVE
        // tab's own forward stack.
        WebviewToShell::Forward => open_forward(app),
        // AR-3's granted SEVENTH message (T-079) — O36 rows 21/23: the
        // bridge's `Ctrl+W` chord and File→Close route into the SAME
        // `pipeline::close_document` ("TWO routes, ONE ruling" — FR-032:
        // the DOCUMENT closes, the window stays; nothing about the window
        // crosses, so the field-less variant cannot mean quit).
        WebviewToShell::CloseDocument => close_document(app),
        // AR-4's granted EIGHTH message (T-095, O41's tab contract) - the
        // strip's ask: activate or close the NAMED tab (the payload is an
        // ordinal, never a path - C4's no-path bound as AR-4 wrote it).
        // [`tab_action`] validates against the live set, runs the SAME state
        // primitives the menu routes use, and answers through the one
        // `render` message (tab list + active flag + content in one
        // delivery - the strip's single truth).
        WebviewToShell::TabAction(action) => tab_action(app, action),
        // AR-9's granted TENTH message (P1's browser-parity keys, T-167) -
        // the browser's "reopen closed tab": the field-less `Ctrl+Shift+T`
        // chord pops the shell's CLOSED-TAB stack and runs the ONE open
        // pipeline on the result (dedupe: an already-open target activates
        // its tab). An empty stack is the inert end - logged here, no-op,
        // never an error (the `Back` arm's own defensive row).
        WebviewToShell::ReopenClosedTab => reopen_closed_tab(app),
    }
}

/// AR-9's tenth message's dispatch (P1's browser-parity keys, T-167): pop
/// the closed-tab stack and re-open through `run_open` (the same pipeline
/// every open route enters - so the dedupe rule applies unchanged). The
/// empty-stack outcome is LOGGED and inert (the repo's non-success rule);
/// the pop itself is state-only and crosses nothing (C4's no-path rule:
/// the stack is shell memory).
pub fn reopen_closed_tab(app: &AppHandle) {
    let popped = {
        let mut shell = shell_state(app).lock().expect("shell state lock poisoned");
        shell.reopen_last_closed()
    };
    match popped {
        Some(path) => {
            trace(&format!("reopen_closed_tab: re-opening {}", path.display()));
            run_open(app, &path);
        }
        None => {
            trace("reopen_closed_tab: no closed tab to reopen (inert)");
            eprintln!("shell: reopen_closed_tab with an empty closed-tab stack - ignored");
        }
    }
}

/// AR-4's eighth message's dispatch (T-095 / DS-031(c)): activate or close
/// `action.tab`. Inert outcomes - out-of-range ordinals and the
/// already-displayed active tab - are LOGGED and ignored (the repo's
/// non-success rule; never an error surface), and every live outcome rides
/// the existing presentation seam so the strip, the title and the menu all
/// follow the same state snapshot. CLOSE is never inert for an in-range
/// ordinal: an unread lazy survivor reads through `finish_close` after the
/// closed tab has already left the state.
pub fn tab_action(app: &AppHandle, action: &ipc_contract::TabAction) {
    use ipc_contract::TabActionKind;
    let index = action.tab as usize;
    match action.action {
        TabActionKind::Close => {
            let outcome = {
                let mut shell = shell_state(app).lock().expect("shell state lock poisoned");
                shell.close_tab(index)
            };
            match outcome {
                Some(outcome) => finish_close(app, outcome),
                None => {
                    trace(&format!("tab_action: Close {index} out of range (ignored)"));
                    eprintln!("shell: tab_action Close for tab {index} out of range - ignored");
                }
            }
        }
        TabActionKind::Activate => {
            let (outcome, read_target) = {
                let mut shell = shell_state(app).lock().expect("shell state lock poisoned");
                let outcome = shell.activate_tab(index);
                // AR-11 / P1 item 3 (FR-048): a lazily restored session tab
                // has no payload yet - its activation is a READ target,
                // never an inert end (the payload never left the disk).
                let read_target = if outcome.is_none() {
                    shell.tab_read_target(index)
                } else {
                    None
                };
                (outcome, read_target)
            };
            match (outcome, read_target) {
                (Some(payload), _) => present(app, |_shell| {}, payload),
                // The lazy session leg: the ONE open pipeline reads the file - the
                // dedupe fills and activates this very tab (never a duplicate).
                (None, Some(path)) => run_open(app, &path),
                (None, None) => {
                    trace(&format!("tab_action: Activate {index} inert (ignored)"));
                    eprintln!(
                        "shell: tab_action Activate for tab {index} out of range or inert - ignored"
                    );
                }
            }
        }
    }
}

/// AR-11 / P1 item 3 (FR-048): the session restore's state half - the tabs
/// land LAZY (payload-less) and the active tab's path answers to the
/// caller, which reads it through the one open pipeline (the daily-driver
/// view). The state lock lives here (the freeze discipline's module).
pub fn restore_session(
    app: &AppHandle,
    tabs: Vec<String>,
    active: usize,
) -> Option<std::path::PathBuf> {
    let mut shell = shell_state(app).lock().expect("shell state lock poisoned");
    shell.restore_session(tabs, active);
    shell.session_active_path()
}

/// The page-load hook's half of the presentation gate: hand the held first
/// payload to the webview at page load. In the measured interleaving this
/// lands BEFORE the bridge's `listen()` registration resolves (+717 ms vs
/// +718-720 ms), so the flush can emit into no listener — that loss is
/// repaired by the bridge's post-subscription startup request, answered
/// through the state-derived `Refresh` arm above (design C3's second half).
pub fn flush_pending_after_page_load(app: &AppHandle) {
    // The held payload and the tab list for it come from ONE lock
    // (AR-4 ruling 1: the strip rides the same delivery — the flush cannot
    // carry a payload with a stale list).
    let held = {
        let mut shell = shell_state(app).lock().expect("shell state lock poisoned");
        let held = shell.page_loaded();
        held.map(|payload| {
            let tabs = shell.tab_infos();
            (payload, tabs)
        })
    };
    match held {
        Some((payload, tabs)) => {
            trace(&format!(
                "page load: flushing the held payload ({})",
                payload_label(&payload)
            ));
            emit_render(app, document_view(payload, tabs));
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
        // DS-027's third arm (O36 item 23): the close-to-empty re-present.
        RenderPayload::Empty => "empty".to_string(),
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
/// applies with the swap). The one-shot fields are `None` here **by
/// construction**: `zoom` per DS-022 invariant (i) — a document render
/// replays settled state only, a stale step can never ride one — and
/// `action` / `fit_width` / `drag` per DS-027, whose three O36 fields
/// apply `zoom`'s invariants verbatim ("written only by the emission that
/// asks for it, absent from every state delivery and from every document
/// render, never replayed").
/// The `document_view` constructor: a state delivery carries the TAB LIST
/// (AR-4 ruling 1 — `tabs` rides `render`, `Some` for every present the seam
/// builds, `Some([])` when the last tab closed), while the one-shot view-only
/// emissions below pass `tabs: None` so their wire stays byte-identical.
fn document_view(payload: RenderPayload, tabs: Vec<ipc_contract::TabInfo>) -> RenderView {
    RenderView {
        payload: Some(payload),
        view: ViewSettings {
            layout: current_layout(),
            zoom: None,
            action: None,
            fit_width: None,
            drag: None,
            // O44 / FR-042: the security policy rides every state delivery
            // (the page strips remote srcs before they can load while it is
            // set - AR-6's page-side enforcement, default BLOCKED).
            block_remote_images: Some(crate::settings::remote_images_blocked()),
        },
        tabs: Some(tabs),
    }
}

/// W12 step 3b (FR-024 → DS-020): the layout menu click's shell-side motion —
/// record the choice as the shell's current layout, then emit the **view-only**
/// `Render` on the existing `shell-to-webview` channel: `payload: None` +
/// `view.layout` set. No file read, no parse, no `ViewerState` transition: the
/// bridge routes it to `present`, which flips `data-layout` with W15 step 4's
/// anchor rule and swaps nothing — and in `Empty`/`Unreadable` the flip still
/// lands, so the surface can never drift from what the menu marks. The set's
/// count stays at **eight** (still one shell→webview message — the O36 round
/// widened the `view` envelope, never the variant set), the capability floor
/// stays two, no eval. The one-shot fields are written `None` here (DS-022
/// invariant (i) + DS-027): only their own menu/drag clicks carry a value,
/// and this layout arm is not one — every other emission replays settled
/// state, byte-identical to the pre-field wire.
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
            view: ViewSettings {
                layout,
                zoom: None,
                action: None,
                fit_width: None,
                drag: None,
                block_remote_images: None,
            },
            tabs: None,
        },
    );
}

/// W12 step 3d (O25 → DS-022): the menu ZOOM click's shell-side motion — the
/// SAME view-only `Render` [`select_layout`] emits, carrying DS-022's
/// **one-shot step** beside the record's unchanged layout:
/// `RenderView { payload: None, view: { layout: <record>, zoom: In|Out|Reset } }`
/// on the existing `shell-to-webview` channel. Nothing is written — no mark
/// (the scale is never reported shell-side), no `store_view_settings` (the
/// shell owns no zoom), no `set_theme` — and the set's count stays at
/// **eight** (one field on one variant — the count AR-4 moved, T-095), the capability floor stays two, no eval.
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
                action: None,
                fit_width: None,
                drag: None,
                block_remote_images: None,
            },
            tabs: None,
        },
    );
}

/// DS-027's three one-shot `view` fields, as ONE menu/drag seam: which of
/// them this emission carries. The design routes `find`/`select-all`/`copy`
/// (items 5/22), `fit-width` (item 18) and the drag acknowledgment (item 24)
/// through the same `pipeline::menu_view_action` emit path the zoom step
/// rides — so the variant count, the capability floor and the eval ban stay
/// untouched, and each value crosses exactly once, written only by the
/// emission that asks for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewField {
    /// The Edit menu's reach (items 5/22): `open_find` / `select_all` /
    /// `copy` — wire values exactly as `frontend/contract/messages.ts`
    /// spells the `ViewAction` union.
    Action(ViewAction),
    /// View → Fit Width (item 18): explicit `on` / `off`, never a toggle.
    FitWidth(FitCommand),
    /// The drag acknowledgment (item 24, branch A): `enter` / `leave`.
    Drag(DragCommand),
}

/// W12 step 3f / items 5/18/22/24 — the ONE view-only emission for DS-027's
/// fields: `RenderView { payload: None, view: { layout: <current>, <field> } }`
/// on the existing `shell-to-webview` channel, through [`emit_render`] — the
/// same path `select_layout` and [`menu_zoom`] take. Exactly one of the three
/// one-shot fields is `Some` (here), every other field `None` on every other
/// emission (`skip_serializing_if` ⇒ byte-identical to the pre-field wire
/// whenever nothing asks for a value). Deliberately bypasses the
/// presentation gate for the same reason [`select_layout`] does: this
/// message carries no PAYLOAD, so there is nothing to hold for page load —
/// and a document render stamps the settled state afterwards regardless.
pub fn menu_view_action(app: &AppHandle, field: ViewField) {
    let (action, fit_width, drag) = match field {
        ViewField::Action(action) => (Some(action), None, None),
        ViewField::FitWidth(fit) => (None, Some(fit), None),
        ViewField::Drag(drag) => (None, None, Some(drag)),
    };
    emit_render(
        app,
        RenderView {
            payload: None,
            view: ViewSettings {
                layout: current_layout(),
                zoom: None,
                action,
                fit_width,
                drag,
                block_remote_images: None,
            },
            tabs: None,
        },
    );
}

/// Item 18's shell-side session flag (DS-027: "the shell keeps a session
/// copy — memory only — so the View entry can carry a check mark that reads
/// true"). One writer: the Fit Width menu click (single commander — no chord,
/// no page control can move it, so the mark cannot go stale), never
/// persisted (FR-035(d): a relaunch starts off on both sides), and the flip
/// hands back the EXPLICIT command the emission carries — `On` when the flag
/// just turned on, `Off` when it turned off (`on`/`off` on the wire, never a
/// toggle: an idempotent command whose value crosses exactly once).
static FIT_WIDTH: Mutex<bool> = Mutex::new(false);

/// [`FIT_WIDTH`]'s flip — the menu click's read-modify-write, returning the
/// command to emit alongside the mark it just earned.
pub fn toggle_fit_width() -> FitCommand {
    let mut flag = FIT_WIDTH.lock().expect("fit-width lock poisoned");
    *flag = !*flag;
    if *flag {
        FitCommand::On
    } else {
        FitCommand::Off
    }
}

/// O36 item 24 (branch A) — the drag acknowledgment's shell half: consult
/// [`ShellState::note_drag`] (the change guard, so repeated Enter/Leave
/// pairs emit only on a real change) and, when the event is a real change —
/// or a FORCED Drop-leave — emit the view-only `Render` carrying
/// `view.drag`. `force` is what `main.rs`'s `Drop` arm passes: "Drop always
/// emits `leave`, so 'clears … when the drag … completes' holds even where
/// no `Leave` follows" (row 24). `Over` never reaches this function — the
/// mouse-move-rate emission the design deliberately never forwards (row 24's
/// no-`Over`-emit negative).
pub fn drag_ack(app: &AppHandle, command: DragCommand, force: bool) {
    let emit = shell_state(app)
        .lock()
        .expect("shell state lock poisoned")
        .note_drag(command, force);
    if emit {
        menu_view_action(app, ViewField::Drag(command));
    } else {
        trace(&format!(
            "drag ack: no change ({command:?}), emission skipped"
        ));
    }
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
        for banned in [r#"C:\"#, "is_dir()", "coordinator", r#"Temp\"#] {
            assert!(
                !region.contains(banned),
                "trace_file must not carry `{banned}` (machine-specific preference): {region}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// T-082 (AC1) — the O36 compile-close arms, unit side. The three errors
// T-081 measured were non-exhaustive matches over DS-027's additions; these
// two units pin what the NEW arms do at the pure seams: the `Empty` payload
// reaches `payload_label`, and a document render still replays SETTLED state
// only (every one-shot field `None` — DS-022 invariant (i) with DS-027's
// three fields joining it verbatim). The history pop's depth rule and the
// empty re-present's gate behaviour are `state.rs`'s units (row 12 pin (a) /
// row 23 pin (b)); the Back/Close message arms are pinned at their dispatch
// home in `main.rs`.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod o36_payload_arms {
    use super::{document_view, payload_label};
    use ipc_contract::{DocumentPayload, ReadErrorKind, RenderPayload};

    /// `payload_label` covers all THREE payload arms — the trace line a held
    /// or emitted close re-present writes is "empty", never a panic on the
    /// new arm (the error the compile break was).
    #[test]
    fn payload_label_names_all_three_payload_arms() {
        assert_eq!(
            payload_label(&RenderPayload::Document(DocumentPayload {
                html: "<p>hi</p>\n".to_string(),
                diagnostics: Vec::new(),
                anchor: None,
            })),
            "document, 10 html bytes",
        );
        assert_eq!(
            payload_label(&RenderPayload::Unreadable(ipc_contract::ReadError {
                kind: ReadErrorKind::Missing,
            })),
            "unreadable Missing",
        );
        assert_eq!(payload_label(&RenderPayload::Empty), "empty");
    }

    /// The E0063 closures closed with the design's semantics: every
    /// `ViewSettings` built for a DOCUMENT carries the three O36 one-shot
    /// fields as `None` — a re-render or file-watch refresh can never replay
    /// an Edit action, a fit-width command or a drag acknowledgment (DS-027:
    /// "absent from every state delivery and from every document render …
    /// never replayed").
    #[test]
    fn a_document_render_carries_no_one_shot_field() {
        let tabs = vec![ipc_contract::TabInfo {
            tab: 0,
            label: "doc.md".to_string(),
            active: true,
            back: 0,
            forward: 0,
            path: Some("doc.md".to_string()),
        }];
        let view = document_view(RenderPayload::Empty, tabs.clone()).view;
        let rendered = document_view(RenderPayload::Empty, tabs.clone());
        assert_eq!(
            rendered.tabs,
            Some(tabs),
            "AR-4 ruling 1: a state delivery carries the tab list",
        );
        assert_eq!(view.zoom, None, "DS-022 invariant (i) unchanged");
        assert_eq!(
            view.action, None,
            "DS-027: the Edit action never rides a render"
        );
        assert_eq!(
            view.fit_width, None,
            "DS-027: fit width never rides a render"
        );
        assert_eq!(view.drag, None, "DS-027: the drag ack never rides a render");
    }
}
