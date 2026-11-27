//! `ViewerState` and the shell-internal presentation gate (design C3 /
//! DS-005; W1 step 3, W2 steps 5–6, W4, W6(a)).

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ipc_contract::{BlockError, ReadError, RenderPayload};
use watcher::WatchHandle;

/// The shell's state machine (design C3): it governs **side effects**, not
/// display — a watcher exists only in `Document`; `Empty` and `Unreadable`
/// hold no path, so refresh never re-runs the pipeline there (the answer is
/// re-derived per state: `Unreadable` re-presents its stored reason, `Empty`
/// stays silent — W4 step 5); every successful open replaces
/// the state wholesale, so FR-002's "replace, never merge" holds at the state
/// level as well (DS-005).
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
    /// The last open failed (FR-006): no path, no watcher — recovery only
    /// through File→Open (W6(a) step 4).
    Unreadable(ReadError),
}

impl ViewerState {
    /// The path refresh and the watcher-sink re-read act on; `None` in
    /// `Empty` and `Unreadable` (W4 step 5: with no current path refresh
    /// never re-reads — `Unreadable` re-presents its stored reason, `Empty`
    /// stays silent).
    pub fn current_path(&self) -> Option<&Path> {
        match self {
            ViewerState::Document { path, .. } => Some(path),
            ViewerState::Empty | ViewerState::Unreadable(_) => None,
        }
    }

    /// The recorded block errors of the current presentation (FR-007's
    /// terminal record — in memory only, SW-007); empty outside `Document`.
    pub fn block_errors_for_document(&self) -> &[BlockError] {
        match self {
            ViewerState::Document { block_errors, .. } => block_errors,
            ViewerState::Empty | ViewerState::Unreadable(_) => &[],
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
#[derive(Debug, Default)]
pub struct ShellState {
    viewer: ViewerState,
    page_loaded: bool,
    pending: Option<RenderPayload>,
}

/// What a `Refresh` re-derives from the stored state alone — the state-
/// derived answer of design C3's presentation gate (W4 step 5 / W2 step 9):
/// one enum, three arms, computed by [`ShellState::refresh_answer`]. The
/// `RePresent` variant deliberately carries a payload and **no path**: the
/// refresh arm cannot re-read or touch the fs for a stored failure, only
/// re-deliver it.
#[derive(Debug, PartialEq, Eq)]
pub enum RefreshAnswer {
    /// Re-run the one open pipeline on the presented path (`Document`).
    Reread(PathBuf),
    /// Re-present the stored `ReadError` as the same payload (`Unreadable`).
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
            path,
            watch: carried.or(fresh_watch),
            block_errors: Vec::new(),
        };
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
            ViewerState::Empty | ViewerState::Unreadable(_) => true,
        }
    }

    /// A failed open moves to `Unreadable`, dropping any live watcher
    /// (W6(a) step 2: nothing is presented, so nothing is watched). The
    /// reason is kept on the state (design C3's `Unreadable(ReadError)`) and
    /// re-presented by the refresh arm's state-derived answer below
    /// ([`Self::refresh_answer`]) without any re-read.
    pub fn open_failed(&mut self, error: ReadError) {
        self.viewer = ViewerState::Unreadable(error);
    }

    /// The path the current document was opened from (for the refresh arm —
    /// the user's F5 or the bridge's post-subscription startup request).
    pub fn current_path(&self) -> Option<PathBuf> {
        self.viewer.current_path().map(Path::to_path_buf)
    }

    /// Why nothing is presented right now, if the last open failed — the
    /// refresh arm rebuilds it as the same `RenderPayload::Unreadable`, with
    /// no path and no re-read; `None` for `Empty` and `Document`.
    pub fn unreadable_reason(&self) -> Option<ReadError> {
        match self.viewer {
            ViewerState::Unreadable(error) => Some(error),
            ViewerState::Empty | ViewerState::Document { .. } => None,
        }
    }

    /// What a `Refresh` (F5 **or** the bridge's post-subscription startup
    /// request — design C3's presentation gate, W4 step 5 / W2 step 9) asks
    /// the shell to do, re-derived from the stored state alone:
    /// `Document` ⇒ re-run the one open pipeline on the presented path,
    /// `Unreadable` ⇒ re-present the stored `ReadError` as the same payload
    /// (no path is held, so no re-read is even possible), `Empty` ⇒ a silent
    /// no-op (nothing was ever held). No watcher is re-armed here — the
    /// `Document` leg reuses the live same-path handle inside [`crate::pipeline::run_open`]
    /// (`needs_fresh_watch`).
    pub fn refresh_answer(&self) -> RefreshAnswer {
        match (self.current_path(), self.unreadable_reason()) {
            (Some(path), _) => RefreshAnswer::Reread(path),
            (None, Some(reason)) => RefreshAnswer::RePresent(RenderPayload::Unreadable(reason)),
            (None, None) => RefreshAnswer::NoOp,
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
            ViewerState::Empty | ViewerState::Unreadable(_) => false,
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

        // Exit via Unreadable: the handle is dropped with the old state.
        state.open_failed(ReadError {
            kind: ipc_contract::ReadErrorKind::Missing,
        });
        assert!(state.current_path().is_none(), "Unreadable holds no path");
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

        // A failed open leaves no record target either.
        state.open_failed(ReadError {
            kind: ipc_contract::ReadErrorKind::Io,
        });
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

    #[test]
    fn refresh_has_no_path_until_a_document_is_open() {
        let mut state = ShellState::default();
        assert!(state.current_path().is_none()); // Empty ⇒ refresh no-op
        state.open_failed(ReadError {
            kind: ipc_contract::ReadErrorKind::Missing,
        });
        // Unreadable ⇒ no path to re-run (W4 step 5: the arm re-presents the
        // stored reason instead of logging a no-op).
        assert!(state.current_path().is_none());
        assert_eq!(
            state.unreadable_reason().map(|reason| reason.kind),
            Some(ipc_contract::ReadErrorKind::Missing),
            "the state carries the failure reason for the refresh re-presentation",
        );

        let (_dir, file) = temp_doc("refresh");
        state.open_succeeded(file.clone(), None);
        assert_eq!(state.current_path().as_deref(), Some(file.as_path()));
        assert!(state.unreadable_reason().is_none());
    }

    // ------------------------------------------------------------------
    // The state-derived Refresh answer (C3's presentation-gate fix:
    // W4 step 5 / W2 step 9) — one arm per ViewerState, headless.
    // ------------------------------------------------------------------

    /// AC2's unreadable arm: refresh with a stored error rebuilds the SAME
    /// `RenderPayload::Unreadable` from the recorded `ReadError` — and the
    /// answer carries no path at all, so the arm physically cannot re-read
    /// or touch the fs (recovery stays File→Open, W6(a)).
    #[test]
    fn refresh_re_presents_the_recorded_error_without_a_path() {
        let mut state = ShellState::default();
        state.open_failed(ReadError {
            kind: ipc_contract::ReadErrorKind::PermissionDenied,
        });

        assert_eq!(
            state.refresh_answer(),
            RefreshAnswer::RePresent(RenderPayload::Unreadable(ReadError {
                kind: ipc_contract::ReadErrorKind::PermissionDenied,
            })),
            "the stored reason is rebuilt as the identical payload — no path, no re-read",
        );
        assert!(
            state.current_path().is_none(),
            "Unreadable holds no path the arm could open",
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
    /// the one open pipeline on ITS path (the startup replay and F5 both
    /// route here; the same-path watch carry inside `run_open` is pinned by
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
        // document, so the same refresh switches to the re-present arm.
        state.open_failed(ReadError {
            kind: ipc_contract::ReadErrorKind::Missing,
        });
        assert!(
            matches!(state.refresh_answer(), RefreshAnswer::RePresent(_)),
            "after a failed open the answer re-presents instead of re-running",
        );

        let _ = std::fs::remove_dir_all(&dir);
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
