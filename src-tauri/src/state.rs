//! `ViewerState` and the shell-internal presentation gate (design C3 /
//! DS-005; W1 step 3, W2 steps 5–6, W4, W6(a)).

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ipc_contract::{BlockError, ReadError, RenderPayload};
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
#[derive(Debug, Default)]
pub struct ShellState {
    viewer: ViewerState,
    page_loaded: bool,
    pending: Option<RenderPayload>,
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
    fn print_rules() -> Vec<(String, String)> {
        rules_of(&at_rule_body(
            &strip_comments(&stylesheet()),
            "@media print",
        ))
    }

    /// The stylesheet with its `@media print` at-rule removed — the screen
    /// region the print rules must leave untouched (comments stripped first,
    /// for the same reason as above: the cut must fall on declarations).
    fn screen_rules() -> Vec<(String, String)> {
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

    fn body_with_selector<'a>(rules: &'a [(String, String)], needle: &str) -> Vec<&'a str> {
        rules
            .iter()
            .filter(|(selector, _)| selector.contains(needle))
            .map(|(_, body)| body.as_str())
            .collect()
    }

    /// The first rule body whose selector carries `needle`, with the
    /// "must exist" expectation built in.
    fn first_body(rules: &[(String, String)], needle: &str, must: &str) -> String {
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

    /// W16 step 5's pagination half: the browser's natural fragmentation
    /// only — the screen scale never leaks in (`zoom: 1` pinned over W14's
    /// inline style), the A4 screen bands are neutralized (never
    /// double-printing as separators), the screen-only off-screen culling
    /// never drops a block from the printed pages, and the block invents no
    /// fragmentation of its own: no `break-inside`, no fixed print heights
    /// (Q-006 discipline; the live multipage pass is the owner-run step).
    #[test]
    fn the_print_pagination_stays_natural_and_screen_scale_never_leaks_in() {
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
            "W16 step 5: the column is re-derived at page width",
        );

        // DS-023 (a): the print neutralization covers BOTH orientation values
        // through ONE shared selector — `#mv-document[data-layout]` — so the
        // pin re-cut from `[data-layout="a4"]` to the shared form keeps
        // pinning what W16 step 5 promises (bands never double-print) for
        // portrait AND landscape alike.
        let sheets = first_body(
            &rules,
            "[data-layout]",
            "the A4 screen bands (both orientation values) are addressed in print (W16 step 5)",
        );
        assert!(
            sheets.contains("background-image: none") && sheets.contains("width: auto"),
            "W16 step 5: the A4 bands are neutralized for both values — they never double-print",
        );

        let print_text = format!("{:?}", rules);
        assert!(
            print_text.contains("content-visibility: visible"),
            "FR-020: print serializes every block — the screen's off-screen \
             culling (NFR-MEM-001) is screen-scoped and may never drop content \
             at a page break",
        );
        assert!(
            !print_text.contains("break-inside") && !print_text.contains("height:"),
            "W16 step 5 / Q-006: no fragmentation invention and no fixed print \
             heights — the browser's own pagination decides",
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
// T-049's headless source pin (FR-019's A4 leg - "visibly separated sheets";
// the owner's live bar from the checklist run: CLEARLY visible page starts and
// ends), UPDATED by T-050 (the owner's screenshot: the strengthened rule ran
// THROUGH body text - the reviewer's follow-up 3 predicted exactly that): the
// separator ships as the SAME strengthened band - a 10 px `--mv-border` edge
// band carrying a centered 2 px rule in the skin's `--mv-muted` ink (6.11:1
// bright / 6.15:1 dark against `--mv-bg`; T-050 moved only the painted EXTENT,
// so those numbers stand) - now tiled 1.5rem wide from the padding box's top
// left and repeated on the vertical axis alone: the mark covers the sheet's
// side margin [0, 1.5rem) and the content box begins at 1.5rem, so the
// reading flow is never crossed (geometry, not a lucky gap). It stays exactly
// what W15 step 3 allows: ONE `background-image` on the ONE container. No box
// property may fence the content, no wrapper element enters the markup, and
// the culling rule is untouched. Negative controls: revert the band stops to
// the 1 px hairline (or drop `var(--mv-muted)`) => this test fails; drop
// `background-size` / `background-repeat: repeat-y`, or widen the tile past
// the side padding => the mark paints across the full sheet and strikes
// through body text again => this test fails; restore either form => green.
// ---------------------------------------------------------------------------
#[cfg(test)]
mod a4_page_edge_pin {
    use super::print_stylesheet_pin::{read_repo_file, strip_comments, stylesheet};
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
    fn the_a4_page_edge_is_a_strengthened_background_band_and_never_a_box() {
        let body = shared_layout_rule_body();

        assert!(
            body.contains("background-image: repeating-linear-gradient("),
            "T-049/FR-019: the page edge is still ONE repeating background band (W15 step 3's \
             mechanism - separators are backgrounds, never boxes) (got body: {body})",
        );
        assert!(
            body.contains("var(--mv-muted)"),
            "T-049: the strengthened 2 px page-edge rule rides the skin's `--mv-muted` ink \
             (6.11:1 / 6.15:1 vs `--mv-bg`); dropping it reverts the separator to the 1.43:1 / \
             1.55:1 hairline the owner called too subtle (got body: {body})",
        );
        assert!(
            body.contains("var(--mv-border)"),
            "T-049: the 10 px edge band keeps the skin's `--mv-border` beside the rule \
             (got body: {body})",
        );
        // T-050: WHERE that mark is painted. The tile is the sheet's side
        // margin wide and repeats down the padding box alone, so the band
        // stops at the content box - the owner's screenshot of the rule
        // running THROUGH body text (the reviewer's follow-up 3 predicted it)
        // cannot come back as long as this holds.
        let size_at = body
            .find("background-size: ")
            .unwrap_or_else(|| panic!("the page-edge tile declares its width (T-050)"))
            + "background-size: ".len();
        let size_end = body[size_at..]
            .find(" var(--mv-band-pitch)")
            .unwrap_or_else(|| panic!("the page-edge tile is sized to the band pitch (T-050)"))
            + size_at;
        let side_padding = &body[size_at..size_end];
        assert!(
            body.contains("background-repeat: repeat-y")
                && body.contains("background-position: left top"),
            "T-050/FR-019: the page-edge mark repeats on the VERTICAL axis alone, anchored at \
             the padding box's top left - a horizontal repeat or a full-width tile paints the \
             rule straight through body text (got body: {body})",
        );
        // The tile's width IS the base rule's side padding: `side_padding` of
        // margin beside `side_padding` of padding means the mark ends exactly
        // where the content box - and the text - begins. Coupled, so a
        // padding change without a matching tile (or the reverse) fails here.
        assert!(
            screen_sheet().contains(&format!("padding: 2rem {side_padding} 4rem;")),
            "T-050: the mark's width ({side_padding}) must equal the container's side padding, \
             so the band stops at the content box where the text flows (the strike-through \
             regression)",
        );
        for forbidden in ["box-shadow", "border:", "border-", "outline"] {
            assert!(
                !body.contains(forbidden),
                "W15 step 3: the separator may never grow a box - no `{forbidden}` may fence the \
                 content (got body: {body})",
            );
        }

        // W15 step 3's other two constraints: the markup still carries NO
        // sheet/wrapper element, and the screen's off-screen culling is
        // untouched by the strengthened band.
        let html = read_repo_file("../frontend/index.html");
        assert!(
            html.matches("<main").count() == 1
                && !html.contains("id=\"mv-sheet\"")
                && !html.contains("class=\"mv-sheet")
                && !html.contains("class=\"sheet"),
            "W15 step 3 / AC-024's static leg: still ONE <main> and no sheet wrapper in the markup",
        );
        assert!(
            strip_comments(&stylesheet()).contains("content-visibility: auto"),
            "W15 step 3 / NFR-MEM-001: the screen's off-screen culling is untouched by the \
             strengthened band",
        );
    }
}
