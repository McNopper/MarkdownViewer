//! `LaunchArgs` — the path-launch argument (design C3, W1/W2/W5; FR-011).

use std::ffi::OsString;
use std::path::PathBuf;

/// What a launch carries: the first positional argument only — no flag
/// grammar in v1, no extension filter (architecture: "No flags are
/// consumed"; a filter would invent a rejection path, Q-006).
///
/// Invariant (design *Data structures*): `path` is the first argument only,
/// `None` for zero arguments, parse never panics, `OsString` end to end.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LaunchArgs {
    pub path: Option<PathBuf>,
}

impl LaunchArgs {
    /// Parse an intake route into [`LaunchArgs`].
    ///
    /// Both routes carry the program name as element 0 and feed this same
    /// function (design C3): `std::env::args_os()` at cold start, and the
    /// single-instance plugin's forwarded `Vec<String>` on the warm leg —
    /// the plugin documents its callback arguments as "as collected by
    /// `std::env::args_os`, so the first element is the executable path"
    /// (tauri-plugin-single-instance, read at this ticket). Element 0 is
    /// therefore skipped, and the next element is the file path; with no
    /// element left the viewer starts empty (W1 step 2, PERF-003's oracle).
    pub fn parse<I, S>(args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        let mut args = args.into_iter();
        // Element 0 = program name (never a user argument).
        let _program = args.next();
        LaunchArgs {
            path: args.next().map(|argument| PathBuf::from(argument.into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM: &str = "MarkdownViewer.exe";

    #[test]
    fn zero_arguments_yields_the_empty_viewer() {
        // W1 step 2: parse(env::args_os()) with no file argument => no path,
        // no file work, no watcher.
        assert_eq!(LaunchArgs::parse([PROGRAM]).path, None);
        // Defensive: a route that somehow carries nothing at all also parses.
        assert_eq!(LaunchArgs::parse(Vec::<String>::new()).path, None);
    }

    #[test]
    fn the_first_argument_wins_and_the_rest_are_ignored() {
        let args = LaunchArgs::parse([PROGRAM, "first.md", "second.md"]);
        assert_eq!(args.path, Some(PathBuf::from("first.md")));
    }

    #[test]
    fn there_is_no_flag_grammar() {
        // Architecture: "No flags are consumed" — a leading-dash argument is
        // taken as the path, not parsed as a flag, and never rejected here.
        let args = LaunchArgs::parse([PROGRAM, "--verbose"]);
        assert_eq!(args.path, Some(PathBuf::from("--verbose")));
    }

    /// OsString-safety (design split table): a non-UTF-8 argument must
    /// survive without any UTF-8 conversion (a lossy round trip would mangle
    /// the path before `open_path` ever sees it).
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

        let args = LaunchArgs::parse([OsString::from(PROGRAM), raw.clone()]);
        assert_eq!(
            args.path,
            Some(PathBuf::from(raw)),
            "the path must be carried byte-for-byte, never through UTF-8",
        );
    }
}
