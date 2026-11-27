//! `open_path` and `to_payload` — the shell's single open pipeline and
//! DS-001's conversion (design C3; architecture: "there is exactly one open
//! pipeline", shared by argv intake, the File→Open dialog, the
//! single-instance forward and the watcher's re-read — which is what lets
//! FR-001, FR-002 and FR-011 land on identical behavior).

use std::fs;
use std::io::ErrorKind as IoErrorKind;
use std::path::Path;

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
    Ok(mdcore::render_document(&source))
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
            let path = std::env::temp_dir().join(format!(
                "mv-open-{tag}-{}-{}.md",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::SeqCst)
            ));
            fs::write(&path, bytes).expect("temp test file");
            TempFile { path }
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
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
