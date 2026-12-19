//! `open_path`, `drop_intake` and `to_payload` — the shell's single open
//! pipeline, the FR-015 drop's acceptance gate ahead of it, and DS-001's
//! conversion (design C3; architecture: "there is exactly one open pipeline",
//! shared by argv intake, the File→Open dialog, the single-instance forward,
//! the watcher's re-read and the drop — which is what lets FR-001, FR-002,
//! FR-011 and FR-015 land on identical behavior).

use std::fs;
use std::io::ErrorKind as IoErrorKind;
use std::path::{Path, PathBuf};

use ipc_contract::{BlockDiagnostic, DocumentPayload, ReadError, ReadErrorKind, RenderPayload};
use mdcore::RenderedDocument;

/// Read-only open: bytes → UTF-8 → [`mdcore::render_document`].
///
/// The only fallible step is the read/decode (FR-006 / W6(a) step 1): mdcore
/// is never reached by a failure and never asked to fail (D2). Every entry
/// point routes through this one function.
pub fn open_path(path: &Path) -> Result<RenderedDocument, ReadError> {
    let bytes = fs::read(path).map_err(|error| read_error(error.kind()))?;
    let source = String::from_utf8(bytes).map_err(|_| ReadError {
        kind: ReadErrorKind::NotTextFile,
    })?;
    // O49 / FR-046: the Mermaid file formats (`.mmd` / `.mermaid`) render as
    // the ONE diagram they are; `.md` and everything else the gate admitted
    // renders as markdown. The format semantics live in mdcore (the wrap);
    // this dispatch is extension selection only.
    let document = match path.extension().and_then(|extension| extension.to_str()) {
        Some(extension)
            if extension.eq_ignore_ascii_case("mmd")
                || extension.eq_ignore_ascii_case("mermaid") =>
        {
            mdcore::render_mermaid_document(&source)
        }
        _ => mdcore::render_document(&source),
    };
    Ok(document)
}

/// Map an I/O failure to FR-006's contract kind (design C4's `ReadErrorKind`).
fn read_error(kind: IoErrorKind) -> ReadError {
    ReadError {
        kind: match kind {
            IoErrorKind::NotFound => ReadErrorKind::Missing,
            IoErrorKind::PermissionDenied => ReadErrorKind::PermissionDenied,
            _ => ReadErrorKind::Io,
        },
    }
}

/// FR-015's acceptance gate (design W11 step 3, architecture AD-009): the
/// dropped `paths` are checked **before any file access** — exactly one item,
/// a file rather than a directory, and the dialog's `.md` accepted set
/// restated, nothing added ("drag-and-drop introduces no new accepted type").
///
/// Pure `Vec<PathBuf>` → `Result<PathBuf, ReadError>` (gate command 4 tests it
/// headlessly beside [`open_path`]): every rejection is
/// [`ReadErrorKind::NotTextFile`] — "not a single accepted document" — one
/// deterministic kind on every platform, which is exactly what reading a
/// folder cannot give (`fs::read` on a directory maps to a different
/// `std::io::ErrorKind` per platform). A `.md` path that *passes* the gate
/// and then fails to read keeps the kind [`open_path`] gives it (missing /
/// permission / I/O): the gate looks only at shape and extension — never at
/// existence or content — and it never reads and never writes.
///
/// Case is part of the accepted set (FR-015: "the dialog's filter and the
/// drop cannot disagree about what counts as a document"): File→Open filters
/// `*.md` through the platform's native picker, whose extension match is
/// case-insensitive on Windows, so the drop accepts `report.MD` as well —
/// pinned by `the_accepted_set_matches_the_dialog_filter_including_case`.
pub fn drop_intake(paths: Vec<PathBuf>) -> Result<PathBuf, ReadError> {
    let not_a_document = || ReadError {
        kind: ReadErrorKind::NotTextFile,
    };
    // The count check first: a multi-item (or empty) drop is refused without
    // touching the filesystem at all (W11 step 3 — the gate sits ahead of
    // `open_path`, so `NotTextFile` is decided before any read could map a
    // path to `Missing` / `PermissionDenied` / `Io`).
    if paths.len() != 1 {
        return Err(not_a_document());
    }
    let path = paths.into_iter().next().expect("checked: exactly one item");
    // File, not directory — before the extension, so a folder that carries a
    // `.md` name is still refused and `open_path` is never handed a directory.
    if path.is_dir() {
        return Err(not_a_document());
    }
    // The dialog's accepted set, restated case-insensitively (see above) -
    // three extensions since O49/FR-046 (`.md`, `.mmd`, `.mermaid`).
    let accepted = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("md")
                || extension.eq_ignore_ascii_case("mmd")
                || extension.eq_ignore_ascii_case("mermaid")
        });
    if !accepted {
        return Err(not_a_document());
    }
    Ok(path)
}

/// DS-001's one conversion, shell-owned because the shell is the only
/// component that may depend on both mdcore and ipc-contract (D1).
///
/// Projection: `Ok` ⇒ `Document` (html carried; diagnostics lose the mdcore
/// byte span and keep the block id), `Err` ⇒ `Unreadable`.
pub fn to_payload(result: Result<RenderedDocument, ReadError>) -> RenderPayload {
    match result {
        Ok(document) => RenderPayload::Document(DocumentPayload {
            html: document.html,
            diagnostics: document
                .diagnostics
                .into_iter()
                .map(|diagnostic| BlockDiagnostic {
                    block: diagnostic.block,
                    kind: diagnostic_kind(diagnostic.kind),
                })
                .collect(),
            anchor: None,
        }),
        Err(error) => RenderPayload::Unreadable(error),
    }
}

/// The mdcore → contract re-declaration of `DiagnosticKind` (DS-001: Rust
/// type identity does not cross the D2 wall; the mapping test pins the
/// variants).
fn diagnostic_kind(kind: mdcore::DiagnosticKind) -> ipc_contract::DiagnosticKind {
    match kind {
        mdcore::DiagnosticKind::UnterminatedMath => ipc_contract::DiagnosticKind::UnterminatedMath,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// The deterministic fixture set, regenerated through the gate's own
    /// generator when missing (same wiring as mdcore's fixture tests — a
    /// fresh checkout stays green, `node` is a documented prerequisite).
    fn fixture(name: &str) -> PathBuf {
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("src-tauri sits in the workspace root")
            .to_path_buf();
        let path = workspace.join("fixtures").join(name);
        if !path.exists() {
            let status = std::process::Command::new("node")
                .arg(workspace.join("tools").join("gen-fixtures.mjs"))
                .current_dir(&workspace)
                .status()
                .expect("node must be on PATH — a documented gate prerequisite (system.md)");
            assert!(status.success(), "tools/gen-fixtures.mjs failed: {status}");
        }
        path
    }

    struct TempFile {
        path: PathBuf,
    }

    impl TempFile {
        fn new(tag: &str, bytes: &[u8]) -> Self {
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let file_name = format!(
                "mv-open-{tag}-{}-{}.md",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::SeqCst)
            );
            Self::with_name(&file_name, bytes)
        }

        /// A temp file under a caller-chosen name (the drop-gate tests need
        /// extensions the dialog's set is judged by: `.MD`, `.png`, …).
        fn with_name(file_name: &str, bytes: &[u8]) -> Self {
            let path = std::env::temp_dir().join(file_name);
            fs::write(&path, bytes).expect("temp test file");
            TempFile { path }
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
        }
    }

    /// A temp *directory* (the file-not-directory rule needs one that really
    /// exists). Deliberately creatable with a `.md` name — see the folder test.
    struct TempFolder {
        path: PathBuf,
    }

    impl TempFolder {
        fn new(tag: &str) -> Self {
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "mv-drop-folder-{tag}-{}-{}.md",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::SeqCst)
            ));
            fs::create_dir_all(&path).expect("temp test folder");
            TempFolder { path }
        }
    }

    impl Drop for TempFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    // ------------------------------------------------------------------
    // open_path error mapping (design split table: missing / permission /
    // non-UTF-8 / I/O ⇒ the right ReadErrorKind; read-only).
    // ------------------------------------------------------------------

    #[test]
    fn a_missing_file_maps_to_missing() {
        let error = open_path(Path::new("no-such-directory/no-such-file.md"))
            .expect_err("a missing file must fail as unreadable");
        assert_eq!(error.kind, ReadErrorKind::Missing);
    }

    #[test]
    fn bytes_that_are_not_utf8_map_to_not_text_file() {
        let file = TempFile::new("not-text", &[0xFF, 0xFE, 0x41, 0x00, 0xC3]);
        let error = open_path(&file.path).expect_err("invalid UTF-8 must be unreadable");
        assert_eq!(error.kind, ReadErrorKind::NotTextFile);
    }

    #[test]
    fn an_invalid_path_maps_to_io() {
        // An interior NUL is rejected before any file could be opened —
        // neither NotFound nor PermissionDenied, so it lands on Io.
        let error = open_path(Path::new("bad\0name.md")).expect_err("NUL path must fail");
        assert_eq!(error.kind, ReadErrorKind::Io);
    }

    /// Permission mapping. The real-fs kinds are covered by the tests above
    /// (missing / non-UTF-8 / invalid path); a genuine access-denied read
    /// cannot be fabricated portably inside the gate — on Windows it takes
    /// ACL surgery, on unix a chmod that root would defeat — and the probe
    /// that ran instead *measured* what a directory read does on this
    /// platform (os error 3, ERROR_PATH_NOT_FOUND ⇒ NotFound), so it would
    /// be the wrong fixture. The contract that is ours — an I/O error of
    /// kind PermissionDenied maps to `ReadErrorKind::PermissionDenied` — is
    /// pinned on the mapping directly, alongside the full table.
    #[test]
    fn read_error_maps_every_kind_of_the_contract() {
        assert_eq!(
            read_error(IoErrorKind::PermissionDenied).kind,
            ReadErrorKind::PermissionDenied,
        );
        assert_eq!(
            read_error(IoErrorKind::NotFound).kind,
            ReadErrorKind::Missing
        );
        assert_eq!(
            read_error(IoErrorKind::InvalidInput).kind,
            ReadErrorKind::Io
        );
        assert_eq!(read_error(IoErrorKind::Other).kind, ReadErrorKind::Io);
    }

    #[test]
    fn open_path_is_read_only() {
        let path = fixture("basic.md");
        let before = fs::read(&path).expect("fixture bytes before");
        let document = open_path(&path).expect("the fixture must open");
        let after = fs::read(&path).expect("fixture bytes after");
        assert_eq!(before, after, "open_path must not modify the document");
        assert!(!document.html.is_empty());
    }

    // ------------------------------------------------------------------
    // drop_intake acceptance gate (W11; design's split-table row: one path
    // only, file-not-directory, `.md` extension ⇒ accepted set identical to
    // the dialog filter; every rejection ⇒ NotTextFile *before any read*;
    // gate never writes).
    // ------------------------------------------------------------------

    #[test]
    fn a_single_markdown_file_is_accepted_unchanged() {
        let file = TempFile::new("drop-accept", b"# drop me\n");
        let accepted = drop_intake(vec![file.path.clone()]).expect("a single .md file is accepted");
        assert_eq!(
            accepted, file.path,
            "the gate hands back exactly the path that was dropped",
        );
    }

    /// FR-015: "the dialog's filter and the drop cannot disagree about what
    /// counts as a document." File→Open filters `*.md` through the platform's
    /// native picker, whose extension match is case-insensitive on Windows —
    /// so `REPORT.MD` opens by dialog and must be accepted as a drop too, or
    /// the two routes would disagree about the very same file. The pin: the
    /// accepted set ignores case, and ignores *only* case (`x.mdx` stays out).
    #[test]
    fn the_accepted_set_matches_the_dialog_filter_including_case() {
        let upper = TempFile::with_name(
            &format!("mv-drop-upper-{}.MD", std::process::id()),
            b"# upper\n",
        );
        assert_eq!(
            drop_intake(vec![upper.path.clone()])
                .expect(".MD opens through the dialog, so the drop accepts it too"),
            upper.path,
        );

        // Case folding must not widen the set: an extension that merely ends
        // in "md" is not the dialog's `*.md` either; and the O49 formats ride
        // the same parity (`REPORT.MMD` / `report.MERMAID` accepted, casing
        // variants of a near-miss extension stay out).
        let near_miss = drop_intake(vec![upper.path.with_file_name("report.mdx")])
            .expect_err("x.mdx is outside the dialog's *.md set as well");
        assert_eq!(near_miss.kind, ReadErrorKind::NotTextFile);
        let upper_mmd = TempFile::with_name(
            &format!("mv-drop-upper-{}.MMD", std::process::id()),
            b"graph TD;\n",
        );
        assert_eq!(
            drop_intake(vec![upper_mmd.path.clone()])
                .expect("MMD opens through the dialog, so the drop accepts it too"),
            upper_mmd.path,
        );
        let upper_mermaid = TempFile::with_name(
            &format!("mv-drop-upper-{}.MERMAID", std::process::id()),
            b"graph TD;\n",
        );
        assert_eq!(
            drop_intake(vec![upper_mermaid.path.clone()])
                .expect("MERMAID opens through the dialog, so the drop accepts it too"),
            upper_mermaid.path,
        );
    }

    /// Count check before any read (W11 step 3): both paths are *missing*, so
    /// reaching `open_path` would map them to `Missing` — `NotTextFile` can
    /// only come from the gate firing first, with no filesystem access at all.
    #[test]
    fn a_multi_item_drop_is_rejected_by_the_count_check_before_any_read() {
        let error = drop_intake(vec![
            PathBuf::from("no-such-directory/one.md"),
            PathBuf::from("no-such-directory/two.md"),
        ])
        .expect_err("two dropped items are never one document");
        assert_eq!(error.kind, ReadErrorKind::NotTextFile);

        // Zero items is a count failure too — the gate is total, no panic.
        let error = drop_intake(Vec::new()).expect_err("an empty drop is not a document");
        assert_eq!(error.kind, ReadErrorKind::NotTextFile);
    }

    /// File-not-directory, isolated: this folder deliberately carries the
    /// `.md` extension, so the extension check alone would accept it — only
    /// the directory rule refuses it, and with the one deterministic kind
    /// (`open_path` on a directory would be platform-dependent).
    #[test]
    fn a_folder_is_rejected_even_when_it_carries_the_md_extension() {
        let folder = TempFolder::new("drop");
        let error = drop_intake(vec![folder.path.clone()])
            .expect_err("a folder is not a single accepted document");
        assert_eq!(error.kind, ReadErrorKind::NotTextFile);

        // The ordinary extensionless folder is refused the same way — one
        // honest kind for every rejected drop.
        let error = drop_intake(vec![std::env::temp_dir()])
            .expect_err("a plain folder is not a document either");
        assert_eq!(error.kind, ReadErrorKind::NotTextFile);
    }

    /// Wrong type (AC-020's `.png` leg) plus the extensionless shape — the
    /// accepted set is the dialog's `*.md`, nothing added.
    #[test]
    fn a_file_outside_the_accepted_set_is_rejected() {
        let png = TempFile::with_name(
            &format!("mv-drop-wrong-{}.png", std::process::id()),
            b"\x89PNG\r\n\x1a\n",
        );
        let error = drop_intake(vec![png.path.clone()]).expect_err("a .png is not a document");
        assert_eq!(error.kind, ReadErrorKind::NotTextFile);

        let extensionless = TempFile::with_name(
            &format!("mv-drop-noext-{}", std::process::id()),
            b"# no extension\n",
        );
        let error = drop_intake(vec![extensionless.path.clone()])
            .expect_err("a file without the .md extension is not a document");
        assert_eq!(error.kind, ReadErrorKind::NotTextFile);
    }

    /// Design's row: "gate never writes" — and, being shape/extension only,
    /// it never reads either. Accepted or refused, bytes on disk are
    /// untouched and nothing new appears (FR-015: drop = open, nothing else;
    /// AC-020's checksum leg is what wraps this at the test stages).
    #[test]
    fn the_gate_never_touches_any_file() {
        let file = TempFile::new("drop-readonly", b"# unchanged\n");
        let before = fs::read(&file.path).expect("bytes before");
        drop_intake(vec![file.path.clone()]).expect("the file is accepted");

        let refused_path = file.path.with_file_name("not-markdown.png");
        let refused =
            drop_intake(vec![refused_path.clone()]).expect_err("a wrong-type drop is refused");
        assert_eq!(refused.kind, ReadErrorKind::NotTextFile);

        let after = fs::read(&file.path).expect("bytes after");
        assert_eq!(before, after, "the gate must not modify any file");
        assert!(
            !refused_path.exists(),
            "the gate must not create what it refuses",
        );
    }

    /// The gate is shape-only: a `.md` path that does not exist still passes,
    /// so the failure kind stays `open_path`'s — design W11 step 4: "a `.md`
    /// path that passes the gate and then fails to read keeps the kind
    /// `open_path` gives it in step 5 (missing / permission / I/O)".
    #[test]
    fn a_missing_markdown_path_passes_the_gate_so_open_path_maps_the_kind() {
        let missing = PathBuf::from("no-such-directory/no-such-file.md");
        let accepted = drop_intake(vec![missing.clone()])
            .expect("the gate checks shape and extension, never existence");
        assert_eq!(accepted, missing);
    }

    // ------------------------------------------------------------------
    // to_payload (DS-001; design split table: field-by-field projection,
    // both RenderPayload arms, span dropped + block id preserved, enum
    // variants equal across crates).
    // ------------------------------------------------------------------

    #[test]
    fn ok_yields_the_document_arm_with_the_html_carried() {
        let document = open_path(&fixture("basic.md")).expect("fixture opens");
        let expected_html = document.html.clone();
        match to_payload(Ok(document)) {
            RenderPayload::Document(payload) => {
                assert_eq!(payload.html, expected_html);
                assert!(
                    payload.html.contains("<h1>Title"),
                    "FR-001's heading renders"
                );
                assert!(payload.diagnostics.is_empty());
            }
            other => panic!("expected the Document arm, got {other:?}"),
        }
    }

    #[test]
    fn diagnostics_are_projected_span_dropped_block_preserved() {
        let document = open_path(&fixture("malformed.md")).expect("fixture opens");
        let source = document
            .diagnostics
            .first()
            .expect("the malformed fixture carries a diagnostic")
            .clone();
        // Precondition: the mdcore-side span is real (it is the material the
        // wire deliberately does NOT carry).
        assert!(source.span.end > source.span.start);

        match to_payload(Ok(document)) {
            RenderPayload::Document(payload) => {
                assert_eq!(
                    payload.diagnostics,
                    vec![BlockDiagnostic {
                        block: source.block,
                        kind: ipc_contract::DiagnosticKind::UnterminatedMath,
                    }],
                    "span dropped, block id preserved, kind re-declared",
                );
            }
            other => panic!("expected the Document arm, got {other:?}"),
        }
    }

    #[test]
    fn err_yields_the_unreadable_arm() {
        let read_error = ReadError {
            kind: ReadErrorKind::PermissionDenied,
        };
        match to_payload(Err(read_error)) {
            RenderPayload::Unreadable(error) => assert_eq!(error, read_error),
            other => panic!("expected the Unreadable arm, got {other:?}"),
        }
    }

    /// DS-001's cross-crate pin: the small enums are declared in both crates
    /// (Rust type identity does not cross the D2 wall), so the mapping and
    /// the wire spelling must line up variant-for-variant.
    #[test]
    fn block_and_diagnostic_variants_line_up_across_crates() {
        fn contract_block_kind(kind: mdcore::BlockKind) -> ipc_contract::BlockKind {
            match kind {
                mdcore::BlockKind::Mermaid => ipc_contract::BlockKind::Mermaid,
                mdcore::BlockKind::MathInline => ipc_contract::BlockKind::MathInline,
                mdcore::BlockKind::MathDisplay => ipc_contract::BlockKind::MathDisplay,
            }
        }

        // mdcore's three block kinds ↔ the contract's three, in order, with
        // the contract's serde spelling pinned (the wire strings design C4
        // names: mermaid / math_inline / math_display).
        let pairs = [
            (mdcore::BlockKind::Mermaid, ipc_contract::BlockKind::Mermaid),
            (
                mdcore::BlockKind::MathInline,
                ipc_contract::BlockKind::MathInline,
            ),
            (
                mdcore::BlockKind::MathDisplay,
                ipc_contract::BlockKind::MathDisplay,
            ),
        ];
        let wire = ["mermaid", "math_inline", "math_display"];
        for ((mdcore_kind, contract_kind), expected) in pairs.iter().zip(wire) {
            let mapped = contract_block_kind(*mdcore_kind);
            assert_eq!(mapped, *contract_kind);
            let json = serde_json::to_value(mapped).expect("contract kind serializes");
            assert_eq!(json, expected, "wire spelling of {mdcore_kind:?}");
        }

        // The diagnostic kind the shell actually projects (to_payload's arm).
        assert_eq!(
            diagnostic_kind(mdcore::DiagnosticKind::UnterminatedMath),
            ipc_contract::DiagnosticKind::UnterminatedMath,
        );
        let json = serde_json::to_value(ipc_contract::DiagnosticKind::UnterminatedMath)
            .expect("contract kind serializes");
        assert_eq!(json, "unterminated_math");
    }
}
