//! watcher — the debounced watcher for *the currently open* path
//! (architecture component C2).
//!
//! Contract (design C2), verbatim:
//!
//! ```text
//! watcher::watch(path: &Path, sink: impl Fn(WatchEvent) + Send + 'static)
//!     -> Result<WatchHandle, WatchError>
//! WatchEvent = Changed | Removed            // for the watched path only — no path field
//! ```
//!
//! D3: this crate depends on its notify-class crate and the standard library
//! only — no mdcore, no ipc-contract, no Tauri (architecture D3). The sink is
//! a callback so *the shell* decides what a change means; the watcher decides
//! only *when* (debounce) and *whether the watched path still exists*.
//!
//! **Registration target (part-2b wiring decision, recorded):** the watcher
//! registers the watched file's **parent directory** (non-recursive) and keeps
//! exactly the events whose paths name the watched file. Design C2 fixes the
//! observable contract — "events only for the watched path", the re-registration
//! rule after an identity change at that path, and "it never follows the file
//! elsewhere" — but leaves the registration target to implementation (its
//! contract only says which *path* is watched). Watching the parent is what
//! makes all three hold uniformly across platforms: rename-away and
//! create-at-path arrive as events for the same path without a re-arm race,
//! and every other entry in the directory is filtered out before the debounce.
//! The base is registered **resolved** — symlinks in the directories collapsed
//! ([`absolute`]) — so the registered root, the filter target and the form the
//! backend reports events in are one and the same on every platform (macOS's
//! FSEvents reports the filesystem's real paths).
//!
//! **Debounce (SW-004):** trailing — each event on the path resets a 100 ms
//! timer ([`DEBOUNCE`]); once the burst has been quiet that long, the outcome
//! is decided by the path's existence *at that moment*: present ⇒
//! [`WatchEvent::Changed`], still gone ⇒ [`WatchEvent::Removed`] (design C2:
//! "a file that stays gone past the quiet period yields `Removed`"). The
//! 100 ms is counted **inside** NFR-PERF-002's 300 ms budget (system.md's
//! SW-004 decision on the confirmed PERF-002 breakdown). The timer math lives in [`Debounce`], a pure state
//! machine over an injected clock, so gate command 4 can pin the timing
//! without real filesystem sleeps (design's split table: "watcher units,
//! timing assertions").
//!
//! **Drop disarms:** [`WatchHandle::drop`] only sets a shutdown flag — it
//! never joins its thread. The state machine in C3 relies on that: a sink
//! callback runs *on* the watcher thread and may drop the very handle that
//! owns it (the shell re-opens on each event), which a joining drop would
//! deadlock.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use notify::{Event, RecursiveMode, Watcher};

/// The trailing debounce window (design C2 / SW-004): quiet time required
/// before one event is emitted for a burst.
pub const DEBOUNCE: Duration = Duration::from_millis(100);

/// Idle poll while no burst is pending. Bounds how quickly a dropped handle
/// stops the loop (drop never joins — see the module docs) and keeps the
/// quiet-deadline check responsive to sub-millisecond accuracy once woken.
const IDLE_TICK: Duration = Duration::from_millis(20);

/// What the watcher reports for the watched path (design C2 — deliberately
/// carries no path: the watcher knows exactly one).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchEvent {
    /// The watched path is present after the burst went quiet.
    Changed,
    /// The watched path was still absent after the burst went quiet
    /// (removed past the debounce window).
    Removed,
}

/// Registration failures (design C2: `watch` is a `Result` because
/// registration can fail — watch limits, directory permissions). The shell
/// treats `Err` as "no auto-refresh for this path"; no error UI exists
/// (Q-006 discipline).
#[derive(Debug)]
pub enum WatchError {
    /// The path has no parent directory that could be watched.
    NoParent,
    /// Resolving the path to watch failed (e.g. the working directory is
    /// unavailable).
    Io(io::Error),
    /// notify refused to register the watch.
    Notify(notify::Error),
    /// The watcher thread could not be spawned.
    Spawn(io::Error),
}

impl fmt::Display for WatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WatchError::NoParent => write!(f, "path has no parent directory to watch"),
            WatchError::Io(err) => write!(f, "cannot resolve path to watch: {err}"),
            WatchError::Notify(err) => write!(f, "cannot register watch: {err}"),
            WatchError::Spawn(err) => write!(f, "cannot spawn watcher thread: {err}"),
        }
    }
}

impl std::error::Error for WatchError {}

/// Disarms the watch on drop: the flag stops the loop (the notify
/// registration is released with it) without waiting for the thread — a sink
/// may drop its own handle (module docs).
#[derive(Debug)]
pub struct WatchHandle {
    shutdown: Arc<AtomicBool>,
}

impl Drop for WatchHandle {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
    }
}

/// Watch `path`, delivering debounced [`WatchEvent`]s for **that path only**
/// to `sink` (design C2's signature).
///
/// The file itself must resolve to a path with a parent directory; whether it
/// exists at registration time is not required (a re-created file at the
/// watched path keeps producing events).
pub fn watch(
    path: &Path,
    sink: impl Fn(WatchEvent) + Send + 'static,
) -> Result<WatchHandle, WatchError> {
    let watched = absolute(path)?;
    let parent = watched.parent().ok_or(WatchError::NoParent)?.to_path_buf();

    let (tx, rx) = channel();
    let mut notifier = notify::recommended_watcher(move |result| {
        // The receiver owns the loop; a closed channel just ends delivery.
        let _ = tx.send(result);
    })
    .map_err(WatchError::Notify)?;
    notifier
        .watch(&parent, RecursiveMode::NonRecursive)
        .map_err(WatchError::Notify)?;

    let shutdown = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&shutdown);
    thread::Builder::new()
        .name("markdownviewer-watcher".to_string())
        .spawn(move || {
            // Holding the notifier keeps the registration alive; dropping it
            // (loop exit, i.e. the handle was dropped) disarms.
            let _notifier = notifier;
            run_loop(rx, watched, sink, flag);
        })
        .map_err(WatchError::Spawn)?;

    Ok(WatchHandle { shutdown })
}

/// The debounce loop: feed matching events into the timer, emit the outcome
/// once the burst goes quiet, exit when the handle's flag is set.
fn run_loop(
    rx: Receiver<notify::Result<Event>>,
    watched: PathBuf,
    sink: impl Fn(WatchEvent),
    shutdown: Arc<AtomicBool>,
) {
    let mut debounce = Debounce::default();
    loop {
        if shutdown.load(Ordering::SeqCst) {
            break;
        }
        let timeout = debounce.deadline().map_or(IDLE_TICK, |deadline| {
            deadline.saturating_duration_since(Instant::now())
        });
        match rx.recv_timeout(timeout) {
            Ok(Ok(event)) => {
                if event_touches(&event, &watched) {
                    // Every event on the path resets the 100 ms timer,
                    // including one that arrives after a previous deadline.
                    debounce.poke(Instant::now());
                }
            }
            Ok(Err(err)) => {
                // Engine outcome that is not success is logged where it
                // happens (AGENTS debugging discipline; no error UI exists
                // for the watch edge — Q-006).
                eprintln!("watcher: notify reported an error: {err}");
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if let Some(deadline) = debounce.deadline() {
            if Instant::now() >= deadline {
                let outcome = if watched.exists() {
                    WatchEvent::Changed
                } else {
                    WatchEvent::Removed
                };
                debounce.fire();
                sink(outcome);
            }
        }
    }
}

/// The pure trailing-debounce state machine (design C2's timer semantics
/// over an injected clock — gate command 4's timing units).
#[derive(Debug, Default)]
struct Debounce {
    /// When the last event on the path arrived; `None` = no burst pending.
    last: Option<Instant>,
}

impl Debounce {
    /// Record an event: it (re)starts the quiet window.
    fn poke(&mut self, now: Instant) {
        self.last = Some(now);
    }

    /// When the pending burst (if any) has been quiet long enough to emit.
    fn deadline(&self) -> Option<Instant> {
        self.last.map(|last| last + DEBOUNCE)
    }

    /// Consume the pending burst (emitted or superseded).
    fn fire(&mut self) {
        self.last = None;
    }
}

/// Whether a notify event names the watched path (any of its paths — a
/// rename carries the old and the new name in one event).
fn event_touches(event: &Event, watched: &Path) -> bool {
    event.paths.iter().any(|path| same_path(path, watched))
}

/// Absolute form of `path` (relative entries resolve against the working
/// directory), with every **directory** on the way resolved through symlinks;
/// the final component stays exactly as named, so the filter never follows
/// the watched file elsewhere (design C2).
///
/// One resolved value feeds BOTH the parent directory registered with notify
/// ([`watch`] derives it from this result) and the path the event filter
/// matches — the three must share one form: the registered root, the filter
/// target and the paths the backend reports. notify's macOS (FSEvents)
/// backend reports the filesystem's REAL paths: it `canonicalize`s the
/// watched root (`fsevent.rs`, `append_path`) and forwards an event only when
/// its path starts with that canonical root (`callback_impl`). An unresolved
/// form can therefore never match — macOS's `/var` is a symlink to
/// `/private/var`, so a `/var/folders/…` watch target compares false against
/// every `/private/var/folders/…` event and all delivery is filtered out
/// before the debounce. On Windows the resolved form carries the verbatim
/// `\\?\` prefix on BOTH sides (registration included), which is why the old
/// one-sided-prefix objection no longer applies; [`same_path`] still strips
/// it. If the directory cannot be resolved (e.g. it does not exist yet), the
/// unresolved absolute form is kept and registration fails with the notify
/// error it always did.
fn absolute(path: &Path) -> Result<PathBuf, WatchError> {
    let absolute = std::path::absolute(path).map_err(WatchError::Io)?;
    let Some(name) = absolute.file_name() else {
        // No file component (a root): there is nothing to re-root.
        return Ok(absolute);
    };
    let name = name.to_os_string();
    let parent = absolute.parent().ok_or(WatchError::NoParent)?.to_path_buf();
    let parent = match parent.canonicalize() {
        Ok(resolved) => resolved,
        Err(err) => {
            // Not fatal on its own: registration below reports the real
            // outcome (the directory is usually simply not there yet).
            eprintln!("watcher: cannot resolve {}: {err}", parent.display());
            parent
        }
    };
    Ok(parent.join(name))
}

/// Path equality for the filter: verbatim prefixes stripped, and on Windows
/// compared case-insensitively (the case of an argv/dialog path is not the
/// case notify reports back).
fn same_path(a: &Path, b: &Path) -> bool {
    let a = strip_verbatim(a);
    let b = strip_verbatim(b);
    // Each platform carries its own whole answer: on Windows the exact
    // comparison falls back to the case-insensitive one (`a == b || …` is the
    // same short-circuit the old early `return true` expressed), everywhere
    // else the exact comparison *is* the answer. Splitting the answer itself,
    // instead of an early return followed by a cfg'd tail, keeps both arms
    // lint-clean — the old shape only linted where the Windows tail vanished
    // (clippy::needless_bool, T-065 F-1).
    #[cfg(windows)]
    {
        a == b
            || a.to_string_lossy()
                .eq_ignore_ascii_case(&b.to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        a == b
    }
}

/// Drop Windows' extended-length prefix so `\\?\C:\x` and `C:\x` compare
/// equal (no-op elsewhere).
fn strip_verbatim(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        return PathBuf::from(rest);
    }
    path.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    // ---------------------------------------------------------------------
    // Debounce timing units (design's split table: "watcher units, timing
    // assertions — one Changed per burst, >= 100 ms after the last event").
    // Synthetic clocks only: deterministic, no filesystem sleeps.
    // ---------------------------------------------------------------------

    #[test]
    fn quiet_window_opens_exactly_100ms_after_the_last_event() {
        let base = Instant::now();
        let mut debounce = Debounce::default();

        debounce.poke(base);
        assert_eq!(debounce.deadline(), Some(base + DEBOUNCE));
        assert_eq!(DEBOUNCE, Duration::from_millis(100));

        // A second event inside the window pushes the deadline out.
        let last = base + Duration::from_millis(60);
        debounce.poke(last);
        assert_eq!(debounce.deadline(), Some(last + DEBOUNCE));
    }

    #[test]
    fn a_burst_coalesces_into_exactly_one_emission() {
        let base = Instant::now();
        let mut debounce = Debounce::default();

        // Three events 40 ms apart: one deadline, one emission.
        for step in [0, 40, 80] {
            debounce.poke(base + Duration::from_millis(step));
        }
        let deadline = base + Duration::from_millis(80) + DEBOUNCE;
        assert_eq!(debounce.deadline(), Some(deadline));

        // Emission consumes the burst: nothing else can fire until a new
        // event starts the next window.
        debounce.fire();
        assert_eq!(debounce.deadline(), None);

        // A late event after the emission starts a *new* window (the
        // write-then-rename straggler case), not a replay of the old one.
        debounce.poke(deadline + Duration::from_millis(5));
        assert_eq!(
            debounce.deadline(),
            Some(deadline + Duration::from_millis(5) + DEBOUNCE)
        );
    }

    #[test]
    fn no_pending_burst_never_emits() {
        let debounce = Debounce::default();
        assert_eq!(debounce.deadline(), None);
        // fire() on an idle debounce is a no-op, never a panic.
        let mut debounce = debounce;
        debounce.fire();
        assert_eq!(debounce.deadline(), None);
    }

    // ---------------------------------------------------------------------
    // Registration errors.
    // ---------------------------------------------------------------------

    #[test]
    fn watch_of_a_missing_directory_is_an_error() {
        let missing = std::env::temp_dir()
            .join("mv-watcher-no-such-dir-xyz")
            .join("ghost.md");
        let result = watch(&missing, |_| {});
        match result {
            Err(WatchError::Notify(_)) => {}
            other => panic!("expected WatchError::Notify, got {other:?}"),
        }
    }

    // ---------------------------------------------------------------------
    // The resolved base (macOS delivery fix, T-088): `absolute` collapses the
    // DIRECTORIES through symlinks — std's canonicalize form — and keeps the
    // leaf as named, because the registered root, the filter target and the
    // backend's reported event paths must all be one form (FSEvents reports
    // real paths; `/var` -> `/private/var` on macOS). The oracle is std's own
    // `canonicalize` of the parent; on Windows that form carries the verbatim
    // `\\?\` prefix, which is what distinguishes the resolved base here from
    // the old raw-absolute one (a real fail-to-pass on Windows).
    // ---------------------------------------------------------------------

    #[test]
    fn absolute_resolves_the_directories_and_keeps_the_leaf_as_named() {
        let doc = TempDoc::new("absolute");
        let resolved = absolute(&doc.file).expect("absolute");
        let expected = std::fs::canonicalize(&doc.dir)
            .expect("canonical temp dir")
            .join("doc.md");
        assert_eq!(
            resolved, expected,
            "the watch base is the canonical parent + the as-named leaf"
        );
        assert_eq!(
            resolved.file_name(),
            Some(std::ffi::OsStr::new("doc.md")),
            "the leaf stays as named (the filter never follows it elsewhere)"
        );
    }

    // ---------------------------------------------------------------------
    // same_path's Windows arm — the T-066 disclosure, pinned by T-073.
    //
    // The cases come from what the fn and its ONLY caller rely on: the fn
    // doc promises "verbatim prefixes stripped, and on Windows compared
    // case-insensitively (the case of an argv/dialog path is not the case
    // notify reports back)", and `event_touches` → `run_loop`'s filter is
    // the consumer — "keeps exactly the events whose paths name the watched
    // file" (must hold for the watched path in whatever form notify reports
    // it, or the debounce is never poked) and "every other entry in the
    // directory is filtered out before the debounce" (must hold for
    // siblings, or another file's write refreshes the wrong doc).
    //
    // The `cfg(windows)` arm does not exist on Linux (bare `a == b` there,
    // where a case-only difference is false), and same_path's platform split
    // is compile-time — no seam exposes the Windows arm elsewhere — so the
    // whole pin is `#[cfg(windows)]`: census Windows +3, Linux +0 (stays
    // 8). Pure after `strip_verbatim` (string manipulation, no filesystem):
    // std::path construction only.
    // ---------------------------------------------------------------------

    #[cfg(windows)]
    #[test]
    fn same_path_on_windows_matches_the_watched_path_recased_or_verbatim() {
        // The argv/dialog form — the value `watch` registered the parent of.
        let watched = PathBuf::from(r"C:\Temp\Notes.md");

        // Identical form: the exact comparison answers first (`a == b ||`).
        let identical = PathBuf::from(r"C:\Temp\Notes.md");
        // notify reporting the same path re-cased — THE arm's promise (fn
        // doc: "the case of an argv/dialog path is not the case notify
        // reports back"): without the fallback this event would be filtered
        // out and the watched file's change never reported.
        let recased = PathBuf::from(r"c:\temp\notes.md");
        // Verbatim form stripped before the comparison (strip_verbatim:
        // `\\?\C:\x` and `C:\x` compare equal), alone and combined with
        // recasing.
        let verbatim = PathBuf::from(r"\\?\C:\Temp\Notes.md");

        assert!(same_path(&watched, &identical), "identical paths match");
        assert!(
            same_path(&watched, &recased),
            "a case-only difference matches on Windows"
        );
        assert!(
            same_path(&watched, &verbatim),
            "the verbatim prefix is stripped"
        );
        assert!(
            same_path(&verbatim, &recased),
            "verbatim prefix and recasing compose"
        );
    }

    #[cfg(windows)]
    #[test]
    fn same_path_on_windows_rejects_entries_differing_by_more_than_case() {
        let watched = PathBuf::from(r"C:\Temp\Notes.md");

        // A sibling in the watched directory — the module docs' "every
        // other entry in the directory is filtered out before the debounce"
        // (pinned end-to-end by events_never_arrive_for_other_paths_in_the_directory).
        let sibling = PathBuf::from(r"C:\Temp\Other.md");
        // The same sibling reported re-cased: case-insensitivity must not
        // leak into accepting a *different* name — rejection survives
        // recasing too (the short-circuit only widens the true side).
        let sibling_recased = PathBuf::from(r"c:\temp\other.md");
        // Different shape, not a case question at all.
        let other_shape = PathBuf::from(r"C:\Temp\Notes.md.bak");

        assert!(
            !same_path(&watched, &sibling),
            "a sibling stays filtered out"
        );
        assert!(
            !same_path(&watched, &sibling_recased),
            "a re-cased sibling stays filtered out"
        );
        assert!(
            !same_path(&watched, &other_shape),
            "a differently named file stays filtered out"
        );
    }

    #[cfg(windows)]
    #[test]
    fn same_path_on_windows_answers_true_for_any_case_only_difference() {
        // Pinned AS THE DOCUMENTED SEMANTICS, not as an ideal: the arm
        // falls back to `eq_ignore_ascii_case`, so it cannot distinguish a
        // case-only difference of ONE path from a case-only difference of
        // TWO — a pair differing only in case compares true even if a
        // case-sensitive volume held both as distinct entries. That IS the
        // semantics: the filter only ever separates "the watched path" from
        // "everything else", everything else differs by more than case on
        // default Windows (case folds there, so case-only variants are not
        // distinct entries), and the exact-case alternative silently drops
        // notify's re-cased events — the bug this arm exists to fix.
        let a = PathBuf::from(r"C:\Temp\Report.md");
        let b = PathBuf::from(r"c:\temp\report.md");

        assert!(
            same_path(&a, &b),
            "a case-only difference is the same path on Windows, by design"
        );
    }

    // ---------------------------------------------------------------------
    // Real-filesystem behaviour (wiring over notify). Generous windows; the
    // tight contracts (burst coalescing, window length) are the units above.
    // ---------------------------------------------------------------------

    struct TempDoc {
        dir: PathBuf,
        file: PathBuf,
    }

    impl TempDoc {
        fn new(tag: &str) -> Self {
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let dir = std::env::temp_dir().join(format!(
                "mv-watcher-{tag}-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::SeqCst)
            ));
            fs::create_dir_all(&dir).expect("temp test dir");
            let file = dir.join("doc.md");
            fs::write(&file, "# one\n").expect("temp test file");
            TempDoc { dir, file }
        }
    }

    impl Drop for TempDoc {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    #[derive(Default)]
    struct Recorder {
        events: Mutex<Vec<(WatchEvent, Instant)>>,
    }

    impl Recorder {
        fn push(&self, event: WatchEvent) {
            self.events
                .lock()
                .expect("recorder lock")
                .push((event, Instant::now()));
        }
        fn snapshot(&self) -> Vec<(WatchEvent, Instant)> {
            self.events.lock().expect("recorder lock").clone()
        }
        /// Discard everything recorded so far (T-091, the setup-race class).
        /// On macOS's FSEvents `SinceNow` stream TempDoc's own PRE-REGISTRATION
        /// setup write can surface as a debounced `Changed` AFTER registration
        /// (its async journal commit lands in the stream's range; Windows'
        /// ReadDirectoryChangesW structurally cannot deliver events from
        /// before the watch existed). An event pushed before the measured
        /// phase belongs to BEFORE-experiment time — the measured phase must
        /// see ONLY post-experiment events, so setup-time events are drained
        /// at the setup/measure boundary instead of being counted as measured
        /// results.
        fn drain(&self) {
            self.events.lock().expect("recorder lock").clear();
        }
    }

    fn wait_for<F: Fn(&[(WatchEvent, Instant)]) -> bool>(
        recorder: &Recorder,
        predicate: F,
        within: Duration,
    ) -> Option<Vec<(WatchEvent, Instant)>> {
        let deadline = Instant::now() + within;
        loop {
            let seen = recorder.snapshot();
            if predicate(&seen) {
                return Some(seen);
            }
            if Instant::now() >= deadline {
                return None;
            }
            thread::sleep(Duration::from_millis(25));
        }
    }

    #[test]
    fn modification_arrives_as_a_changed_event_after_the_debounce() {
        let doc = TempDoc::new("changed");
        let recorder = Arc::new(Recorder::default());
        let sink_recorder = Arc::clone(&recorder);
        let handle = watch(&doc.file, move |event| sink_recorder.push(event)).expect("register");
        thread::sleep(Duration::from_millis(200)); // let registration settle

        // T-091 — the setup-race class: FSEvents' `SinceNow` stream can
        // deliver TempDoc's own PRE-REGISTRATION setup write as a `Changed`
        // AFTER registration (its async journal commit gets an in-range id;
        // Windows' ReadDirectoryChangesW structurally cannot deliver events
        // from before the watch existed). Give any such stale setup burst the
        // settle + straggler window to surface — delivery ~≤100 ms after the
        // stream starts (T-089's measured bound) + the 100 ms debounce — then
        // DRAIN: the setup write belongs to BEFORE-experiment time, so the
        // measured phase below sees ONLY the events our writes cause.
        thread::sleep(Duration::from_millis(200)); // let a stale setup burst surface
        recorder.drain();

        let written_at = Instant::now();
        fs::write(&doc.file, "# two\n").expect("write");
        fs::write(&doc.file, "# two, again\n").expect("write");

        let seen = wait_for(
            &recorder,
            |events| {
                events
                    .iter()
                    .any(|(event, _)| *event == WatchEvent::Changed)
            },
            Duration::from_secs(3),
        )
        .expect("a Changed event must arrive");

        // >= ~DEBOUNCE after the LAST write: the trailing timer, not the
        // first event, decides (timing assertion, generous margin for the
        // delivery hop).
        let (_, changed_at) = seen
            .iter()
            .find(|(event, _)| *event == WatchEvent::Changed)
            .expect("Changed");
        assert!(
            *changed_at >= written_at + Duration::from_millis(90),
            "Changed arrived {:?} after the write — the 100 ms trailing window was not observed",
            changed_at.duration_since(written_at)
        );

        drop(handle);
    }

    #[test]
    fn removal_past_the_quiet_period_reports_removed() {
        let doc = TempDoc::new("removed");
        let recorder = Arc::new(Recorder::default());
        let sink_recorder = Arc::clone(&recorder);
        let handle = watch(&doc.file, move |event| sink_recorder.push(event)).expect("register");
        thread::sleep(Duration::from_millis(200));

        let removed_at = Instant::now();
        fs::remove_file(&doc.file).expect("delete");

        // Fail-to-pass core: sustained absence must yield `Removed` (design
        // C2: "a file that stays gone past the quiet period yields `Removed`").
        wait_for(
            &recorder,
            |events| {
                events
                    .iter()
                    .any(|(event, _)| *event == WatchEvent::Removed)
            },
            Duration::from_secs(3),
        )
        .expect("a Removed event must arrive");

        // Re-keyed to design C2's EXACT promise (T-089): the old
        // `seen.len() == 1` demanded exactly-one-event-TOTAL for the removal,
        // which no design row promises. What the design pins is:
        // "one `Changed` per burst, ≥ 100 ms after the last event; re-arm keeps
        // the same path; `Removed` only after sustained absence" (split-table
        // row) — and the outcome is decided by the path's EXISTENCE at the
        // quiet deadline ("present ⇒ `Changed`, still gone ⇒ `Removed`"). So an
        // event whose quiet window closes while the file is still present is a
        // legitimate `Changed`: macOS FSEvents can surface a pre-removal event
        // during the settle window (its async journal may commit the TempDoc
        // write after the stream starts — notify-8.2.2 `fsevent.rs`,
        // `since_when: kFSEventStreamEventIdSinceNow`), while Windows'
        // ReadDirectoryChangesW cannot deliver events from before the watch
        // existed. Platform normalization: a pre-removal `Changed` is allowed
        // BEFORE the first `Removed`, never after it.
        thread::sleep(Duration::from_millis(600)); // let stragglers surface
        let seen = recorder.snapshot();

        let removed_positions: Vec<usize> = seen
            .iter()
            .enumerate()
            .filter(|(_, (event, _))| *event == WatchEvent::Removed)
            .map(|(index, _)| index)
            .collect();
        assert_eq!(
            removed_positions.len(),
            1,
            "sustained absence reports Removed once: {seen:?}"
        );
        let first_removed = removed_positions[0];

        // One deletion, decided by existence: every emission after the file is
        // gone sees it absent, so a `Changed` may only ever be decided while
        // the path is present — a `Changed` FOLLOWING the removal's `Removed`
        // is a contract violation (the existence check pointing at the wrong
        // path form would show up here).
        for (index, (event, _)) in seen.iter().enumerate() {
            if *event == WatchEvent::Changed {
                assert!(
                    index < first_removed,
                    "`Changed` decided after the removal — the quiet-deadline \
                     existence check is broken: {seen:?}"
                );
            }
        }

        // "`Removed` only after sustained absence": the quiet window must
        // elapse after the delete before `Removed` fires.
        let removed_at_event = seen[first_removed].1;
        assert!(
            removed_at_event >= removed_at + Duration::from_millis(90),
            "Removed arrived {:?} after the delete — the quiet period was not observed",
            removed_at_event.duration_since(removed_at)
        );

        drop(handle);
    }

    #[test]
    fn events_never_arrive_for_other_paths_in_the_directory() {
        let doc = TempDoc::new("discipline");
        let recorder = Arc::new(Recorder::default());
        let sink_recorder = Arc::clone(&recorder);
        let handle = watch(&doc.file, move |event| sink_recorder.push(event)).expect("register");
        thread::sleep(Duration::from_millis(200));

        // T-091 — the setup-race class (same as
        // modification_arrives_as_a_changed_event_after_the_debounce): a
        // stale setup `Changed` from the settle window would make the
        // recorder NON-empty below and fail the emptiness pin over a
        // PRE-experiment event. Settle + straggler window (delivery ~≤100 ms
        // after the stream starts + the 100 ms debounce), then DRAIN — what
        // follows is pinned on the sibling write alone.
        thread::sleep(Duration::from_millis(200)); // let a stale setup burst surface
        recorder.drain();

        // A sibling file changes; the watched file does not.
        fs::write(doc.dir.join("other.md"), "# sibling\n").expect("sibling write");

        thread::sleep(Duration::from_millis(600));
        assert!(
            recorder.snapshot().is_empty(),
            "events for other paths must be filtered before the debounce: {:?}",
            recorder.snapshot()
        );

        drop(handle);
    }

    #[test]
    fn dropping_the_handle_disarms_and_a_sink_may_drop_its_own_handle() {
        let doc = TempDoc::new("drop");
        let recorder = Arc::new(Recorder::default());
        let sink_recorder = Arc::clone(&recorder);
        // The shell's pattern: on each event it re-runs the open pipeline,
        // which can replace the state and drop the previous handle *from the
        // watcher's own thread*. A joining drop would deadlock here.
        let slot: Arc<Mutex<Option<WatchHandle>>> = Arc::new(Mutex::new(None));
        let sink_slot = Arc::clone(&slot);
        let handle = watch(&doc.file, move |event| {
            sink_recorder.push(event);
            // Drop our own handle from inside the sink — must not deadlock.
            drop(sink_slot.lock().expect("slot lock").take());
        })
        .expect("register");
        *slot.lock().expect("slot lock") = Some(handle);
        thread::sleep(Duration::from_millis(200));

        fs::write(&doc.file, "# changed\n").expect("write");
        let first = wait_for(
            &recorder,
            |events| !events.is_empty(),
            Duration::from_secs(3),
        )
        .expect("the first event arrives before the sink drops the handle");

        // After the in-sink drop: nothing further, ever (disarmed).
        thread::sleep(Duration::from_millis(600));
        fs::write(&doc.file, "# changed again\n").expect("write");
        thread::sleep(Duration::from_millis(600));
        let after = recorder.snapshot();
        assert_eq!(
            after.len(),
            first.len(),
            "a dropped handle must not deliver more events: {after:?}"
        );
        assert!(
            slot.lock().expect("slot lock").is_none(),
            "the sink dropped the handle"
        );
    }
}
