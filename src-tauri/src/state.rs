//! `ViewerState` and the shell-internal presentation gate (design C3 /
//! DS-005; W1 step 3, W2 steps 5–6, W4, W6(a)).

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ipc_contract::{BlockError, DragCommand, ReadError, RenderPayload};
use watcher::WatchHandle;

/// The shell's state machine (design C3): it governs **side effects**, not
/// display — a watcher exists only in `Document`; the refresh answer is
/// re-derived per state (W4 step 5 / W2 step 9): `Document` re-reads,
/// `Unreadable` re-runs its recorded retry entry — `Open`/`Gated`, or the
/// stored reason re-presented when `retry: None` — and `Empty` stays silent
/// (DS-019: T-017's "no path held" premise is **retired** under FR-021, its
/// delivery guarantee kept — every branch emits whenever the state holds a
/// presentation); every successful open replaces the state wholesale, so
/// FR-002's "replace, never merge" holds at the state level as well (DS-005).
#[derive(Debug, Default)]
pub enum ViewerState {
    /// Nothing presented and nothing watched (W1's cold start).
    #[default]
    Empty,
    /// A document is presented: at most one live [`WatchHandle`] (`None`
    /// exactly when registration failed — C2's accepted edge), and the
    /// block errors recorded for *this* presentation only (in memory, never
    /// persisted — SW-007).
    Document {
        path: PathBuf,
        watch: Option<WatchHandle>,
        block_errors: Vec<BlockError>,
    },
    /// The last open failed (FR-006): nothing is presented, no watcher —
    /// recovery through File→Open **or reload** (FR-021: Ctrl+R / F5 /
    /// File→Reload re-run the recorded entry — W6(a) step 4, W4 step 5).
    /// `retry` is `Some` exactly when a single document path was named at
    /// failure, the entry kind (`Open` | `Gated`) preserved so a retry
    /// re-yields the same `ReadErrorKind`; `None` only for the multi-item
    /// drop, where there is no "that document" to try again — reload then
    /// re-presents the recorded error (DS-019's invariant). The entry never
    /// crosses (C4's no-path rule is about the payload, which is unchanged)
    /// and is never persisted (SW-007).
    Unreadable {
        error: ReadError,
        retry: Option<UnreadableRetry>,
    },
}

/// WHAT a reload retries (DS-019 — FR-021's matrix): the *entry* is
/// recorded, not just the path, because the retry must re-run the same gate
/// that produced the error to keep the visible kind stable — `Gated`
/// re-yields the deterministic `NotTextFile`, `Open` re-yields its own
/// `ReadErrorKind`, so no message ever flips kind across retries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnreadableRetry {
    /// An open-path failure → re-run the one open pipeline on this path
    /// (W4 step 5: a document that has since become readable replaces the
    /// error with content; a still-unreadable one re-presents the same
    /// visible error, never cleared silently).
    Open(PathBuf),
    /// A single-item drop-gate rejection → re-run the acceptance gate over
    /// this path (W11 step 4 — the gate, not `open_path`, so the folder /
    /// wrong-type kind stays `NotTextFile` on every platform).
    Gated(PathBuf),
}

impl ViewerState {
    /// The **presented** document's path; `None` in `Empty` and in
    /// `Unreadable` (nothing is presented there — the failed document's path
    /// lives in the [`UnreadableRetry`] entry, which is a re-read target for
    /// the refresh arm, not a presentation: W4 step 5 / DS-019).
    pub fn current_path(&self) -> Option<&Path> {
        match self {
            ViewerState::Document { path, .. } => Some(path),
            ViewerState::Empty | ViewerState::Unreadable { .. } => None,
        }
    }

    /// The recorded block errors of the current presentation (FR-007's
    /// terminal record — in memory only, SW-007); empty outside `Document`.
    pub fn block_errors_for_document(&self) -> &[BlockError] {
        match self {
            ViewerState::Document { block_errors, .. } => block_errors,
            ViewerState::Empty | ViewerState::Unreadable { .. } => &[],
        }
    }
}

/// What the presentation gate decided for one render payload (design C3:
/// Tauri events are not replayed to late listeners, so the first payload is
/// held until the page-load hook flushes it; afterwards emits go straight
/// out). The flush is the gate's **first** half — it can still land before
/// the bridge's `listen()` registration resolves (the measured case), which
/// the post-subscription startup request repairs by re-deriving from state
/// ([`ShellState::refresh_answer`], W2 step 9). Shell-internal state — no
/// crossing message is added for it.
#[derive(Debug)]
pub enum Staged {
    /// Emit on the `shell-to-webview` channel now.
    Emit(RenderPayload),
    /// Held in `pending`; flushed by [`ShellState::page_loaded`].
    Held,
}

/// The state one [`Mutex`] guards: the viewer state machine plus the
/// presentation gate. Managed as `Mutex<ShellState>` so every transition and
/// the gate move together atomically.
///
/// Since O36 (DS-028) it also carries the shell's **session memory that
/// never crosses and never persists**: [`history`](ShellState::history)
/// (Back's stack, FR-031 — full session depth, no cap, a relaunch starts
/// empty), the [`drag_over`](ShellState::drag_over) change guard (item 24's
/// emission optimisation) and the pending-recents-write flag the
/// presentation seam consumes. None of it ever reaches a payload (C4's
/// no-path rule: no history field in any message, by construction — the
/// stack lives here, behind a `Mutex`).
#[derive(Debug, Default)]
pub struct ShellState {
    viewer: ViewerState,
    page_loaded: bool,
    pending: Option<RenderPayload>,
    /// O36 item 12 / DS-028 (2) — Back's stack: the document being LEFT is
    /// pushed by [`ShellState::note_departure`] at the intake seam, popped
    /// by [`ShellState::pop_history`] for a Back step. Session only, never
    /// persisted, never capped (FR-031's depth rule is the bound).
    history: Vec<PathBuf>,
    /// O36 item 24 / DS-027 `drag` — `true` while the shell has announced
    /// `enter` and not yet `leave`: the change guard so repeated
    /// Enter/Leave pairs emit only on a real change (`Drop` forces the
    /// `leave`, row 24).
    drag_over: bool,
    /// Set by [`ShellState::open_succeeded`] when the recents session copy
    /// actually changed (DS-028 (3)'s write-on-change); taken — and thereby
    /// cleared — by the presentation seam (`pipeline::present`) so the
    /// record is written once per real change, never per re-read.
    recent_change: bool,
}

/// What a `Refresh` re-derives from the stored state alone — the state-
/// derived answer of design C3's presentation gate (W4 step 5 / W2 step 9):
/// one enum, four arms, computed by [`ShellState::refresh_answer`]. **ONE
/// rule serves every trigger** — startup replay, F5/Ctrl+R, File→Reload —
/// because no field distinguishes them, deliberately: `Refresh` carries none
/// (DS-019 decided against distinguishable intent; a payload extension was
/// the same count problem FR-022 mechanism (c) rejected). Every arm except
/// `NoOp` answers with an emission: a state that holds a presentation
/// (`Document`, or `Unreadable` with or without a retry entry) always
/// delivers one — the delivery guarantee T-017's first-render fix bought,
/// preserved untouched under FR-021.
#[derive(Debug, PartialEq, Eq)]
pub enum RefreshAnswer {
    /// Re-run the one open pipeline on the presented path (`Document`).
    Reread(PathBuf),
    /// Re-run the recorded retry entry (`Unreadable`, `retry: Some`):
    /// `Open(path)` re-runs the open path, `Gated(path)` re-runs the gate —
    /// the entry kind is recorded precisely so re-running the SAME gate
    /// keeps the visible kind stable across retries (FR-021's matrix,
    /// "reload tries that document again").
    Retry(UnreadableRetry),
    /// Re-present the stored `ReadError` as the same payload (`Unreadable`
    /// with `retry: None` — the multi-item drop, where no single document
    /// was ever named). The variant deliberately carries a payload and
    /// **no path**: for this cell the refresh arm cannot re-read or touch
    /// the fs, only re-deliver it (T-021's structural-no-fs line — DS-019's
    /// retry narrows it from the whole state to exactly this cell).
    RePresent(RenderPayload),
    /// Nothing is held: silent no-op (`Empty`).
    NoOp,
}

impl ShellState {
    /// A successful open replaces the state **wholesale** (design C3): the
    /// old `Document` node — path, `block_errors`, and *its* watcher — is
    /// discarded, so FR-002's "replace, never merge" holds at the state
    /// level. The one case where the watcher itself is carried forward is
    /// the **same-path re-read** (W4's watcher-triggered refresh): the live
    /// handle still covers exactly the presented path, keeping it means
    /// consecutive saves never see a re-registration gap, and the invariants
    /// hold either way — at most one live handle, held only in `Document`,
    /// disarmed on every *exit* from `Document` (a carry never leaves it).
    /// `fresh_watch` is ignored when a live same-path handle is carried (and
    /// dropped, so exactly one handle survives a racy double-open).
    pub fn open_succeeded(&mut self, path: PathBuf, fresh_watch: Option<WatchHandle>) {
        let carried = match std::mem::replace(&mut self.viewer, ViewerState::Empty) {
            ViewerState::Document {
                path: old_path,
                watch,
                block_errors: _,
            } if old_path == path => watch,
            // Any other previous state is discarded here — its watcher (if
            // any) disarms with the drop.
            _discarded => None,
        };
        self.viewer = ViewerState::Document {
            path: path.clone(),
            watch: carried.or(fresh_watch),
            block_errors: Vec::new(),
        };
        // O36 item 11 / DS-028 (3) — the recents INSERT seam (row 11's
        // seam list names this function): every successful open records the
        // presented path in the settings module's session copy
        // (retain → insert(0) → truncate), most-recent first. The flag is
        // what the presentation seam keys its write-on-change off — the
        // record write itself needs an `AppHandle` and happens there.
        if crate::settings::note_recent(&path) {
            self.recent_change = true;
        }
    }

    /// O36 item 12 / DS-028 (2) — the ONE departure rule, at the intake
    /// seam: push the document being LEFT when one is presented and the
    /// incoming path is NOT that same document. `incoming: Some(path)` is
    /// `run_open`'s call (every route: dialog, argv, drop, link, recents,
    /// refresh, watcher — a same-path re-read therefore pushes **nothing**,
    /// which is exactly the rule); `incoming: None` is the rejected-drop
    /// path's call, where no document is incoming but the displayed one is
    /// still being replaced by the error. Back (Keep mode) and
    /// `close_document` never call this — "stepping back never grows the
    /// stack" and "closing … the history survives" (FR-032).
    pub fn note_departure(&mut self, incoming: Option<&Path>) {
        let Some(current) = self.viewer.current_path() else {
            return; // nothing displayed ⇒ nothing to leave behind
        };
        if incoming != Some(current) {
            self.history.push(current.to_path_buf());
        }
    }

    /// How many steps Back can take — the enable flag DS-028 (4) computes
    /// for the menu entry ("Back with an empty history" ⇒ disabled).
    pub fn history_depth(&self) -> usize {
        self.history.len()
    }

    /// O36 item 12's pop: the most recently left document — LIFO, so a Back
    /// step walks the session chain backwards (FR-031: one step per
    /// choose, full session depth). Popping records nothing itself (the
    /// Keep mode inside `pipeline::open_back` runs the open with no
    /// departure note, so stepping back never grows the stack); an empty
    /// history hands back `None`, which the callers treat as inert.
    pub fn pop_history(&mut self) -> Option<PathBuf> {
        self.history.pop()
    }

    /// O36 item 23 / DS-028 (4) — the close transition: the state moves to
    /// `Empty`, which drops the `WatchHandle` with it (the closed file's
    /// watch is RELEASED — FR-032's strongest observable: a disk edit to it
    /// cannot resurrect the view) and takes the block-error record with it
    /// (a presentation's record). **No departure note and no pop** — closing
    /// is display state, "the history survives" (FR-032), so Back from the
    /// empty view re-opens the last entry. Nothing else moves: `recent`
    /// stays as it is and no store key is written (no `closed` flag exists).
    pub fn close_document(&mut self) {
        self.viewer = ViewerState::Empty;
    }

    /// O36 item 1 / DS-028 (1) — the window title, derived from state at the
    /// presentation seam: `Document { path }` ⇒ `"{file_name} - APP_TITLE"`
    /// (the file **name** only — never the full path: NAME out to the title
    /// bar, never the path into the webview), `Empty` **and** `Unreadable` ⇒
    /// `APP_TITLE` alone (FR-027: no document is displayed in either, and a
    /// failed open must not title a document that never appeared).
    pub fn title(&self) -> String {
        match &self.viewer {
            ViewerState::Document { path, .. } => match path.file_name() {
                Some(name) => format!("{} - {}", name.to_string_lossy(), crate::APP_TITLE),
                // A path with no final component (a root) has no NAME to
                // show — fall back to the application title rather than
                // title the window with a fabrication.
                None => crate::APP_TITLE.to_string(),
            },
            ViewerState::Empty | ViewerState::Unreadable { .. } => crate::APP_TITLE.to_string(),
        }
    }

    /// O36 item 24 (branch A) / DS-027 — the drag-over change guard: returns
    /// whether this event must EMIT its `view.drag` value. `Enter`/`Leave`
    /// emit only on a real change (repeated pairs ⇒ one emission), `Drop`
    /// runs the `Leave` arm with `force` so the acknowledgment clears even
    /// where the platform delivers no `Leave` ("clears … when the drag …
    /// completes", row 24). The guard is an emission optimisation only —
    /// the page applies either value idempotently, so a skipped no-op
    /// cannot hide state.
    pub fn note_drag(&mut self, command: DragCommand, force: bool) -> bool {
        match command {
            DragCommand::Enter => {
                let changed = !self.drag_over;
                self.drag_over = true;
                changed
            }
            DragCommand::Leave => {
                let changed = self.drag_over;
                self.drag_over = false;
                changed || force
            }
        }
    }

    /// Take (and clear) the pending recents write — the presentation seam's
    /// write-on-change trigger (DS-028 (3): "writes the record through the
    /// existing `store_view_settings` motion", never a quit hook).
    pub fn take_recent_change(&mut self) -> bool {
        std::mem::take(&mut self.recent_change)
    }

    /// Whether a fresh [`watcher::watch`] registration is needed for opening
    /// `path`: a different document, a recovery, or a previous registration
    /// failure all need one; the same-path re-read of a live watch does not
    /// (W4 — see [`Self::open_succeeded`]).
    pub fn needs_fresh_watch(&self, path: &Path) -> bool {
        match &self.viewer {
            ViewerState::Document {
                path: current,
                watch,
                ..
            } => current != path || watch.is_none(),
            ViewerState::Empty | ViewerState::Unreadable { .. } => true,
        }
    }

    /// A failed open moves to `Unreadable`, dropping any live watcher
    /// (W6(a) step 2: nothing is presented, so nothing is watched) and
    /// recording WHAT a reload retries (DS-019 / W6(a) step 2): `Some(Open)`
    /// for an open-path failure, `Some(Gated)` for a single-item drop-gate
    /// rejection, `None` only where no single document was ever named
    /// (multi-item drop — W11 step 4). The entry is the refresh arm's
    /// state-derived answer below ([`Self::refresh_answer`]); it never
    /// crosses (C4's no-path rule covers the payload) and never persists
    /// (SW-007).
    pub fn open_failed(&mut self, error: ReadError, retry: Option<UnreadableRetry>) {
        self.viewer = ViewerState::Unreadable { error, retry };
    }

    /// The presented document's path (W13's source-directory resolution —
    /// links resolve against the document on screen); `None` in `Empty` and
    /// `Unreadable`, where nothing is presented.
    pub fn current_path(&self) -> Option<PathBuf> {
        self.viewer.current_path().map(Path::to_path_buf)
    }

    /// What a `Refresh` (F5 **or** Ctrl+R **or** the bridge's
    /// post-subscription startup request **or** File→Reload — design C3's
    /// presentation gate and DS-019's no-distinguishable-intent rule: one
    /// message, one state-derived arm, W4 step 5 / W2 step 9) asks the
    /// shell to do, re-derived from the stored state alone:
    /// `Document` ⇒ re-run the one open pipeline on the presented path;
    /// `Unreadable` ⇒ re-run the recorded retry entry — `Open(path)`
    /// re-runs the open path, `Gated(path)` re-runs the gate (FR-021's
    /// matrix: a healed document replaces the error, a still-broken one
    /// re-presents the same visible error) — or, for `retry: None`
    /// (multi-item drop, no document ever named), re-present the stored
    /// `ReadError` as the same payload (T-021's structural-no-fs line:
    /// that cell carries no path, so no re-read is even possible);
    /// `Empty` ⇒ a silent no-op (nothing was ever held). No watcher is
    /// re-armed here — the `Document` leg reuses the live same-path handle
    /// inside [`crate::pipeline::run_open`] (`needs_fresh_watch`).
    pub fn refresh_answer(&self) -> RefreshAnswer {
        match &self.viewer {
            ViewerState::Document { path, .. } => RefreshAnswer::Reread(path.clone()),
            ViewerState::Unreadable { error, retry } => match retry {
                Some(entry) => RefreshAnswer::Retry(entry.clone()),
                None => RefreshAnswer::RePresent(RenderPayload::Unreadable(*error)),
            },
            ViewerState::Empty => RefreshAnswer::NoOp,
        }
    }

    /// Record FR-007's runtime block error — only for the document that is
    /// presented right now; a signal that arrives after a replacement is
    /// stale and refused (`false`), keeping the invariant "block_errors
    /// accumulates only for the currently presented document". The record is
    /// the signal's terminal home (W6b step 4, in memory only — SW-007) and
    /// is logged where it happens.
    pub fn record_block_error(&mut self, error: BlockError) -> bool {
        let recorded = match &mut self.viewer {
            ViewerState::Document { block_errors, .. } => {
                block_errors.push(error);
                true
            }
            ViewerState::Empty | ViewerState::Unreadable { .. } => false,
        };
        if recorded {
            let errors = self.block_errors();
            let last = errors.last().expect("just recorded");
            eprintln!(
                "shell: block error recorded ({:?} at block {}), {} for this presentation",
                last.kind,
                last.position,
                errors.len(),
            );
        }
        recorded
    }

    /// The block errors of the current presentation (FR-007's headless seam
    /// — the test seam reads the record; production reads it at the log
    /// above).
    pub fn block_errors(&self) -> &[BlockError] {
        self.viewer.block_errors_for_document()
    }

    /// Stage a render payload: before the webview has subscribed it is held
    /// as `pending` (one slot — a newer payload supersedes the held one);
    /// after page load it is returned for immediate emission.
    pub fn stage(&mut self, payload: RenderPayload) -> Staged {
        if self.page_loaded {
            Staged::Emit(payload)
        } else {
            self.pending = Some(payload);
            Staged::Held
        }
    }

    /// The page-load hook: mark the webview subscribed and take the held
    /// payload, if any (design's presentation-gate flush — its **first**
    /// half: a flush that still lands before the bridge's `listen()`
    /// registration resolves is repaired by the startup request answered
    /// through [`Self::refresh_answer`], so the first render is never lost).
    pub fn page_loaded(&mut self) -> Option<RenderPayload> {
        self.page_loaded = true;
        self.pending.take()
    }
}

/// One managed shell state — the type `tauri::State<Mutex<ShellState>>`
/// resolves to everywhere in the shell.
pub type SharedShellState = Mutex<ShellState>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant};

    fn document_payload() -> RenderPayload {
        RenderPayload::Document(ipc_contract::DocumentPayload {
            html: "<p>hi</p>\n".to_string(),
            diagnostics: Vec::new(),
        })
    }

    fn unreadable_payload() -> RenderPayload {
        RenderPayload::Unreadable(ReadError {
            kind: ipc_contract::ReadErrorKind::Missing,
        })
    }

    fn temp_doc(tag: &str) -> (PathBuf, PathBuf) {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "mv-state-{tag}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir_all(&dir).expect("temp test dir");
        let file = dir.join("doc.md");
        std::fs::write(&file, "# x\n").expect("temp test file");
        (dir, file)
    }

    /// An armed watch really delivers; after the handle leaves the state it
    /// must not (design split table: "watcher armed only in `Document`;
    /// disarm on every exit from `Document`").
    #[test]
    fn watcher_is_armed_only_in_a_document_and_disarms_on_exit() {
        let (dir, file) = temp_doc("arm");
        let events = Arc::new(AtomicUsize::new(0));
        let sink_events = Arc::clone(&events);
        let armed = watcher::watch(&file, move |_| {
            sink_events.fetch_add(1, Ordering::SeqCst);
        })
        .expect("register watch");

        let mut state = ShellState::default();
        assert!(
            state.current_path().is_none(),
            "Empty holds no path (type level: no watch field either)",
        );

        // Document: armed.
        state.open_succeeded(file.clone(), Some(armed));
        assert_eq!(state.current_path().as_deref(), Some(file.as_path()));
        thread::sleep(Duration::from_millis(200));
        std::fs::write(&file, "# changed\n").expect("write");
        wait_until(|| events.load(Ordering::SeqCst) > 0, Duration::from_secs(3))
            .expect("an armed watcher delivers events while Document");

        // Exit via Unreadable: the handle is dropped with the old state —
        // the failure names the document that went missing (W6(a): `open_path`
        // failed ⇒ the `Open` entry, DS-019).
        state.open_failed(
            ReadError {
                kind: ipc_contract::ReadErrorKind::Missing,
            },
            Some(UnreadableRetry::Open(file.clone())),
        );
        assert!(
            state.current_path().is_none(),
            "Unreadable presents no path — the retry entry is not a presentation (DS-019)",
        );
        let seen_at_exit = events.load(Ordering::SeqCst);
        thread::sleep(Duration::from_millis(250)); // let the dropped watch wind down
        std::fs::write(&file, "# changed again\n").expect("write");
        thread::sleep(Duration::from_millis(700));
        assert_eq!(
            events.load(Ordering::SeqCst),
            seen_at_exit,
            "no events after the handle left the state",
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Design's split table, `ViewerState` row: "disarm on **every** exit
    /// from `Document`" — the second exit. The test above leaves `Document`
    /// through `open_failed`; this one leaves through the wholesale switch to
    /// a *different* path (W3 step 4 / W11 step 5: the old `WatchHandle` drops
    /// with the replaced node, the previous document's watch released), and
    /// asserts the OLD path delivers nothing more, ever.
    #[test]
    fn switching_to_a_different_document_disarms_the_previous_watch() {
        let (dir, first) = temp_doc("switch");
        let second = dir.join("second.md");
        std::fs::write(&second, "# second\n").expect("second temp file");

        let events = Arc::new(AtomicUsize::new(0));
        let sink_events = Arc::clone(&events);
        let armed = watcher::watch(&first, move |_| {
            sink_events.fetch_add(1, Ordering::SeqCst);
        })
        .expect("register watch");

        let mut state = ShellState::default();
        state.open_succeeded(first.clone(), Some(armed));
        thread::sleep(Duration::from_millis(200)); // let registration settle
        std::fs::write(&first, "# changed\n").expect("write");
        wait_until(|| events.load(Ordering::SeqCst) > 0, Duration::from_secs(3))
            .expect("the presented document's watcher delivers");

        // The exit under test: a successful open of a DIFFERENT path replaces
        // the state wholesale — the old handle is dropped with the old node
        // (the same-path carry rule never applies across paths).
        state.open_succeeded(second.clone(), None);
        assert_eq!(state.current_path().as_deref(), Some(second.as_path()));
        // Settle the emission stream, then let the dropped watch wind down.
        thread::sleep(Duration::from_millis(300));
        let seen_at_switch = events.load(Ordering::SeqCst);
        std::fs::write(&first, "# the old path changed again\n").expect("write");
        thread::sleep(Duration::from_millis(700));
        assert_eq!(
            events.load(Ordering::SeqCst),
            seen_at_switch,
            "switching documents must disarm the replaced document's watch",
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn block_errors_reset_on_every_presentation() {
        let (dir, file) = temp_doc("errors");
        let mut state = ShellState::default();

        state.open_succeeded(file.clone(), None);
        assert!(state.record_block_error(ipc_contract::BlockError {
            kind: ipc_contract::BlockKind::Mermaid,
            position: 0,
        }));
        assert!(state.record_block_error(ipc_contract::BlockError {
            kind: ipc_contract::BlockKind::MathInline,
            position: 1,
        }));
        assert_eq!(state.block_errors().len(), 2);

        // Re-presentation (a re-read or a new open) discards them — one
        // fresh Vec per presentation, nothing accumulated across documents.
        state.open_succeeded(file, None);
        assert!(state.block_errors().is_empty());

        // A failed open leaves no record target either (a multi-item drop —
        // no single document named — `retry: None`, W11 step 4).
        state.open_failed(
            ReadError {
                kind: ipc_contract::ReadErrorKind::Io,
            },
            None,
        );
        assert!(
            !state.record_block_error(ipc_contract::BlockError {
                kind: ipc_contract::BlockKind::Mermaid,
                position: 3,
            }),
            "signals for a document that is not presented are refused",
        );
        assert!(state.block_errors().is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// REWRITTEN per T-025's hand-off (was `refresh_has_no_path_until_a_
    /// document_is_open`, which pinned T-017's retired premise — "Unreadable
    /// ⇒ no path to re-run"; under FR-021/DS-019 a failed open DOES record
    /// the document a reload re-runs). What this still pins: only `Document`
    /// exposes a presented path (the retry entry is a re-read target, not a
    /// presentation), the failure keeps its reason AND its path on the
    /// state, and a successful open replaces the failure wholesale — entry
    /// and all.
    #[test]
    fn a_failed_open_records_its_retry_entry_and_only_a_document_exposes_a_path() {
        let mut state = ShellState::default();
        assert!(state.current_path().is_none()); // Empty ⇒ refresh no-op
        assert_eq!(state.refresh_answer(), RefreshAnswer::NoOp);

        let (_dir, file) = temp_doc("refresh");
        state.open_failed(
            ReadError {
                kind: ipc_contract::ReadErrorKind::Missing,
            },
            Some(UnreadableRetry::Open(file.clone())),
        );
        // Unreadable ⇒ no presented path (no watcher, no source dir for
        // links), yet the state now holds what FR-021's matrix reload tries
        // again: the recorded entry (W4 step 5 — "reload tries that document
        // again", never flipping the visible kind).
        assert!(state.current_path().is_none());
        assert_eq!(
            state.refresh_answer(),
            RefreshAnswer::Retry(UnreadableRetry::Open(file.clone())),
            "the failure reason is kept and the path to retry is on the state",
        );

        state.open_succeeded(file.clone(), None);
        assert_eq!(state.current_path().as_deref(), Some(file.as_path()));
        assert_eq!(
            state.refresh_answer(),
            RefreshAnswer::Reread(file),
            "a presented document carries no failure left to retry",
        );
    }

    // ------------------------------------------------------------------
    // The state-derived Refresh answer (C3's presentation-gate fix:
    // W4 step 5 / W2 step 9, FR-021's retry rule since DS-019) — one arm
    // per ViewerState, headless; the trigger never matters (startup replay,
    // F5/Ctrl+R, File→Reload all answer from this same enum).
    // ------------------------------------------------------------------

    /// REWRITTEN per T-025's hand-off (was `refresh_re_presents_the_
    /// recorded_error_without_a_path`, whose closing assertion — "Unreadable
    /// holds no path the arm could open" — pinned the retired premise:
    /// Unreadable may now hold a path in its retry entry). The line that
    /// survives does so NARROWED to exactly the cell where it is still true:
    /// a multi-item drop names no single document (`retry: None`), so the
    /// answer carries a payload and no path — for THIS cell the arm still
    /// cannot re-read or touch the fs, only re-deliver (T-021's
    /// structural-no-fs line; W4 step 5's `retry: None` re-presents).
    #[test]
    fn refresh_re_presents_the_recorded_error_when_no_document_was_ever_named() {
        let mut state = ShellState::default();
        // W11 step 4: a multi-item drop is refused by the count check before
        // any read, so it names no document — `retry: None`, one honest
        // `NotTextFile` for the visible error (DS-019).
        state.open_failed(
            ReadError {
                kind: ipc_contract::ReadErrorKind::NotTextFile,
            },
            None,
        );

        assert_eq!(
            state.refresh_answer(),
            RefreshAnswer::RePresent(RenderPayload::Unreadable(ReadError {
                kind: ipc_contract::ReadErrorKind::NotTextFile,
            })),
            "the stored reason is rebuilt as the identical payload — no path, no re-read",
        );
        assert!(
            state.current_path().is_none(),
            "nothing is presented, so there is no presentation path for the arm",
        );
    }

    /// AC2's empty arm: `Empty` holds nothing, so refresh stays a silent
    /// no-op — no payload, no pipeline run (W1 step 4's startup request on
    /// a cold empty window lands exactly here).
    #[test]
    fn refresh_with_nothing_held_is_a_silent_no_op() {
        let state = ShellState::default();
        assert_eq!(state.refresh_answer(), RefreshAnswer::NoOp);
    }

    /// AC2's document arm: a presented document answers refresh by re-running
    /// the one open pipeline on ITS path (the startup replay, F5/Ctrl+R and
    /// File→Reload all route here; the same-path watch carry inside
    /// `run_open` is pinned by
    /// `a_same_path_reread_keeps_the_live_watch_and_needs_no_fresh_one`).
    #[test]
    fn refresh_with_a_presented_document_re_runs_the_open_path() {
        let (dir, file) = temp_doc("rerun");
        let mut state = ShellState::default();

        state.open_succeeded(file.clone(), None);
        assert_eq!(
            state.refresh_answer(),
            RefreshAnswer::Reread(file.clone()),
            "Document ⇒ re-run the open pipeline on the presented path",
        );

        // The state decides, not the trigger: a failed open supersedes the
        // document, so the same refresh switches to the retry arm —
        // re-running the recorded entry, not a stale presented path.
        state.open_failed(
            ReadError {
                kind: ipc_contract::ReadErrorKind::Missing,
            },
            Some(UnreadableRetry::Open(file.clone())),
        );
        assert!(
            matches!(
                state.refresh_answer(),
                RefreshAnswer::Retry(UnreadableRetry::Open(_))
            ),
            "after a failed open the answer re-runs the recorded entry instead",
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// AC-026's first retry cell (headless half): an error displayed for a
    /// NAMED document answers reload by re-running THE SAME entry —
    /// `Open(path)` ⇒ the open path on that exact document, asked twice =
    /// answered twice (the answer is derived, never consumed). A healed file
    /// replaces the error through that re-read; a still-broken one re-enters
    /// `open_failed` with the SAME entry, which is DS-019's whole reason for
    /// recording the entry kind rather than just the reason — the visible
    /// kind can never flip across retries.
    #[test]
    fn an_open_entry_makes_refresh_re_run_that_exact_document_every_time() {
        let (_dir, file) = temp_doc("retry-open");
        let mut state = ShellState::default();
        state.open_failed(
            ReadError {
                kind: ipc_contract::ReadErrorKind::Missing,
            },
            Some(UnreadableRetry::Open(file.clone())),
        );

        let expected = RefreshAnswer::Retry(UnreadableRetry::Open(file.clone()));
        assert_eq!(
            state.refresh_answer(),
            expected,
            "Open(path) ⇒ re-run the open path on that exact document",
        );
        assert_eq!(
            state.refresh_answer(),
            expected,
            "asking again never drifts — the entry is state, not a consumed token",
        );
    }

    /// AC-026's second retry cell (headless half): a single-item drop-gate
    /// rejection recorded its path, so reload re-runs THE GATE over it —
    /// the same gate that refused it — which is what keeps the visible kind
    /// deterministic (`Gated` re-yields `NotTextFile` on every platform)
    /// instead of letting `open_path` map a folder read to a
    /// platform-dependent kind (W11 steps 3–4; DS-019's entry-recording
    /// rationale).
    #[test]
    fn a_gated_entry_makes_refresh_re_run_the_gate_that_refused_it() {
        let (dir, _file) = temp_doc("retry-gated");
        // The AC-020 wrong-type shape: a dropped `.png`, refused before any
        // read. The state only carries the entry — re-running the gate over
        // it is the arm's job (pipeline.rs), decided by this answer.
        let refused = dir.join("dropped.png");
        let mut state = ShellState::default();
        state.open_failed(
            ReadError {
                kind: ipc_contract::ReadErrorKind::NotTextFile,
            },
            Some(UnreadableRetry::Gated(refused.clone())),
        );

        assert_eq!(
            state.refresh_answer(),
            RefreshAnswer::Retry(UnreadableRetry::Gated(refused)),
            "Gated(path) ⇒ re-run the gate over the recorded path (kind stays stable)",
        );
    }

    /// DS-019's preserved delivery guarantee (T-017 bought it, FR-021 keeps
    /// it — "every branch still emits whenever state holds a presentation"):
    /// every presentation-holding state answers with an emitting arm, and
    /// only `Empty`, which holds nothing, is the silent no-op. The dispatch
    /// of each non-`NoOp` arm into an actual emission is the thin
    /// presentation glue in `pipeline.rs` (QA-003: framework-bound, like
    /// T-021's Reread glue — the live proof is the startup-ordering run);
    /// what is pinned here is the state half the glue derives from.
    #[test]
    fn every_state_holding_a_presentation_answers_with_an_emission() {
        let (_dir, file) = temp_doc("guarantee");
        let refused = file.with_file_name("dropped.png");
        let error = ReadError {
            kind: ipc_contract::ReadErrorKind::NotTextFile,
        };

        let mut state = ShellState::default();
        assert_eq!(
            state.refresh_answer(),
            RefreshAnswer::NoOp,
            "Empty holds nothing: the one legitimate silence",
        );

        for entry in [
            Some(UnreadableRetry::Open(file.clone())),
            Some(UnreadableRetry::Gated(refused)),
            None,
        ] {
            state.open_failed(error, entry.clone());
            assert_ne!(
                state.refresh_answer(),
                RefreshAnswer::NoOp,
                "Unreadable({entry:?}) holds a presentation: it must always be re-delivered",
            );
        }

        state.open_succeeded(file, None);
        assert_ne!(
            state.refresh_answer(),
            RefreshAnswer::NoOp,
            "a presented document always answers with the re-read",
        );
    }

    /// W4's same-path rule: a re-read of the presented path reuses the live
    /// handle (no re-registration gap between consecutive saves), while a
    /// different path or a failed registration always arms fresh — and the
    /// carried handle keeps delivering after the state swap.
    #[test]
    fn a_same_path_reread_keeps_the_live_watch_and_needs_no_fresh_one() {
        let (dir, file) = temp_doc("carry");
        let events = Arc::new(AtomicUsize::new(0));
        let sink_events = Arc::clone(&events);
        let armed = watcher::watch(&file, move |_| {
            sink_events.fetch_add(1, Ordering::SeqCst);
        })
        .expect("register watch");

        let mut state = ShellState::default();
        assert!(
            state.needs_fresh_watch(&file),
            "Empty always needs a fresh registration",
        );

        state.open_succeeded(file.clone(), Some(armed));
        assert!(
            !state.needs_fresh_watch(&file),
            "an armed same-path document re-reads without re-registering",
        );
        assert!(
            state.needs_fresh_watch(&dir.join("other.md")),
            "a different path always re-arms",
        );

        // The same-path open passes NO fresh handle: the live one must be
        // carried and keep delivering (this is the read side of the rule —
        // without the carry the counter below would never move).
        state.open_succeeded(file.clone(), None);
        assert!(!state.needs_fresh_watch(&file));
        thread::sleep(Duration::from_millis(200));
        std::fs::write(&file, "# after carry\n").expect("write");
        wait_until(|| events.load(Ordering::SeqCst) > 0, Duration::from_secs(3))
            .expect("the carried watch keeps delivering");

        // A presented document whose registration failed (watch: None)
        // retries on the next open instead of carrying nothing.
        let other = dir.join("retry.md");
        std::fs::write(&other, "# retry\n").expect("sibling file");
        state.open_succeeded(other.clone(), None);
        assert!(
            state.needs_fresh_watch(&other),
            "watch: None while presented ⇒ registration is retried",
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    // ------------------------------------------------------------------
    // The presentation gate (design C3).
    // ------------------------------------------------------------------

    #[test]
    fn the_first_payload_is_held_until_page_load_then_flushed_once() {
        let mut state = ShellState::default();
        let payload = document_payload();

        assert!(matches!(state.stage(payload.clone()), Staged::Held));
        // Flush at page load: the held payload comes out, exactly once.
        let flushed = state.page_loaded().expect("held payload must flush");
        assert_eq!(flushed, payload);
        assert!(state.page_loaded().is_none(), "the flush happens once");
    }

    #[test]
    fn a_newer_payload_supersedes_the_held_one() {
        let mut state = ShellState::default();
        let first = document_payload();
        let second = unreadable_payload();
        assert!(matches!(state.stage(first), Staged::Held));
        assert!(matches!(state.stage(second.clone()), Staged::Held));
        // One slot, latest wins — the gate never queues a stale presentation.
        assert_eq!(state.page_loaded(), Some(second));
    }

    #[test]
    fn after_page_load_payloads_go_straight_out() {
        let mut state = ShellState::default();
        assert!(state.page_loaded().is_none(), "nothing held at load time");
        let payload = document_payload();
        match state.stage(payload.clone()) {
            Staged::Emit(emitted) => assert_eq!(emitted, payload),
            Staged::Held => panic!("after page load the gate must not hold"),
        }
        assert!(state.page_loaded().is_none(), "nothing to flush afterwards");
    }

    // ------------------------------------------------------------------
    // O36's shell-side additions (DS-028 / row 23's state pins): the Back
    // history with FR-031's depth rule, the close transition and its
    // empty re-present through the SAME gate, the title's name-only rule
    // (item 1) and item 24's drag change guard.
    // ------------------------------------------------------------------

    /// Row 12 pin (a) — the departure rule and the pop, walked as the design
    /// names it (A → B → Back → Back): the push happens ONLY when a
    /// document is being left for a DIFFERENT path (a same-path re-read —
    /// the watcher's refresh — pushes nothing), `pop_history` hands back the
    /// last left document LIFO and returns `None` at the end of the session
    /// chain (the inert Back), and `close_document` runs NO note — FR-032:
    /// "the history survives". The Keep-mode half (a Back step itself never
    /// pushes) is what this walk proves: after the two Back steps the depth
    /// is 0, not 1.
    #[test]
    fn history_pushes_only_on_a_changed_path_and_back_walks_it_backwards() {
        let (_dir_a, file_a) = temp_doc("history-a");
        let (_dir_b, file_b) = temp_doc("history-b");
        let mut state = ShellState::default();

        // Open A: nothing was displayed, so the intake note pushes nothing.
        state.note_departure(Some(file_a.as_path()));
        state.open_succeeded(file_a.clone(), None);
        assert_eq!(state.history_depth(), 0, "the first open leaves no history");

        // Open B: A is being left ⇒ A is pushed (FR-031: every document
        // open pushes the document being left).
        state.note_departure(Some(file_b.as_path()));
        state.open_succeeded(file_b.clone(), None);
        assert_eq!(state.history_depth(), 1, "leaving A for B pushes A");

        // The watcher's same-path re-read (Back's pin companion): the SAME
        // path arriving again pushes nothing — this is why `note_departure`
        // compares instead of pushing unconditionally.
        state.note_departure(Some(file_b.as_path()));
        assert_eq!(
            state.history_depth(),
            1,
            "a same-path refresh pushes nothing (the rule, not a special case)",
        );

        // Back #1: pop A, reopen A in Keep mode (no note) ⇒ depth 0.
        let target = state.pop_history().expect("one step to take");
        assert_eq!(target, file_a, "Back pops the most recently left document");
        state.open_succeeded(file_a.clone(), None);
        assert_eq!(
            state.history_depth(),
            0,
            "a Back step never grows the stack (Keep mode: no departure note)",
        );

        // Back #2: nothing left ⇒ the inert end (FR-031: "no error, no
        // blank view, nothing moves" — the callers no-op on `None`).
        assert_eq!(
            state.pop_history(),
            None,
            "the walked-out history is inert, never a wrong document",
        );

        // A rejected drop notes with NO incoming path: the displayed
        // document is replaced by the error, so it is a departure too.
        state.open_succeeded(file_b.clone(), None);
        state.note_departure(None);
        assert_eq!(
            state.history_depth(),
            1,
            "the rejected-drop path records the document the error replaced",
        );

        // FR-032's aftermath: closing keeps the history — no note, no pop.
        state.close_document();
        assert_eq!(
            state.history_depth(),
            1,
            "close runs no departure note: the history survives (FR-032)",
        );
        assert_eq!(
            state.pop_history().as_deref(),
            Some(file_b.as_path()),
            "…so Back from the empty view re-opens the last entry",
        );

        let _ = std::fs::remove_dir_all(_dir_a);
        let _ = std::fs::remove_dir_all(_dir_b);
    }

    /// Row 23 pin (b) — the close arm's state half, each observable mapped:
    /// the watch is DROPPED (a disk edit after the close reaches no
    /// listener — FR-032's strongest observable), the state is `Empty`
    /// (refresh goes silent again, nothing is presented), the block-error
    /// record went with the replaced presentation, the history and the
    /// recents list are untouched — and the `Empty` payload routes through
    /// the SAME presentation gate as every other payload: held first when
    /// the page has not loaded (superseding the held document — the
    /// held-first-payload case), emitted after.
    #[test]
    fn close_document_drops_the_watch_keeps_history_and_stages_the_empty_re_present() {
        let (dir, file) = temp_doc("close");
        let other = dir.join("other.md");
        std::fs::write(&other, "# other\n").expect("sibling file");

        let events = Arc::new(AtomicUsize::new(0));
        let sink_events = Arc::clone(&events);
        let armed = watcher::watch(&file, move |_| {
            sink_events.fetch_add(1, Ordering::SeqCst);
        })
        .expect("register watch");

        let mut state = ShellState::default();
        // First document, no watch: it becomes the history entry when the
        // watched one replaces it (so both halves below are live at close).
        state.open_succeeded(other.clone(), None);
        state.note_departure(Some(file.as_path()));
        state.open_succeeded(file.clone(), Some(armed)); // watch armed HERE
        state.record_block_error(ipc_contract::BlockError {
            kind: ipc_contract::BlockKind::Mermaid,
            position: 0,
        });
        assert_eq!(state.history_depth(), 1);
        assert!(!state.block_errors().is_empty());

        // The gate's held-first-payload case: a document payload is staged
        // before the page loads, then the close supersedes it with Empty.
        assert!(
            matches!(state.stage(document_payload()), Staged::Held),
            "the document parks in the held slot first",
        );
        state.close_document();
        assert!(
            matches!(state.stage(RenderPayload::Empty), Staged::Held),
            "the empty re-present stages through the SAME gate",
        );
        assert_eq!(
            state.page_loaded(),
            Some(RenderPayload::Empty),
            "the held slot holds exactly the empty payload at flush",
        );

        // State observables: Empty, no path, silent refresh, block-error
        // record gone with the presentation, history intact.
        assert!(state.current_path().is_none(), "state is Empty");
        assert_eq!(state.refresh_answer(), RefreshAnswer::NoOp);
        assert!(state.block_errors().is_empty());
        assert_eq!(state.history_depth(), 1, "history survives the close");

        // The watch really released: after the handle left the state, a disk
        // edit delivers nothing (FR-032: "a change to the closed file must
        // NOT resurrect it into the view").
        thread::sleep(Duration::from_millis(300)); // let the dropped watch wind down
        let seen_at_close = events.load(Ordering::SeqCst);
        std::fs::write(&file, "# closed file changed\n").expect("write");
        thread::sleep(Duration::from_millis(700));
        assert_eq!(
            events.load(Ordering::SeqCst),
            seen_at_close,
            "the closed document's watch was released with the state",
        );

        // After page load the same payload goes straight out (the gate's
        // second half — the close after a loaded page).
        state.close_document();
        match state.stage(RenderPayload::Empty) {
            Staged::Emit(payload) => assert_eq!(payload, RenderPayload::Empty),
            Staged::Held => panic!("after page load the empty re-present must not hold"),
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Item 1 / row 1's state half (the seam carries the `set_title` call):
    /// `title()` derives from state — `"{file_name} - APP_TITLE"` for a
    /// document, `APP_TITLE` alone for `Empty` **and** `Unreadable` — and
    /// the NAME rule is pinned by what the title can never contain: a path
    /// separator (NAME out to the title bar, never the path).
    #[test]
    fn the_window_title_names_only_the_file_name_and_falls_back_to_the_app_name() {
        let (_dir, file) = temp_doc("title");
        let mut state = ShellState::default();
        assert_eq!(
            state.title(),
            crate::APP_TITLE,
            "Empty titles with the application name (FR-027)",
        );

        state.open_succeeded(file.clone(), None);
        let titled = state.title();
        assert_eq!(
            titled,
            format!("doc.md - {}", crate::APP_TITLE),
            "a document titles with its FILE NAME and the application name",
        );
        assert!(
            !titled.contains('/') && !titled.contains('\\'),
            "never the full path (the name-only pin; got: {titled})",
        );

        state.open_failed(
            ReadError {
                kind: ipc_contract::ReadErrorKind::Missing,
            },
            Some(UnreadableRetry::Open(file)),
        );
        assert_eq!(
            state.title(),
            crate::APP_TITLE,
            "a failed open must not title a document that never appeared",
        );

        let _ = std::fs::remove_dir_all(_dir);
    }

    /// Item 24's guard (row 24 / DS-027): `Enter` announces once, a
    /// repeated `Enter` is a no-op emission, `Leave` clears once, and
    /// `Drop`-flavoured `Leave` is FORCED — it always reports `leave` even
    /// when the platform delivered no `Leave` first, which is what makes
    /// "clears … when the drag … completes" hold.
    #[test]
    fn the_drag_guard_emits_only_on_a_real_change_and_drop_forces_the_leave() {
        let mut state = ShellState::default();
        assert!(
            state.note_drag(DragCommand::Enter, false),
            "the first Enter is a real change",
        );
        assert!(
            !state.note_drag(DragCommand::Enter, false),
            "a repeated Enter emits nothing (the optimisation)",
        );
        assert!(
            state.note_drag(DragCommand::Leave, false),
            "the first Leave is a real change",
        );
        assert!(
            !state.note_drag(DragCommand::Leave, false),
            "a repeated Leave emits nothing",
        );
        assert!(
            !state.note_drag(DragCommand::Leave, false),
            "with no drag announced, an unforced Leave stays a no-op",
        );
        assert!(
            state.note_drag(DragCommand::Enter, false),
            "a new gesture re-announces",
        );
        assert!(
            state.note_drag(DragCommand::Leave, true),
            "the gesture's Drop clears the acknowledgment",
        );
        assert!(
            state.note_drag(DragCommand::Leave, true),
            "the forced leave reports unconditionally — row 24: `Drop` always \
             emits `leave`, whether or not a `Leave` arrived first",
        );
    }

    fn wait_until<F: Fn() -> bool>(condition: F, within: Duration) -> Option<()> {
        let deadline = Instant::now() + within;
        loop {
            if condition() {
                return Some(());
            }
            if Instant::now() >= deadline {
                return None;
            }
            thread::sleep(Duration::from_millis(25));
        }
    }
}

// ---------------------------------------------------------------------------
// AC-025's headless source pin (design's split-table row "source pins: markup
// + menu + print stylesheet", gate command 4 — the config-pin pattern; the
// markup and menu halves live in main.rs's pins beside their subject, this is
// the print half, kept in this crate's other file-reading test home because
// main.rs is the menu lane). It inspects `frontend/index.html`'s `@media
// print` block: every element of FR-020's enumeration appears in a
// print-hidden rule, `#mv-document` stays shown, the light surface is forced
// in sync with the bright palette, and pagination stays the browser's own.
// The Ctrl/Cmd+P chord itself has no JS unit home — lint (gate 5) plus the
// owner-run step (design's honest-limit row; W16's traces), never executed
// here.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod print_stylesheet_pin {
    /// FR-020's enumeration, verbatim — the elements that must print hidden
    /// (the find bar's Previous/Next/Close buttons have no selector of their
    /// own and hide under `#mv-chrome`, design W16 step 3's containment).
    const HIDDEN_ON_PRINT: [&str; 8] = [
        "#mv-chrome",
        "#mv-find",
        "#mv-find-query",
        "#mv-find-count",
        "#mv-skins",
        "#mv-find-overlay",
        ".mv-copy-corner",
        ".mv-copy-chip",
    ];

    pub(super) fn read_repo_file(relative: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
        std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
    }

    /// The index.html `<style>` content — one sheet, the whole document.
    pub(super) fn stylesheet() -> String {
        let html = read_repo_file("../frontend/index.html");
        let open = html
            .find("<style>")
            .unwrap_or_else(|| panic!("index.html carries its own <style> sheet"))
            + "<style>".len();
        let close = html[open..]
            .find("</style>")
            .unwrap_or_else(|| panic!("the <style> sheet is closed"));
        html[open..open + close].to_string()
    }

    /// `/* … */` removed before any check — a selector must be a real
    /// declaration, never prose in a comment (the comments around the print
    /// rules deliberately NAME the elements, so an unstripped containment
    /// check would happily satisfy itself on commentary).
    pub(super) fn strip_comments(css: &str) -> String {
        let mut out = String::with_capacity(css.len());
        let mut rest = css;
        while let Some(start) = rest.find("/*") {
            out.push_str(&rest[..start]);
            let after = &rest[start + 2..];
            let end = after
                .find("*/")
                .unwrap_or_else(|| panic!("CSS comment must be closed"));
            rest = &after[end + 2..];
        }
        out.push_str(rest);
        out
    }

    /// One brace-balanced at-rule body: the text after the `{` that follows
    /// `at` up to its matching `}`.
    fn at_rule_body(css: &str, at: &str) -> String {
        let start = css
            .find(at)
            .unwrap_or_else(|| panic!("index.html must carry `{at}` (W16 step 3)"));
        let open = css[start..]
            .find('{')
            .unwrap_or_else(|| panic!("`{at}` is braced"))
            + start;
        let mut depth = 0usize;
        for (offset, character) in css[open..].char_indices() {
            match character {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return css[open + 1..open + offset].to_string();
                    }
                }
                _ => {}
            }
        }
        panic!("`{at}` must be closed");
    }

    /// The `@media print` body from the COMMENT-STRIPPED sheet (the prose
    /// above the rule deliberately names it, so the raw search would land
    /// inside commentary) — the pin's own view of the print declarations.
    /// `pub(super)` since T-054: the re-derived pagination pins read the
    /// same region (one parser, one truth for every rule-level pin).
    pub(super) fn print_rules() -> Vec<(String, String)> {
        rules_of(&at_rule_body(
            &strip_comments(&stylesheet()),
            "@media print",
        ))
    }

    /// The stylesheet with its `@media print` at-rule removed — the screen
    /// region the print rules must leave untouched (comments stripped first,
    /// for the same reason as above: the cut must fall on declarations).
    /// `pub(super)` since T-054 (the re-derived A4 pin parses the screen
    /// region with this parser, like the print pin beside it).
    pub(super) fn screen_rules() -> Vec<(String, String)> {
        let sheet = strip_comments(&stylesheet());
        let start = sheet
            .find("@media print")
            .unwrap_or_else(|| panic!("index.html must carry an @media print block"));
        let open = sheet[start..].find('{').expect("at-rule braced") + start;
        let mut depth = 0usize;
        let mut end = None;
        for (offset, character) in sheet[open..].char_indices() {
            match character {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(open + offset + 1);
                        break;
                    }
                }
                _ => {}
            }
        }
        let end = end.expect("closed at-rule");
        let mut screen = sheet[..start].to_string();
        screen.push_str(&sheet[end..]);
        rules_of(&screen)
    }

    /// Flat `selector { body }` pairs — every region this pin parses is a
    /// plain rule list (one nested at-rule, extracted above), so first-brace
    /// / first-close suffices and no CSS parser is invented (Q-006).
    fn rules_of(css: &str) -> Vec<(String, String)> {
        let mut rules = Vec::new();
        let mut rest = css.trim();
        while let Some(open) = rest.find('{') {
            let selector = rest[..open].trim().to_string();
            let close = rest[open..]
                .find('}')
                .unwrap_or_else(|| panic!("every rule is closed"))
                + open;
            rules.push((selector, rest[open + 1..close].trim().to_string()));
            rest = rest[close + 1..].trim();
        }
        rules
    }

    /// The `--mv-*: value` declarations of one rule body (comments stripped).
    fn variables(body: &str) -> std::collections::BTreeMap<String, String> {
        body.split(';')
            .filter_map(|declaration| {
                let declaration = declaration.trim();
                let (name, value) = declaration.split_once(':')?;
                let name = name.trim();
                (name.starts_with("--")).then(|| (name.to_string(), value.trim().to_string()))
            })
            .collect()
    }

    pub(super) fn body_with_selector<'a>(
        rules: &'a [(String, String)],
        needle: &str,
    ) -> Vec<&'a str> {
        rules
            .iter()
            .filter(|(selector, _)| selector.contains(needle))
            .map(|(_, body)| body.as_str())
            .collect()
    }

    /// The first rule body whose selector carries `needle`, with the
    /// "must exist" expectation built in.
    pub(super) fn first_body(rules: &[(String, String)], needle: &str, must: &str) -> String {
        body_with_selector(rules, needle)
            .first()
            .unwrap_or_else(|| panic!("{must}"))
            .to_string()
    }

    /// AC-025's quoted check, hide-list half: every element of FR-020's
    /// enumeration appears in a print-hidden rule (`display: none`), and
    /// `#mv-document` stays shown — positively declared, never hidden.
    #[test]
    fn the_print_rules_hide_every_enumerated_chrome_element_and_keep_the_document_shown() {
        let rules = print_rules();
        let hidden_selectors: String = rules
            .iter()
            .filter(|(_, body)| body.contains("display: none"))
            .map(|(selector, _)| format!("{selector} "))
            .collect();
        for element in HIDDEN_ON_PRINT {
            assert!(
                hidden_selectors.contains(element),
                "FR-020/W16: `{element}` must appear in a print-hidden rule of the \
                 @media print block (found hidden selectors: {hidden_selectors})",
            );
        }

        let document_bodies = body_with_selector(&rules, "#mv-document");
        assert!(
            !document_bodies.is_empty(),
            "W16 step 3: a print rule addresses #mv-document itself",
        );
        assert!(
            document_bodies
                .iter()
                .any(|body| body.contains("display: block")),
            "FR-020/AC-025: #mv-document stays shown for printing — positively declared",
        );
        assert!(
            document_bodies
                .iter()
                .all(|body| !body.contains("display: none")),
            "FR-020/AC-025: no print rule may hide #mv-document",
        );
    }

    /// W16 step 4's color rule: print forces the BRIGHT surface whatever
    /// `data-skin` the screen shows — the print `[data-skin="dark"]`
    /// override covers every variable the screen dark rule overrides, each
    /// carrying the bright (`:root`) value, and the explicit-backgrounds
    /// property is set. The value-equality half is the anti-drift pin: the
    /// palette is duplicated into the print block by necessity (a custom
    /// property cannot revert to an earlier author rule), so a future palette
    /// edit that skips the print copy fails here instead of printing one
    /// skin's output stale.
    #[test]
    fn the_print_rules_force_the_light_surface_on_every_skin() {
        let screen = screen_rules();
        let bright = variables(&first_body(
            &screen,
            ":root",
            "the bright palette lives in :root",
        ));
        let screen_dark = first_body(
            &screen,
            "[data-skin=\"dark\"]",
            "the screen sheet overrides the dark skin",
        );
        let print = print_rules();
        let print_dark = first_body(
            &print,
            "[data-skin=\"dark\"]",
            "print re-declares the dark skin with bright values (W16 step 4)",
        );

        let forced = variables(&print_dark);
        assert!(
            !forced.is_empty(),
            "the print override must carry the palette, not a stub",
        );
        for key in variables(&screen_dark).keys() {
            let value = forced.get(key).unwrap_or_else(|| {
                panic!(
                    "W16 step 4: print must re-force `{key}` — the screen dark rule \
                     overrides it, so it would otherwise paint dark on paper"
                )
            });
            assert_eq!(
                value,
                bright.get(key).unwrap_or_else(|| {
                    panic!(
                        "`{key}` is overridden by the dark rule but has no bright value in :root"
                    )
                }),
                "W16 step 4: print forces `{key}` to the bright surface's value — \
                 identical output on every skin",
            );
        }
        assert!(
            print_dark.contains("color-scheme: light"),
            "W16 step 4: the print surface is a light medium — color-scheme forced",
        );

        let print_text = format!("{print:?}");
        assert!(
            print_text.contains("-webkit-print-color-adjust: exact"),
            "FR-020: the WebKit spelling is set (WebKitGTK prints fills too)",
        );
        assert!(
            print_text.matches("print-color-adjust: exact").count() >= 2,
            "FR-020: BOTH spellings are set — print backgrounds are explicit, \
             never left to the browser's background-printing option",
        );
    }

    /// W16 step 5's pagination half — RE-DERIVED IN PLACE by T-054 on
    /// FR-020's print-match clause (DS-025's transcription, quoted old →
    /// new). OLD (the assertions this test carried): the band-era NATURAL
    /// fragmentation — "`[data-layout]` carries `background-image: none` and
    /// `width: auto`" (the A4 bands neutralized on paper; print chained its
    /// OWN breaks while the screen showed bands). NEW: in an A4 mode the
    /// screen's page boxes ARE the printed pages — the A4 arm addresses
    /// `.mv-page` with `break-after: page` (`:last-of-type` ⇒ `auto`) and
    /// zeroes the inter-sheet gap, and NO `width: auto` /
    /// `background-image: none` flatten remains there (the sheet width
    /// stands — the box IS the sheet; neither declaration has a referent
    /// once the boxes exist). The kept half stands EXACTLY as written:
    /// `zoom: 1` (the screen scale never leaks into pagination — and because
    /// the split is measured under the uniform zoom, the zoom:1 sheet
    /// carries the same block set as the screen sheet), `max-width: none`
    /// (container flattening), print serializes every block
    /// (`content-visibility: visible`), and no fragmentation is invented (no
    /// `break-inside`, no fixed print heights — Q-006: a break-after
    /// between whole boxes invents none).
    #[test]
    fn the_print_arm_reconciles_with_pagination_and_screen_scale_never_leaks_in() {
        let rules = print_rules();
        let document = body_with_selector(&rules, "#mv-document")
            .first()
            .expect("#mv-document carries the print column re-derivation")
            .to_string();
        assert!(
            document.contains("zoom: 1"),
            "W16 step 5: zoom pinned to 1 — the screen scale never leaks into \
             pagination (beats W14's inline style)",
        );
        assert!(
            document.contains("max-width: none"),
            "W16 step 5: the column is re-derived at page width (kept — DS-025)",
        );

        // DS-025 / FR-020's reconciliation of the band-era flattening: the
        // A4 arm is addressed in print (both orientation values through the
        // shared selectors), and what it carries is the break-after arm —
        // never the old `width: auto` / `background-image: none` flatten.
        let sheets = body_with_selector(&rules, "[data-layout]");
        assert!(
            !sheets.is_empty(),
            "DS-025: the A4 arm is addressed in print (the .mv-page break-after rules)",
        );
        for body in &sheets {
            assert!(
                !body.contains("width: auto") && !body.contains("background-image"),
                "FR-020/DS-025: the band-era flattening is reconciled on the A4 arm — \
                 the sheet width stands on paper and no band is left to neutralize \
                 (got body: {body})",
            );
        }
        let page = first_body(
            &rules,
            "#mv-document[data-layout] .mv-page",
            "DS-025: each .mv-page box prints as one sheet (break-after: page, gap zeroed)",
        );
        assert!(
            page.contains("break-after: page") && page.contains("margin: 0"),
            "DS-025/W16 step 5: the screen's page boxes ARE the printed pages — \
             break-after: page, and the screen's inter-sheet gap is zeroed on paper \
             (got body: {page})",
        );
        let last = first_body(
            &rules,
            ".mv-page:last-of-type",
            "DS-025: the last box must not force an empty sheet after it",
        );
        assert!(
            last.contains("break-after: auto"),
            "DS-025: the last .mv-page carries break-after: auto — no blank trailing \
             sheet (got body: {last})",
        );

        let print_text = format!("{rules:?}");
        assert!(
            print_text.contains("content-visibility: visible"),
            "FR-020: print serializes every block — the screen's off-screen \
             culling (NFR-MEM-001) is screen-scoped and may never drop content \
             at a page break (kept verbatim — DS-025)",
        );
        assert!(
            !print_text.contains("break-inside") && !print_text.contains("height:"),
            "W16 step 5 / Q-006: no fragmentation invention and no fixed print \
             heights — a break-after between whole boxes invents nothing",
        );
    }
}

// ---------------------------------------------------------------------------
// AC-024's headless source pin, the WINDOW-WIDTH half (design's source-pins
// row, gate command 4 — the command-4 NO-CAP pin DS-023 (b) specifies, in
// the same file-reading family as the print pin above and sharing its rule
// "a selector must be a real declaration, never prose in a comment").
// FR-019's owner rule: the DEFAULT mode's base `#mv-document` rule follows
// the window — no cap, no fixed width — and O26's two orientation values
// both hang off the one attribute (DS-023 (a)). This pin is the IN-GATE piece
// of AC-024's static leg; the shipped default itself is anchored by the
// test-stage baseline capture (`tools/capture-baseline.mjs`), which is
// deliberately NOT a gate command (system.md's six-command gate stays six).
// ---------------------------------------------------------------------------
#[cfg(test)]
mod window_width_base_pin {
    use super::print_stylesheet_pin::{strip_comments, stylesheet};

    /// The comment-stripped screen sheet: the `<style>` content with the
    /// `@media print` region cut off at its at-rule — the print block carries
    /// its own `max-width: none` on purpose (W16 re-derives the column at
    /// page width), so it is deliberately not the region this pin reads.
    /// `pub(super)` since T-049: the page-edge pin reads the same region
    /// (same family, same reason for the cut).
    pub(super) fn screen_sheet() -> String {
        let sheet = strip_comments(&stylesheet());
        let print_at = sheet
            .find("@media print")
            .unwrap_or_else(|| panic!("index.html must carry an @media print block"));
        sheet[..print_at].to_string()
    }

    /// The base `#mv-document { … }` rule's body — the ONE plain
    /// `#mv-document {` rule of the screen sheet (the A4 values hang off
    /// `[data-layout=…]` selectors, the empty state off `.mv-empty`, and the
    /// print copy sits in the region cut above), so first-brace/first-close
    /// suffices — Q-006: no CSS parser is invented.
    fn base_rule_body() -> String {
        let sheet = screen_sheet();
        let start = sheet.find("#mv-document {").unwrap_or_else(|| {
            panic!("index.html carries the base #mv-document rule (W15 step 2)")
        });
        let open = start + "#mv-document {".len() - 1; // the `{`
        let close = sheet[open..]
            .find('}')
            .unwrap_or_else(|| panic!("the base #mv-document rule is closed"))
            + open;
        sheet[open + 1..close].trim().to_string()
    }

    /// DS-023 (b)'s command-4 pin, both cells: the base rule FOLLOWS THE
    /// WINDOW (FR-019: no `max-width` cap and no fixed `width` — O26's
    /// "infinite uses the size of the window"; `margin`/`padding` are the
    /// rule's own business and stay), and BOTH orientation value selectors
    /// exist beside the one shared rule that consumes their figures. The cap
    /// left this rule on purpose, so this is the pin that fails if it ever
    /// returns (negative control: re-add `max-width: 60rem;` to the base rule
    /// ⇒ this test fails ⇒ remove it again ⇒ green).
    #[test]
    fn the_default_rule_follows_the_window_and_both_orientation_selectors_exist() {
        let body = base_rule_body();
        assert!(
            !body.contains("max-width"),
            "FR-019/DS-023 (b): the base #mv-document rule may carry no `max-width` — \
             the default column follows the window (got body: {body})",
        );
        // No `max-width` above ⇒ any `width:` left in this body would be a
        // FIXED width — forbidden in the default view by the same owner rule.
        assert!(
            !body.contains("width:"),
            "FR-019/DS-023 (b): the base #mv-document rule may carry no fixed `width` — \
             no column of its own, no sheet wrapper (got body: {body})",
        );

        let sheet = strip_comments(&stylesheet());
        for value in ["a4_portrait", "a4_landscape"] {
            let selector = format!("#mv-document[data-layout=\"{value}\"]");
            assert!(
                sheet.contains(&selector),
                "DS-023 (a): both orientation value selectors must exist — `{selector}` is missing",
            );
        }
        assert!(
            sheet.contains("#mv-document[data-layout]"),
            "DS-023 (a): the ONE shared [data-layout] rule both orientation values feed must exist",
        );
    }
}

// ---------------------------------------------------------------------------
// T-049's headless source pin — RE-DERIVED IN PLACE by T-054. FR-019's
// instruction, quoted: the band-era source pins "must be **re-derived to the
// new truth in the same motion**, never left behind asserting a mechanism
// this requirement no longer describes" — and DS-025 cites them "in full so
// the re-derivation is a transcription, not a judgment". The module keeps
// its name (`a4_page_edge_pin`); the assertions below are the transcription.
//
// OLD ASSERTIONS (band-era, quoted): the shared `[data-layout]` body
// contains `background-image: repeating-linear-gradient(`, `var(--mv-muted)`,
// `var(--mv-border)`, `background-size:` coupled to the base rule's side
// padding (`padding: 2rem {strip} 4rem;`), `background-repeat: repeat-y`
// with `background-position: left top`; NO BOX PROPERTY
// (`box-shadow`/`border:`/`border-`/`outline` FORBIDDEN); one `<main>` and
// no sheet wrapper in the markup (`id="mv-sheet"`, `class="mv-sheet"`,
// `class="sheet"` absent); `content-visibility: auto` present.
//
// NEW ASSERTIONS (the pagination truth — every one is an assertion in the
// test below):
//   1. the band declarations are ABSENT from `[data-layout]` — a
//      `repeating-linear-gradient` there now FAILS the pin, so the negative
//      controls' direction flips (re-introducing the band is the
//      regression) — while `--mv-sheet-width` + `--mv-sheet-height` carry
//      the figures in BOTH value selectors (210 × 297 mm / 297 × 210 mm)
//      and the `.mv-page` sheet rule exists (fixed height = the sheet, the
//      content inset the boxes now carry themselves, the sheet surface, and
//      the inter-sheet GAP as the ≥ 3:1 separation — T-049's bar carried
//      over with its method and its ink: `--mv-muted` gap against `--mv-bg`
//      sheet is the pair T-049 measured at 6.11:1 bright / 6.15:1 dark);
//   2. the print arm carries `break-after: page` for `.mv-page` with
//      `break-after: auto` on the last and carries NO `width: auto` /
//      `background-image: none` flatten for `[data-layout]` (FR-020's
//      reconciliation), plus the mode-scoped `@page { size: A4 …; margin: 0 }`
//      present in the shipped source (the injection is runtime, mode-scoped,
//      print-scoped — so the pin reads the paginator's source for it);
//   3. `content-visibility: auto` still present (reaching the page
//      containers through `#mv-document > *`); still ONE `<main>` and still
//      no STATIC sheet wrapper in the markup — the containers are runtime,
//      AC-024's leg unchanged (`class="mv-page"` may never appear in
//      index.html);
//   4. PLUS the new move-only pin: `cloneNode` absent from
//      `frontend/render-surface/paginator.ts`, with `appendChild` present
//      (the move verb) — FR-019's one-DOM-copy invariant made checkable;
//   5. THE FORKED ASSERTION (T-052's review follow-up (a)) — DECIDED HERE,
//      stated, never silent: the old "no box property (`box-shadow`/
//      `border:`/`border-`/`outline` forbidden)" is **RE-PINNED, not
//      retired** — the check keeps its old home (the `[data-layout]` body)
//      AND takes the new sheet box (`.mv-page`) under it. WHY: FR-019
//      released exactly TWO constraints for the A4 modes — "no wrapper
//      elements" and "no DOM mutation" — the no-box assertion was not among
//      them, so "retired with the wrapper release" would be a release
//      requirements never made; its duty transfers to the box that now
//      structures the content: a drawn edge on the sheet breaks the
//      exact-fit chain either way (inside border-box it shrinks the content
//      box ⇒ content crosses the page end; outside it, it grows the outer
//      box ⇒ a 297 mm sheet pushed onto a second sheet = double
//      pagination — exactly what AC-034's preview oracle must never see),
//      and DS-025's separation is the GAP between boxes — background ink,
//      never a drawn edge.
//      T-063'S AMENDMENT TO (5) — the owner's word, old → new, on FR-024's
//      recorded precedent (the same pattern W15's override ran):
//      OLD — the forbidden set `["box-shadow", "border:", "border-",
//      "outline"]` applied to BOTH bodies, and the header justified it partly
//      by "the reference's own `.page { box-shadow: none }`" (that quote is
//      the reference's PRINT rule, leistungsnachweis1_uebung1.html:657–697 —
//      their SCREEN `.page` carries `box-shadow: 0 3px 14px rgb(0 0 0 / 45%)`
//      over the desk `html, body { background: #6d7278 }`).
//      NEW — `box-shadow` is **RELEASED ON THE SHEET ALONE** (`.mv-page`
//      carries the reference's screen value, pinned present below) for the
//      owner's steer (T-063, verbatim): "check our rendering against the one
//      from leistungsnachweis. in leistungsnachweis, a clean dina4 page is
//      visible." — while `border:`/`border-`/`outline` stay forbidden on
//      BOTH bodies (they ARE layout — the exact-fit reason above stands
//      unchanged) and `box-shadow` stays forbidden on the stack container
//      (its old home; nothing in the shipped design needs it there, and a
//      container shadow would draw exactly the frame line T-063 exists to
//      eliminate). Why the release cannot hurt the chain: the shadow is
//      decoration-only BY SPEC (css-backgrounds-3 §6.1.3: "Shadows do not
//      influence layout … Shadows do not trigger scrolling or increase the
//      size of the scrollable overflow area"), so the border-box height
//      still IS the sheet. The same motion adds the A4 DESK
//      (`body[data-mv-a4] { background: var(--mv-muted) }`, mirrored from
//      `data-layout` by render-surface's applyLayout — same flip, no new
//      message) and NEUTRALIZES both on paper (`box-shadow: none` on the
//      sheet's print rule; the desk returns to `var(--mv-bg)`); all four
//      are assertions in block (7) below.
//   6. T-063's presentation assertions — the desk rule (screen) painting
//      `var(--mv-muted)` — the gap's tone, so sheet-versus-desk IS
//      T-049's measured 6.11:1 / 6.15:1 pair; the sheet's reference
//      shadow present, both print neutralizations present, and the body
//      mirror present at its source (render-surface).
//
// The census delta (this pin re-derived in place + the new splitter units
// beside it) is recorded on the ticket — updated in place vs. added units,
// never a silent swap.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod a4_page_edge_pin {
    use super::print_stylesheet_pin::{
        body_with_selector, first_body, print_rules, read_repo_file, screen_rules, strip_comments,
        stylesheet,
    };
    use super::window_width_base_pin::screen_sheet;

    /// The shared `#mv-document[data-layout]` rule's body - the ONE rule both
    /// orientation values feed (DS-023 (a)); first-brace/first-close like the
    /// no-cap pin above (Q-006: no CSS parser is invented).
    fn shared_layout_rule_body() -> String {
        let sheet = screen_sheet();
        let selector = "#mv-document[data-layout] {";
        let start = sheet.find(selector).unwrap_or_else(|| {
            panic!("index.html carries the shared [data-layout] rule (DS-023 (a))")
        });
        let open = start + selector.len() - 1; // the `{`
        let close = sheet[open..]
            .find('}')
            .unwrap_or_else(|| panic!("the shared [data-layout] rule is closed"))
            + open;
        sheet[open + 1..close].trim().to_string()
    }

    #[test]
    fn the_a4_sheet_stack_is_real_page_boxes_not_a_band_or_a_drawn_edge() {
        let screen = screen_rules();
        let shared = shared_layout_rule_body();

        // (1a) THE BAND IS GONE — the negative controls flipped direction
        // with the supersession: re-introducing ANY band declaration in the
        // shared rule is now the regression.
        for band in [
            "repeating-linear-gradient",
            "--mv-band-pitch",
            "background-size:",
            "background-repeat:",
            "background-position:",
        ] {
            assert!(
                !shared.contains(band),
                "DS-025/FR-019: the band declarations left [data-layout] — a `{band}` \
                 there is the superseded mechanism back (got body: {shared})",
            );
        }

        // (1b) The band-pitch numbers returned as the SHEET's own geometry —
        // both value selectors, both figures (FR-019: "real DIN A4 sheets
        // (210 × 297 mm)" in the orientation each mode names).
        for (value, width, height) in [
            ("a4_portrait", "210mm", "297mm"),
            ("a4_landscape", "297mm", "210mm"),
        ] {
            let selector = format!("#mv-document[data-layout=\"{value}\"]");
            let bodies = body_with_selector(&screen, &selector);
            let body = bodies.first().unwrap_or_else(|| {
                panic!("DS-023 (a): the `{selector}` value selector must exist")
            });
            assert!(
                body.contains(&format!("--mv-sheet-width: {width}"))
                    && body.contains(&format!("--mv-sheet-height: {height}")),
                "DS-025: `{value}` declares the sheet's geometry — {width} × {height}, the \
                 band pitch re-spelled as the sheet's second dimension (got body: {body})",
            );
        }

        // (2a) THE `.mv-page` SHEET RULE (screen): the fixed box geometry,
        // the content inset the boxes carry themselves (T-050's tile/padding
        // coupling left with the bands), the sheet surface the gap contrasts
        // against.
        let page = first_body(
            &screen,
            "#mv-document[data-layout] .mv-page",
            "DS-025: the runtime .mv-page sheet rule exists on screen",
        );
        assert!(
            page.contains("height: var(--mv-sheet-height)") && page.contains("width: 100%"),
            "DS-025: a sheet box IS the sheet's fixed geometry (height = the sheet, \
             width = the stack) (got body: {page})",
        );
        assert!(
            page.contains("padding: 2rem 1.5rem 4rem") && page.contains("background: var(--mv-bg)"),
            "DS-025: the boxes carry the content inset themselves and paint the SHEET \
             surface (`--mv-bg`) the gap contrasts against (got body: {page})",
        );
        assert!(
            shared.contains("padding: 0"),
            "T-050's tile/padding coupling left with the bands: the stack's own padding \
             is zero — the box IS the full sheet (got body: {shared})",
        );

        // (2b) THE GAP IS THE SEPARATION — the sibling rule carries the 10 px
        // inter-sheet gap (T-049's separation width carried over), and the
        // two sides hold T-049's ink: gap `--mv-muted` against sheet
        // `--mv-bg` — the pair T-049's method measured at 6.11:1 bright /
        // 6.15:1 dark, comfortably over the ≥ 3:1 bar the supersession keeps.
        let gap = first_body(
            &screen,
            ".mv-page + .mv-page",
            "DS-025: the gap between boxes is the visible separation",
        );
        assert!(
            gap.contains("margin-top: 10px"),
            "DS-025: the inter-sheet gap is the separation, 10 px on screen \
             (got body: {gap})",
        );
        assert!(
            shared.contains("background: var(--mv-muted)"),
            "T-049's method carried over: the gap ink is the skin's `--mv-muted`, the \
             measured 6.11:1 / 6.15:1 partner of `--mv-bg` (got body: {shared})",
        );

        // (3) THE FORKED ASSERTION — RE-PINNED, never retired (the ruling
        // quoted in this module's header: FR-019 released only "no wrapper"
        // and "no DOM mutation"; the no-box duty transfers to the box that
        // now structures the content — a drawn edge breaks the exact-fit
        // chain either way, and the separation is a gap, never ink), as
        // T-063 re-derives it on the owner's word (old → new quoted in the
        // header's amendment): the drawn-EDGE class (`border:`/`border-`/
        // `outline`) stays forbidden on BOTH bodies — it IS layout, and the
        // exact-fit reason stands — while `box-shadow` is released on the
        // SHEET alone (decoration-only per css-backgrounds-3 §6.1.3, the
        // owner's reference value pinned present below) and stays forbidden
        // on the stack container, its old home.
        for body in [&shared, &page] {
            for forbidden in ["border:", "border-", "outline"] {
                assert!(
                    !body.contains(forbidden),
                    "W15 step 3 / T-052's review follow-up (a): the sheet structure never \
                     grows a drawn box — no `{forbidden}` may fence the content \
                     (got body: {body})",
                );
            }
        }
        assert!(
            !shared.contains("box-shadow"),
            "T-063: the stack container still grows no drawn box — a shadow on the \
             container is the frame line the desk backdrop replaces (got body: {shared})",
        );

        // (4) THE PRINT ARM (the supersession's new text): each box prints
        // as one sheet, the last forces no sheet after it, the screen gap is
        // zeroed on paper, and NO band-era flatten survives on the A4 arm.
        let print = print_rules();
        let print_page = first_body(
            &print,
            "#mv-document[data-layout] .mv-page",
            "DS-025: the A4 print arm addresses the boxes (the same-model route)",
        );
        assert!(
            print_page.contains("break-after: page") && print_page.contains("margin: 0"),
            "W16 step 5 / DS-025: the screen's page boxes ARE the printed pages, and \
             the inter-sheet gap is zeroed on paper (got body: {print_page})",
        );
        let print_last = first_body(
            &print,
            ".mv-page:last-of-type",
            "DS-025: the last box carries break-after: auto",
        );
        assert!(
            print_last.contains("break-after: auto"),
            "FR-020/AC-034: no blank trailing sheet on paper (got body: {print_last})",
        );
        for body in body_with_selector(&print, "[data-layout]") {
            assert!(
                !body.contains("width: auto") && !body.contains("background-image"),
                "FR-020's reconciliation: the A4 arm carries NO band-era flatten — the \
                 sheet width stands on paper (got body: {body})",
            );
        }

        // (4b) THE MODE-SCOPED `@page` RULE — injected at runtime, so the
        // pin reads the shipped source: present, print-scoped, keyed to BOTH
        // orientations, and removed on the infinite arm.
        let paginator = read_repo_file("../frontend/render-surface/paginator.ts");
        assert!(
            paginator.contains("@media print { @page { size: A4 ")
                && paginator.contains("margin: 0; }"),
            "DS-025: the mode-scoped `@page {{ size: A4 …; margin: 0 }}` rule exists, \
             print-scoped — injected while an A4 mode is active",
        );
        assert!(
            paginator.contains("\"portrait\"")
                && paginator.contains("\"landscape\"")
                && paginator.contains("installPrintPageRule")
                && paginator.contains("removePrintPageRule"),
            "AC-034: the injection keys to BOTH orientations and the infinite arm \
             removes it (never in infinite)",
        );

        // (5) CULLING STILL STANDS — the unchanged selector now reaches the
        // page containers (invariant 2: the spelling's referent moved, the
        // behavior never relaxed).
        assert!(
            strip_comments(&stylesheet()).contains("content-visibility: auto"),
            "NFR-MEM-001: the screen's off-screen culling is present — at page \
             granularity through the unchanged `#mv-document > *` selector",
        );

        // (6) THE MARKUP + THE MOVE-ONLY PIN: still ONE <main>, still no
        // STATIC sheet wrapper (the boxes are runtime — AC-024's leg
        // unchanged), and the pagination source MOVES nodes only.
        let html = read_repo_file("../frontend/index.html");
        assert!(
            html.matches("<main").count() == 1
                && !html.contains("id=\"mv-sheet\"")
                && !html.contains("class=\"mv-sheet")
                && !html.contains("class=\"sheet")
                && !html.contains("mv-page\""),
            "W15 step 3 / AC-024's static leg: still ONE <main> and no sheet wrapper in \
             the markup — .mv-page boxes are created at RUNTIME (class=\"mv-page\" may \
             never appear in index.html)",
        );
        assert!(
            !paginator.contains("cloneNode") && paginator.contains("appendChild"),
            "FR-019's one-DOM-copy made checkable: the pagination source MOVES nodes \
             (appendChild) and never copies them (cloneNode absent) — exactly one copy \
             of the content exists before, during and after any pass",
        );

        // (7) T-063 — THE PRESENTATION LAYER (the owner's reference look):
        // the DESK backdrop (A4-scoped on <body>, mirrored from data-layout
        // in applyLayout's same motion), the SHEET's reference shadow, and
        // BOTH neutralized on paper. The desk paints the gap's own tone
        // (`var(--mv-muted)`), so the surround — left, right and between —
        // reads as one desk and the sheet keeps T-049's measured pair:
        // 6.11:1 bright / 6.15:1 dark, one number carrying sheet-versus-gap
        // AND sheet-versus-desk over the >= 3:1 bar.
        let desk = first_body(
            &screen,
            "body[data-mv-a4]",
            "T-063: the A4 desk backdrop rule exists on screen (body[data-mv-a4])",
        );
        assert!(
            desk.contains("background: var(--mv-muted)"),
            "T-063: the A4 desk is the skin's --mv-muted — the gap's tone, the \
             measured 6.11:1 / 6.15:1 partner of --mv-bg (got body: {desk})",
        );
        assert!(
            page.contains("box-shadow: 0 3px 14px rgb(0 0 0 / 45%)"),
            "T-063 (the owner's reference, screen rule): the sheet carries the \
             reference's drop shadow — decoration-only, css-backgrounds-3 §6.1.3 \
             \"Shadows do not influence layout\" (got body: {page})",
        );
        assert!(
            print_page.contains("box-shadow: none"),
            "T-063: no shadow on paper — the reference's own print rule \
             (.page {{ box-shadow: none }}) (got body: {print_page})",
        );
        let print_desk = first_body(
            &print,
            "body[data-mv-a4]",
            "T-063: the desk is addressed in print (paper gets no backdrop)",
        );
        assert!(
            print_desk.contains("background: var(--mv-bg)"),
            "T-063: on paper the desk returns to the sheet tone — var(--mv-bg) is \
             #ffffff under the print palette pin, whatever the screen skin \
             (got body: {print_desk})",
        );
        // The mirror at its source (the honest limit stands: this pin reads
        // SOURCE — the shipped applyLayout sets and clears the body
        // attribute alongside data-layout, same motion, one flip).
        let surface = read_repo_file("../frontend/render-surface/render-surface.ts");
        assert!(
            surface.contains("document.body.dataset.mvA4 = next")
                && surface.contains("delete document.body.dataset.mvA4"),
            "T-063: applyLayout mirrors the A4 state onto <body> in the same motion \
             (data-mv-a4 set with data-layout, deleted on the infinite arm)",
        );
    }
}

// ---------------------------------------------------------------------------
// T-054's added units (the census delta beside the re-derived pin above) —
// the SPLITTER PATH pins DS-025's headless legs that live in the shipped
// frontend source (AC-034's named headless legs; the honest limit stands:
// this project has no JS unit runner and no browser harness, so what pins
// headlessly is SOURCE):
//   * the pagination path for BOTH A4 values with `unpaginate` on the
//     infinite arm, the four invalidation reasons wired at their call sites,
//     the pass guarded to `data-layout`, and the mode-scoped print rule
//     installed/removed — the "both values, A4-only" leg;
//   * the PLACEMENT ORDER (AC2's required unit/source pin): the pass is
//     scheduled from `present` AFTER the swap's blocks-after phase
//     (`highlightCodeBlocks`) and two frames out — paint-first literal;
//   * the FIND integration: the epoch-redraw hook, page-first scroll, and
//     the W7 step 6 index drop on a text split.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod pagination_source_pin {
    use super::print_stylesheet_pin::read_repo_file;

    fn surface() -> String {
        read_repo_file("../frontend/render-surface/render-surface.ts")
    }

    fn paginator() -> String {
        read_repo_file("../frontend/render-surface/paginator.ts")
    }

    /// The body of `present` — from its declaration to the next top-level
    /// function (`resolveBlock`) — so the placement pin reads exactly the
    /// region it claims about (Q-006: no parser, first-declaration slicing).
    fn present_body(surface: &str) -> String {
        let start = surface
            .find("export function present(")
            .expect("the surface carries present (design C5's contract)");
        let end = surface[start..]
            .find("async function resolveBlock(")
            .expect("present ends where resolveBlock begins")
            + start;
        surface[start..end].to_string()
    }

    #[test]
    fn the_shipped_source_carries_the_pagination_path_for_both_a4_values() {
        let surface = surface();
        let paginator = paginator();

        // The pass is keyed to BOTH A4 values (the mode vocabulary it
        // paginates) and guarded to `data-layout`: no attribute ⇒ no pass,
        // no container, no width (anti-creep edge (b), literally).
        for value in ["a4_portrait", "a4_landscape"] {
            assert!(
                paginator.contains(&format!("\"{value}\"")),
                "AC-034/DS-025: the shipped source carries the pagination path for \
                 `{value}` (the pass keys to both A4 values)",
            );
        }
        assert!(
            paginator.contains("root.dataset.layout === undefined"),
            "DS-025: the pass runs ONLY while data-layout is present — infinite \
             schedules nothing (no pass, no container, no width)",
        );

        // The four invalidation reasons, each at its call site: present
        // (post-swap scheduling — asserted for ORDER by the pin below),
        // settle (async block settlement), mode (the attribute flip) and
        // zoom (the scale step, carrying the anchor).
        for reason in [
            "invalidate(\"present\")",
            "invalidate(\"settle\")",
            "invalidate(\"mode\")",
            "invalidate(\"zoom\", anchor)",
        ] {
            assert!(
                surface.contains(reason),
                "DS-025's workflow: the surface wires `{reason}` — reason ∈ \
                 {{present, settle, mode, zoom}}",
            );
        }

        // `unpaginate` on the infinite arm: a switch to infinite flattens
        // instead of re-splitting (DS-025 step 7).
        assert!(
            surface.contains("unpaginate(root)"),
            "DS-025: a switch to infinite calls unpaginate — the flatten restores the \
             continuous column",
        );

        // The mode-scoped print rule follows the same arm both ways.
        assert!(
            surface.contains("installPrintPageRule(") && surface.contains("removePrintPageRule()"),
            "DS-025/W16: the `@page` rule is installed for an A4 mode and removed on \
             the infinite arm (never in infinite)",
        );

        // MEM-001's slice profile in the shipped source: the measure phase
        // yields to the event loop between batches (one forced reflow per
        // slice, then read-only rect loops) — the mechanism, no number
        // attached to it.
        assert!(
            paginator.contains("MEASURE_SLICE_BLOCKS")
                && paginator.contains("setTimeout(resolve, 0)"),
            "NFR-MEM-001's responsiveness clause: the pass yields to the event loop \
             between measurement batches (slice-yielding — the window can be scrolled \
             and closed during a big pass)",
        );
        assert!(
            paginator.contains("state.epoch += 1"),
            "DS-025: every completed pass bumps PaginatorState.epoch (the overlay \
             redraw keys off it)",
        );
    }

    #[test]
    fn the_pass_runs_post_swap_post_blocks_after_and_after_the_first_frame() {
        let surface = surface();
        let body = present_body(&surface);

        let blocks_after = body
            .find("highlightCodeBlocks(root);")
            .expect("present runs the blocks-after phase (DS-018) as its last work");
        let scheduled = body
            .find("invalidate(\"present\")")
            .expect("present schedules the A4 pass (DS-025's placement)");
        assert!(
            blocks_after < scheduled,
            "AC2/DS-025: the pass is scheduled POST-present and POST-blocks-after — \
             `highlightCodeBlocks(root)` is the phase before it (got present's body: \
             {body})",
        );

        // Paint-first, literally: the scheduling goes through TWO frames —
        // frame N's callback runs before frame N paints the swap, frame
        // N+1's runs after it — so the first frame never waits on the pass.
        let head = &body[..scheduled];
        assert!(
            head.matches("requestAnimationFrame").count() >= 2,
            "AC2/DS-025: paint-first — the present scheduling nests two \
             requestAnimationFrame calls, so the pass starts after the first painted \
             frame (got present's body: {body})",
        );
    }

    #[test]
    fn find_integrates_with_pagination() {
        let surface = surface();
        let paginator = paginator();

        // (i) Refs survive the move by construction (move-only, pinned in
        // the re-derived a4_page_edge_pin) — so the index needs no rebuild;
        // what the surface wires is the EPOCH REDRAW: every completed pass
        // redraws the overlay against the new rectangles on the next frame.
        assert!(
            surface.contains("setPaginationHooks({") && surface.contains("onPass: (result) => {"),
            "DS-025 invariant 3 (ii): the surface registers its onPass hook with the \
             paginator",
        );
        assert!(
            surface.contains("if (findState.open) scheduleOverlayRedraw();"),
            "DS-025 invariant 3 (ii): an ordinary pass redraws the find overlay on the \
             next frame (the moved content's rectangles)",
        );

        // (ii) The ONE reference-destroying event — a text split — drops the
        // find index exactly as present() does (W7 step 6: O(1), the next
        // invocation rebuilds).
        assert!(
            paginator.contains("textSplit = true") && surface.contains("if (result.textSplit)"),
            "DS-025 invariant 3 (iv): a text-node split reports itself",
        );
        let hook = surface
            .find("if (result.textSplit)")
            .expect("the surface consumes the textSplit flag");
        assert!(
            surface[hook..hook + 200].contains("invalidateFind();"),
            "W7 step 6 / DS-025 invariant 3 (iv): the split drops the find state \
             exactly as present() does — no stale refs can be drawn",
        );

        // (iii) Page-first scroll: next/previous scrolls the match's page
        // into view first (exact rect even while culled), the rectangle is
        // read after it, and the following frame lands on the match.
        assert!(
            surface.contains("scrollPageIntoView(frame)"),
            "DS-025 invariant 3 (iii): find scrolls the match's PAGE into view first",
        );
        assert!(
            surface.contains("function scrollCurrentNextFrame()"),
            "DS-025 invariant 3 (iii): the range rectangle is drawn/scrolled on the \
             following frame, today's in-between fallback covering the moment",
        );
        assert!(
            paginator.contains("export function scrollPageIntoView("),
            "DS-025 invariant 3 (iii): the page-first helper is the paginator's (the \
             page boxes are its containers)",
        );
    }
}

// ---------------------------------------------------------------------------
// T-056's added units (T-054's review follow-ups (2) and (3) made
// checkable) - the honest limit of the module above stands unchanged: no JS
// unit runner and no browser harness, so what pins headlessly is SOURCE,
// plus the restore MATH (the shipped delta formula proved scroll-invariant
// by a unit test over that exact arithmetic):
//   * follow-up (2), the stale-anchor race: every early return of `runPass`
//     clears `pendingAnchor`, `unpaginate` clears it on the flatten, and
//     `paginate` consumes it before its first return - a record can never
//     outlive the pass window it was recorded for;
//   * follow-up (3), the mid-pass scroll: `anchorRecord` stores and
//     `anchorRestore` recomputes the block's DOCUMENT top on both ends, so
//     a scroll landing during the pass cancels out of the delta instead of
//     being reverted (MEM-001's "scrolled normally" clause).
// ---------------------------------------------------------------------------
#[cfg(test)]
mod anchor_contract_pin {
    use super::print_stylesheet_pin::read_repo_file;

    fn paginator() -> String {
        read_repo_file("../frontend/render-surface/paginator.ts")
    }

    /// The region of `source` from `start` (inclusive) to the next `end`
    /// marker - first-declaration slicing, as in the modules above (Q-006:
    /// no parser).
    fn region<'a>(source: &'a str, start: &str, end: &str, must: &str) -> &'a str {
        let from = source
            .find(start)
            .unwrap_or_else(|| panic!("the shipped source carries {must}"));
        let after = from + start.len();
        let to = source[after..]
            .find(end)
            .map(|at| after + at)
            .unwrap_or_else(|| panic!("{must} ends where `{end}` begins"));
        &source[from..to]
    }

    #[test]
    fn every_run_pass_guard_clears_the_pending_anchor_and_the_flatten_clears_it_too() {
        let source = paginator();
        let run_pass = region(
            &source,
            "async function runPass(",
            "function finishPass(",
            "runPass",
        );

        // Every early return is preceded, inside its own guard block, by a
        // clearing: splitting on the return statement puts each guard's text
        // in the segment before it, so a guard added later WITHOUT a clear
        // fails here - a silent unhandled return is the defect class the AC
        // names.
        let segments: Vec<&str> = run_pass.split("return null;").collect();
        for (index, segment) in segments.iter().enumerate().take(segments.len() - 1) {
            assert!(
                segment.contains("pendingAnchor = null;"),
                "T-054 review follow-up (2): runPass early return #{} must clear \
                 pendingAnchor before returning - a pass that never reaches paginate \
                 must not strand the record for a LATER pass (got runPass: {run_pass})",
                index + 1,
            );
        }
        assert_eq!(
            segments.len() - 1,
            2,
            "runPass's early-return census: exactly the two guard paths carry \
             `return null` today - a new early return must be dispositioned here too \
             (got runPass: {run_pass})",
        );
        assert_eq!(
            run_pass.matches("return result;").count(),
            1,
            "runPass's only other return is its final `return result`, after the \
             consuming paginate call - every remaining return is a `return null` \
             guard, pinned above (got runPass: {run_pass})",
        );
        let consumed = run_pass
            .find("await paginate(root, mode, generation)")
            .expect("runPass runs the pass through the consuming paginate call");
        let returned = run_pass
            .find("return result;")
            .expect("runPass returns the pass result at its end");
        assert!(
            consumed < returned,
            "runPass's final return follows the consuming call (got runPass: {run_pass})",
        );

        // The flatten clears it too: applyLayout's infinite arm deletes the
        // attribute and calls unpaginate in the SAME synchronous block, so
        // the flatten is the mode-flip path the race needs covered.
        let unpaginate = region(
            &source,
            "export function unpaginate(",
            "async function runPass(",
            "unpaginate",
        );
        assert!(
            unpaginate.contains("pendingAnchor = null;"),
            "T-054 review follow-up (2): unpaginate clears the pending anchor on the \
             flatten - a pass scheduled across a flip to infinite must never restore \
             through a pre-flip record (got unpaginate: {unpaginate})",
        );

        // `invalidate`'s own early return sits BEFORE its only pending write
        // (dispositioned, not silently assumed): that guard can neither
        // create nor strand a record - it returns before the assignment.
        let invalidate = region(
            &source,
            "export function invalidate(",
            "export function unpaginate(",
            "invalidate",
        );
        let guard = invalidate
            .find("root.dataset.layout === undefined) return;")
            .expect("invalidate guards to data-layout (anti-creep edge (b))");
        let write = invalidate
            .find("pendingAnchor = anchor;")
            .expect("invalidate carries the zoom arm's caller-recorded anchor");
        assert!(
            guard < write,
            "invalidate's early return precedes its only pendingAnchor write (got \
             invalidate: {invalidate})",
        );

        // `paginate` consumes at its FIRST statements: no return of its own
        // (mv-empty, empty-blocks, probe failure, both interruption guards)
        // can run before the read-and-clear.
        let paginate = region(
            &source,
            "async function paginate(",
            "function createPage(",
            "paginate",
        );
        let consume = paginate
            .find("pendingAnchor = null;")
            .expect("paginate consumes the caller's record at its start");
        let first_return = paginate
            .find("return ")
            .expect("paginate returns something eventually");
        assert!(
            consume < first_return,
            "paginate clears the record before its first return - every path INTO \
             paginate consumes it (got paginate head: {})",
            &paginate[..first_return],
        );
    }

    #[test]
    fn the_anchor_records_and_restores_in_document_space_on_both_ends() {
        let source = paginator();

        // RECORD end: BOTH branches (page-descended and flat) store the
        // document top - never the viewport rect alone.
        let record = region(
            &source,
            "export function anchorRecord(",
            "export function scrollPageIntoView(",
            "anchorRecord",
        );
        assert_eq!(
            record.matches("top: rect.top + window.scrollY").count(),
            2,
            "T-054 review follow-up (3): both anchorRecord branches store the \
             DOCUMENT top - rect.top + window.scrollY (got anchorRecord: {record})",
        );
        assert!(
            !record.contains("top: rect.top }"),
            "no viewport-only top survives in anchorRecord (got anchorRecord: {record})",
        );

        // RESTORE end: the delta is recomputed in the same space - a document
        // displacement, not a viewport one.
        let restore = region(
            &source,
            "export function anchorRestore(",
            "function schedulePass(",
            "anchorRestore",
        );
        assert!(
            restore.contains("rect.top + window.scrollY - anchor.top"),
            "T-054 review follow-up (3): anchorRestore recomputes the block's \
             DOCUMENT top and subtracts the recorded DOCUMENT top (got anchorRestore: \
             {restore})",
        );
        assert!(
            !restore.contains("getBoundingClientRect().top - anchor.top"),
            "the old viewport-delta formula is gone from the restore - a mid-pass \
             scroll would be folded into it and reverted (got anchorRestore: \
             {restore})",
        );

        // CONSISTENCY with the gap math: the measure phase's tops read the
        // SAME space, so record, measure and restore share one coordinate
        // system with no conversion anywhere the anchor path touches.
        let measure = region(
            &source,
            "function measure(",
            "function remeasureFrom(",
            "measure",
        );
        assert!(
            measure.contains("top: rect.top + window.scrollY"),
            "the gap math's measured tops are document coordinates - the anchor's \
             space (got measure: {measure})",
        );

        // The bin's remaining viewport-relative reads (liveTop / straddle /
        // range probes) never straddle a yield: paginate awaits EXACTLY
        // once, in the measure loop before the bin marker, so those reads
        // and the arithmetic over them stay inside one synchronous task.
        let paginate = region(
            &source,
            "async function paginate(",
            "function createPage(",
            "paginate",
        );
        let awaits = paginate.matches("await yieldToEventLoop()").count();
        let bin = paginate
            .find("// ---- BIN:")
            .expect("the pass marks its bin phase");
        let yield_after_bin = paginate[bin..].find("await yieldToEventLoop()");
        assert!(
            awaits == 1 && yield_after_bin.is_none(),
            "NFR-MEM-001's read consistency: the pass's only yield sits in the \
             measure loop BEFORE the bin - the bin's viewport-relative split-boundary \
             reads never straddle an event-loop yield (got {awaits} awaits in paginate)",
        );
    }

    /// The shipped restore arithmetic, in the browser's own terms: a block's
    /// viewport rect top is its document top minus the current scroll - the
    /// read `rect.top + window.scrollY` undoes exactly that.
    fn viewport_top(document_top: f64, scroll: f64) -> f64 {
        document_top - scroll
    }

    #[test]
    fn the_document_space_delta_keeps_a_mid_pass_scroll_content_relative() {
        // RECORD end: stored top = rect.top + scrollY.
        let record_scroll = 950.0;
        let block_doc = 1000.0;
        let recorded = viewport_top(block_doc, record_scroll) + record_scroll;
        assert_eq!(recorded, block_doc);

        // A scroll DURING the pass (MEM-001: the window may be scrolled
        // normally): the user moves to 1350 before the restore runs, and
        // the block's document place has not shifted (no layout change).
        let mid_pass_scroll = 1350.0;
        let delta = viewport_top(block_doc, mid_pass_scroll) + mid_pass_scroll - recorded;
        assert_eq!(
            delta, 0.0,
            "the mid-pass scroll cancels out of both ends of the document-space read"
        );
        assert_eq!(
            mid_pass_scroll + delta,
            mid_pass_scroll,
            "the user's mid-pass scroll STANDS - the restore does not revert it",
        );

        // NEGATIVE CONTROL - the old viewport delta (rect.top minus the
        // recorded VIEWPORT top) folds the mid-pass scroll in and reverts it
        // to the recorded position: the defect T-054's review recorded (3).
        let old_delta = viewport_top(block_doc, mid_pass_scroll) - (block_doc - record_scroll);
        assert_eq!(
            mid_pass_scroll + old_delta,
            record_scroll,
            "the old viewport delta reverted the mid-pass scroll back to the recorded \
             one - the defect this unit pins",
        );

        // A layout shift WITH the mid-pass scroll (a zoom re-split moved the
        // block's document place 1000 -> 1100): the document delta is
        // exactly the document displacement, so the content-relative place
        // holds AND the scroll stays the user's.
        let shifted_doc = 1100.0;
        let delta_shift = viewport_top(shifted_doc, mid_pass_scroll) + mid_pass_scroll - recorded;
        assert_eq!(
            delta_shift,
            shifted_doc - recorded,
            "the delta is the document displacement alone - scroll-free at both reads",
        );
        let viewport_before = viewport_top(block_doc, mid_pass_scroll);
        let viewport_after = viewport_top(shifted_doc, mid_pass_scroll + delta_shift);
        assert_eq!(
            viewport_after, viewport_before,
            "content-relative: the block sits where the user's own scroll had put it",
        );

        // And without a mid-pass scroll the original zoom-restore behaviour
        // is kept: the block lands back at its recorded VIEWPORT top.
        let delta_plain = viewport_top(shifted_doc, record_scroll) + record_scroll - recorded;
        assert_eq!(
            viewport_top(shifted_doc, record_scroll + delta_plain),
            block_doc - record_scroll,
            "no mid-pass scroll: the reader's place across a scale change is unchanged",
        );
    }
}
