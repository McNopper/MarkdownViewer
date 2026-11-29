//! `LaunchDecision` - the one argv intake for BOTH launch routes (design C3,
//! W1/W2/W5; FR-011), extended by **O38** (command-line open: `MarkdownViewer
//! foo.md` must open that file) and **O39** (OS-typical command signatures:
//! `--help` / `--version` end the process like any other program's, and a
//! typoed switch must NOT open the GUI).
//!
//! The intake is pure and headlessly unit-tested below: [`decide`] reads an
//! argv into a [`LaunchDecision`] (no I/O, no working directory, no exit),
//! [`resolve`] folds a relative path onto the directory that belongs to the
//! launching process, [`select_document`] applies FR-002's single-document
//! rule, and [`text_command`] writes the text-side answers through
//! stdout/stderr sinks with their exit codes. The window itself, the
//! single-instance focus and the `run_open` thread stay `main.rs`'s glue -
//! arg handling is shell-side: no crossing message, no capability (the
//! five-message contract is untouched by construction).

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The deliverable's name as Cargo.toml declares it (`[[bin]] name`,
/// FR-009) - the usage and error lines spell it exactly so.
const PROGRAM: &str = "MarkdownViewer";

/// O39's exit code for a usage failure: **2** - the CLI-typical "the
/// command line itself is wrong" code (0 is success, 1 a generic runtime
/// failure), so a typo is measurably distinguishable from a normal launch in
/// the owner-run leg.
pub const EXIT_USAGE: i32 = 2;

/// O39's PURE decision over one argv - no I/O, no cwd, no window:
///
/// - [`LaunchDecision::Help`] / [`LaunchDecision::Version`] - recognized
///   switches, answered by [`text_command`] on stdout with exit 0;
/// - [`LaunchDecision::Open`] - no switch anywhere; the file arguments in
///   command-line order (empty = the plain window, W1 step 2 / PERF-003's
///   oracle);
/// - [`LaunchDecision::UsageError`] - an unrecognized switch; stderr + exit
///   [`EXIT_USAGE`], never a window.
///
/// Precedence is positional: the FIRST switch token decides (`foo.md
/// --bogus` is a usage error - a typo must not open the GUI - and
/// `--help --bogus` still prints help, as a help request that arrives first
/// wins).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchDecision {
    /// `--help`, `-h`, `-?`, `/?`, `/help`, `?` - usage on stdout, exit 0.
    Help,
    /// `--version`, `-v` - one version line on stdout, exit 0.
    Version,
    /// No switch: the positional file arguments, in command-line order.
    Open(Vec<PathBuf>),
    /// An unrecognized switch - one line on stderr plus a usage hint, exit
    /// [`EXIT_USAGE`]; the window never opens.
    UsageError { argument: String },
}

/// The help signatures (O39: `--help` / `-h` / `?` plus the Windows-typical
/// `-?` / `/?` / `/help` forms), matched case-insensitively like a Windows
/// switch.
const HELP_SWITCHES: [&str; 5] = ["--help", "-h", "-?", "/?", "/help"];
/// The version signatures (O39: `--version` / `-v`).
const VERSION_SWITCHES: [&str; 2] = ["--version", "-v"];

/// O39's usage text - written verbatim to stdout for [`LaunchDecision::Help`]
/// (the tail of it doubles as the hint line on the [`UsageError`] path).
const USAGE: &str = "\
Usage: MarkdownViewer [file.md]
       MarkdownViewer --help
       MarkdownViewer --version

With a file argument, that document opens in the window (one document at a
time: the first file argument wins, and a relative path resolves against the
launch's working directory). With no argument, an empty window opens.

Switches:
  -h, --help, /?  show this help and exit
  -v, --version   show the version and exit
";

/// Parse an intake route into a [`LaunchDecision`].
///
/// Both routes feed this same function (design C3, unchanged): `std::env::
/// args_os()` at cold start, and the single-instance plugin's forwarded
/// `Vec<String>` on the warm leg - the plugin documents its callback
/// arguments as "as collected by `std::env::args_os`, so the first element is
/// the executable path" (tauri-plugin-single-instance, lib.rs:41-43) and
/// sends its working directory alongside (lib.rs:43-44; windows.rs:122-125
/// reads `std::env::current_dir()` of the forwarding process). Element 0 is
/// therefore skipped and never a user argument.
///
/// O39 supersedes v1's "no flag grammar" pin: a switch-shaped token is
/// classified (help/version/unknown), everything else stays an `OsString`
/// file argument carried byte-for-byte - no UTF-8 round trip could mangle a
/// path before `run_open` sees it.
pub fn decide<I, S>(args: I) -> LaunchDecision
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let mut args = args.into_iter();
    // Element 0 = program name (never a user argument).
    let _program = args.next();
    let mut paths = Vec::new();
    for argument in args {
        let argument = argument.into();
        match classify(&argument.to_string_lossy()) {
            // The first switch decides - the window question is settled here.
            Some(decision) => return decision,
            // A file argument: keep the ORIGINAL bytes, not the lossy view.
            None => paths.push(PathBuf::from(argument)),
        }
    }
    LaunchDecision::Open(paths)
}

/// One token's verdict: `None` = a file argument (kept, `OsString` intact);
/// `Some` = a switch. The bare `?` token is the OS-typical help form
/// (`cmd`'s `/?` without the slash). Called on the lossy view only - a path
/// whose bytes happen to start with `-` is a switch by shape, which is what
/// every shell on this OS concludes too.
fn classify(token: &str) -> Option<LaunchDecision> {
    if token == "?" {
        return Some(LaunchDecision::Help);
    }
    if !looks_like_switch(token) {
        return None;
    }
    if HELP_SWITCHES
        .iter()
        .any(|known| token.eq_ignore_ascii_case(known))
    {
        return Some(LaunchDecision::Help);
    }
    if VERSION_SWITCHES
        .iter()
        .any(|known| token.eq_ignore_ascii_case(known))
    {
        return Some(LaunchDecision::Version);
    }
    Some(LaunchDecision::UsageError {
        argument: token.to_string(),
    })
}

/// O39's switch shape: a token beginning with `-`, or (Windows-typical) a
/// single-segment `/`-switch that cannot be a path - `/bogus` is a switch
/// while `/docs/foo.md`, `C:/notes/foo.md` and `\notes\foo.md` stay file
/// arguments. The honest limit: an extensionless single-segment ROOT path
/// (`/README` on Linux) reads as a switch; association launches and real
/// command lines hand over full paths (`"%1"`, `C:\...`), never that shape.
fn looks_like_switch(token: &str) -> bool {
    if token.starts_with('-') {
        return true;
    }
    match token.strip_prefix('/') {
        Some(rest) => !rest.contains('/') && !rest.contains('\\') && !rest.contains('.'),
        None => false,
    }
}

/// O39's exit mapping and WHERE each text-side answer is written: help and
/// version go to `out` (stdout) and end the process with 0; a usage error
/// goes to `err` (stderr) and ends it with [`EXIT_USAGE`]; an
/// [`LaunchDecision::Open`] writes nothing and returns `None` - the window
/// continues. Both sinks are flushed here because `std::process::exit` runs
/// no destructor afterwards (the writes themselves are best-effort: a closed
/// pipe must not panic).
pub fn text_command(
    decision: &LaunchDecision,
    out: &mut impl Write,
    err: &mut impl Write,
) -> Option<i32> {
    let exit = match decision {
        LaunchDecision::Help => {
            let _ = write!(out, "{USAGE}");
            Some(0)
        }
        LaunchDecision::Version => {
            let _ = writeln!(out, "{PROGRAM} {}", env!("CARGO_PKG_VERSION"));
            Some(0)
        }
        LaunchDecision::UsageError { argument } => {
            let _ = writeln!(err, "{PROGRAM}: unknown switch '{argument}'");
            let _ = writeln!(err, "Try '{PROGRAM} --help' for usage.");
            Some(EXIT_USAGE)
        }
        LaunchDecision::Open(_) => None,
    };
    if let Err(error) = out.flush() {
        eprintln!("shell: cannot flush stdout: {error}");
    }
    if let Err(error) = err.flush() {
        eprintln!("shell: cannot flush stderr: {error}");
    }
    exit
}

/// O38's resolution unit: a launch path is resolved ONCE, against `cwd` - the
/// working directory of the process that LAUNCHED this one: `current_dir()`
/// on the cold leg (main.rs calls it at startup) and the single-instance
/// plugin's forwarded working directory on the warm leg (the SECOND
/// process's directory - `tauri_plugin_single_instance` sends
/// `std::env::current_dir()` of the forwarding process, windows.rs:122-125).
/// An already absolute path (the association verb's `"%1"`) passes through
/// unchanged. An EMPTY `cwd` (the logged fallback when no directory could be
/// read) leaves a relative path relative - std resolves it against the
/// process's own directory at read time, the pre-O38 behaviour kept only as
/// that logged degradation.
pub fn resolve(path: PathBuf, cwd: &Path) -> PathBuf {
    if path.is_absolute() {
        path
    } else {
        cwd.join(path)
    }
}

/// FR-002's single-document rule applied to argv ("documents never stack, so
/// exactly one document (or the empty view) is on screen at a time"): the
/// FIRST file argument becomes the document; any further file arguments are
/// NAMED on `err` and dropped - never silently, which is how v1 behaved
/// (`LaunchArgs` took the first and ignored the rest without a word).
/// `None` = no file argument at all: the plain window, nothing to open.
pub fn select_document(paths: Vec<PathBuf>, err: &mut impl Write) -> Option<PathBuf> {
    let mut paths = paths.into_iter();
    let first = paths.next()?;
    let ignored: Vec<String> = paths.map(|path| path.display().to_string()).collect();
    if !ignored.is_empty() {
        let _ = writeln!(
            err,
            "{PROGRAM}: ignoring additional file arguments: {}",
            ignored.join(", ")
        );
    }
    Some(first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::io;

    const EXE: &str = "MarkdownViewer.exe";

    // ------------------------------------------------------------------
    // decide - O39's decision function, each signature pinned.
    // ------------------------------------------------------------------

    #[test]
    fn no_file_argument_decides_the_plain_window() {
        // W1 step 2 / PERF-003: parse(env::args_os()) with no file argument
        // => no path, no file work, no watcher - the empty window is
        // UNCHANGED by O38/O39.
        assert_eq!(decide([EXE]), LaunchDecision::Open(Vec::new()));
        // Defensive: a route that somehow carries nothing at all still parses.
        assert_eq!(
            decide(Vec::<String>::new()),
            LaunchDecision::Open(Vec::new())
        );
    }

    #[test]
    fn the_program_name_is_never_a_file_argument() {
        // Element 0 is skipped even when it looks like a switch.
        assert_eq!(
            decide(["--not-our-argument"]),
            LaunchDecision::Open(Vec::new())
        );
    }

    #[test]
    fn a_single_file_argument_decides_open() {
        assert_eq!(
            decide([EXE, "foo.md"]),
            LaunchDecision::Open(vec![PathBuf::from("foo.md")]),
        );
    }

    #[test]
    fn every_file_argument_is_carried_in_order() {
        // decide hands the RAW list on; FR-002's first-wins policy is applied
        // by select_document, pinned below.
        assert_eq!(
            decide([EXE, "a.md", "b.md", "c.md"]),
            LaunchDecision::Open(vec![
                PathBuf::from("a.md"),
                PathBuf::from("b.md"),
                PathBuf::from("c.md"),
            ]),
        );
    }

    #[test]
    fn each_help_signature_decides_help() {
        // O39: --help, -h, ? (plus the Windows-typical -?, /?, /help).
        for signature in ["--help", "-h", "?", "-?", "/?", "/help"] {
            assert_eq!(
                decide([EXE, signature]),
                LaunchDecision::Help,
                "help signature {signature:?}",
            );
        }
    }

    #[test]
    fn each_version_signature_decides_version() {
        for signature in ["--version", "-v"] {
            assert_eq!(
                decide([EXE, signature]),
                LaunchDecision::Version,
                "version signature {signature:?}",
            );
        }
    }

    #[test]
    fn switch_matching_is_case_insensitive() {
        assert_eq!(decide([EXE, "--HELP"]), LaunchDecision::Help);
        assert_eq!(decide([EXE, "-V"]), LaunchDecision::Version);
    }

    #[test]
    fn an_unknown_long_switch_is_a_usage_error_naming_it() {
        assert_eq!(
            decide([EXE, "--bogus"]),
            LaunchDecision::UsageError {
                argument: "--bogus".to_string(),
            },
        );
    }

    #[test]
    fn an_unknown_slash_switch_is_a_usage_error_naming_it() {
        assert_eq!(
            decide([EXE, "/bogus"]),
            LaunchDecision::UsageError {
                argument: "/bogus".to_string(),
            },
        );
    }

    #[test]
    fn a_file_argument_does_not_save_a_typo_after_it() {
        // "A typo must NOT open the GUI" - the window question is decided by
        // the FIRST switch, even behind a file argument.
        assert_eq!(
            decide([EXE, "foo.md", "--bogus"]),
            LaunchDecision::UsageError {
                argument: "--bogus".to_string(),
            },
        );
    }

    #[test]
    fn the_first_switch_wins() {
        // Precedence contract (documented on LaunchDecision): positional.
        assert_eq!(decide([EXE, "--help", "--bogus"]), LaunchDecision::Help);
        assert_eq!(
            decide([EXE, "--bogus", "--help"]),
            LaunchDecision::UsageError {
                argument: "--bogus".to_string(),
            },
        );
    }

    #[test]
    fn path_shaped_slash_arguments_stay_file_arguments() {
        // The /-switch heuristic must not eat a rooted path.
        assert_eq!(
            decide([EXE, "/docs/foo.md"]),
            LaunchDecision::Open(vec![PathBuf::from("/docs/foo.md")]),
        );
        assert_eq!(
            decide([EXE, ".\\foo.md"]),
            LaunchDecision::Open(vec![PathBuf::from(".\\foo.md")]),
        );
    }

    /// OsString-safety (design split table), carried over from v1's
    /// `non_utf8_arguments_survive_osstring_end_to_end`: a non-UTF-8 argument
    /// must survive without any UTF-8 conversion (a lossy round trip would
    /// mangle the path before `open_path` ever sees it) - classification runs
    /// on the lossy VIEW, the path keeps its original bytes.
    #[cfg(windows)]
    #[test]
    fn non_utf8_arguments_survive_osstring_end_to_end() {
        use std::os::windows::ffi::OsStringExt;

        // A lone surrogate (0xD800) makes the wide string invalid UTF-16, so
        // any lossy conversion would replace it with U+FFFD.
        let wide: Vec<u16> = vec![0x0064, 0x006F, 0x0063, 0xD800, 0x002E, 0x006D, 0x0064];
        let raw = std::ffi::OsString::from_wide(&wide);
        assert!(
            raw.to_string_lossy().contains('\u{FFFD}'),
            "the fixture must really be invalid UTF-16",
        );

        assert_eq!(
            decide([OsString::from(EXE), raw.clone()]),
            LaunchDecision::Open(vec![PathBuf::from(raw)]),
            "the path must be carried byte-for-byte, never through UTF-8",
        );
    }

    // ------------------------------------------------------------------
    // text_command - O39's exit mapping and stdout/stderr routing.
    // ------------------------------------------------------------------

    #[test]
    fn help_writes_the_usage_to_stdout_and_exits_zero() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let exit = text_command(&LaunchDecision::Help, &mut out, &mut err);
        assert_eq!(exit, Some(0), "help exits 0");
        let out = String::from_utf8(out).expect("usage is ASCII");
        assert!(
            out.starts_with("Usage: MarkdownViewer"),
            "usage header: {out}"
        );
        assert!(out.contains("--version"), "usage names every switch: {out}");
        assert!(err.is_empty(), "help never touches stderr");
    }

    #[test]
    fn version_writes_one_line_to_stdout_and_exits_zero() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let exit = text_command(&LaunchDecision::Version, &mut out, &mut err);
        assert_eq!(exit, Some(0), "version exits 0");
        assert_eq!(
            String::from_utf8(out).expect("version line is ASCII"),
            format!("{PROGRAM} {}\n", env!("CARGO_PKG_VERSION")),
        );
        assert!(err.is_empty(), "version never touches stderr");
    }

    #[test]
    fn a_usage_error_names_the_switch_on_stderr_only_and_exits_two() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let exit = text_command(
            &LaunchDecision::UsageError {
                argument: "--bogus".to_string(),
            },
            &mut out,
            &mut err,
        );
        assert_eq!(exit, Some(EXIT_USAGE), "a typo is a NON-zero exit");
        assert_eq!(exit, Some(2));
        assert!(out.is_empty(), "a usage error never writes to stdout");
        let err = String::from_utf8(err).expect("the error lines are ASCII");
        assert!(
            err.contains("unknown switch '--bogus'") && err.contains("--help"),
            "stderr carries the one-liner AND the usage hint: {err}",
        );
    }

    #[test]
    fn open_writes_nothing_and_lets_the_window_continue() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        assert_eq!(
            text_command(&LaunchDecision::Open(Vec::new()), &mut out, &mut err),
            None,
            "no text command - the GUI path continues",
        );
        assert_eq!(
            text_command(
                &LaunchDecision::Open(vec![PathBuf::from("foo.md")]),
                &mut out,
                &mut err
            ),
            None,
        );
        assert!(out.is_empty() && err.is_empty());
    }

    /// The exit path runs `std::process::exit`, which flushes nothing - so
    /// the text side flushes before returning. Pinned with a probe sink.
    #[test]
    fn the_text_side_flushes_before_the_process_exits() {
        struct FlushProbe {
            flushed: Cell<bool>,
        }
        impl Write for FlushProbe {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                self.flushed.set(true);
                Ok(())
            }
        }
        let mut sink = FlushProbe {
            flushed: Cell::new(false),
        };
        assert_eq!(
            text_command(&LaunchDecision::Help, &mut sink, &mut io::sink()),
            Some(0),
        );
        assert!(sink.flushed.get(), "stdout was flushed before exit");
    }

    // ------------------------------------------------------------------
    // resolve - O38's resolution unit (relative -> the launching directory).
    // ------------------------------------------------------------------

    #[test]
    fn a_relative_launch_path_resolves_against_the_launching_directory() {
        let cwd = Path::new("/base/dir");
        let resolved = resolve(PathBuf::from("foo.md"), cwd);
        assert!(
            resolved.starts_with(cwd) && resolved.ends_with("foo.md"),
            "foo.md must land under the launching directory, got {}",
            resolved.display(),
        );
        // The owner's terminal form with an explicit ./ stays relative INPUT.
        let resolved = resolve(PathBuf::from("./sub/foo.md"), cwd);
        assert!(resolved.starts_with(cwd) && resolved.ends_with("foo.md"));
    }

    #[cfg(windows)]
    #[test]
    fn an_absolute_launch_path_is_carried_unchanged() {
        // The association verb's "%1" form.
        let absolute = PathBuf::from(r"C:\notes\foo.md");
        assert_eq!(
            resolve(absolute.clone(), Path::new(r"D:\elsewhere")),
            absolute,
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn an_absolute_launch_path_is_carried_unchanged() {
        let absolute = PathBuf::from("/notes/foo.md");
        assert_eq!(resolve(absolute.clone(), Path::new("/elsewhere")), absolute);
    }

    #[test]
    fn an_unreadable_working_directory_leaves_the_path_relative() {
        // The logged degradation (launch::resolve's doc): cwd "" -> the path
        // is exactly what std would resolve at read time anyway.
        assert_eq!(
            resolve(PathBuf::from("foo.md"), Path::new("")),
            PathBuf::from("foo.md"),
        );
    }

    // ------------------------------------------------------------------
    // select_document - FR-002's multi-arg policy (first wins, extras
    // warned to stderr).
    // ------------------------------------------------------------------

    #[test]
    fn the_first_file_argument_wins_and_the_extras_are_named_on_stderr() {
        let mut err = Vec::new();
        let chosen = select_document(
            vec![
                PathBuf::from("a.md"),
                PathBuf::from("b.md"),
                PathBuf::from("c.md"),
            ],
            &mut err,
        );
        assert_eq!(chosen, Some(PathBuf::from("a.md")));
        let err = String::from_utf8(err).expect("the warning is ASCII");
        assert!(
            err.contains("b.md") && err.contains("c.md"),
            "extras named: {err}"
        );
        assert!(
            err.contains("ignoring"),
            "the warning says what happened: {err}"
        );
    }

    #[test]
    fn a_single_file_argument_produces_no_warning() {
        let mut err = Vec::new();
        assert_eq!(
            select_document(vec![PathBuf::from("foo.md")], &mut err),
            Some(PathBuf::from("foo.md")),
        );
        assert!(err.is_empty());
    }

    #[test]
    fn no_file_argument_is_no_document() {
        let mut err = Vec::new();
        assert_eq!(select_document(Vec::new(), &mut err), None);
        assert!(err.is_empty());
    }

    // ------------------------------------------------------------------
    // The warm-leg seam (AC1c/AC2): the plugin's EXACT forwarded payload -
    // argv with element 0 = program name, plus the forwarding process's
    // working directory - run through the same three intake units. The
    // AppHandle half (focus + spawning run_open) needs a live window and is
    // the owner-run leg; everything decision-shaped is pinned HERE.
    // ------------------------------------------------------------------

    #[test]
    fn the_warm_leg_resolves_a_relative_forward_against_the_second_instances_cwd() {
        // tauri-plugin-single-instance delivers `Vec<String>` argv (lossy
        // Unicode, lib.rs:43-44) and the SECOND process's cwd string
        // (windows.rs:122-125) - bar.md came from another directory, and must
        // resolve THERE, not against the running instance's own directory.
        let decision = decide([EXE, "bar.md"]);
        let LaunchDecision::Open(paths) = decision else {
            panic!("a file argument is an open decision");
        };
        let chosen = select_document(paths, &mut Vec::new()).expect("one path");
        let resolved = resolve(chosen, Path::new("D:/other/dir"));
        assert!(
            resolved.starts_with("D:/other/dir") && resolved.ends_with("bar.md"),
            "the forward resolves against the SECOND instance's directory, got {}",
            resolved.display(),
        );
        assert_ne!(resolved, PathBuf::from("bar.md"), "never left bare");
    }

    #[cfg(windows)]
    #[test]
    fn the_warm_leg_carries_the_associations_absolute_path_unchanged() {
        // FR-011/AC-016 with the app already running: "%1" arrives absolute
        // and reaches the same pipeline untouched.
        let decision = decide([EXE, r"C:\notes\bar.md"]);
        let LaunchDecision::Open(paths) = decision else {
            panic!("a file argument is an open decision");
        };
        let chosen = select_document(paths, &mut Vec::new()).expect("one path");
        assert_eq!(
            resolve(chosen, Path::new(r"D:\other\dir")),
            PathBuf::from(r"C:\notes\bar.md"),
        );
    }
}
