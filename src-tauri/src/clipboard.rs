//! The system clipboard edge of O8's copy (architecture component C3 /
//! AD-006; design C3's `ClipboardPort`, DS-009's `WriteClipboard` arm).
//!
//! **Write-only, plugin-mediated, never read** (architecture's interface
//! rule): [`ClipboardPort`] declares two write primitives and no read method
//! at all, so "no read call ever" holds by type rather than by convention —
//! the recording fake of gate command 4 can only observe writes.
//!
//! **The production impl is the only place [`ClipboardExt`] appears** (D1 /
//! DS-010): `Text` → the plugin's `write_text`, `ImagePng` →
//! [`decode_png`] → the plugin's `write_image`. The plugin is invoked
//! **Rust-side only** — its JS package is never imported by any frontend
//! module (D4/D5), so the fourth crossing message stays the only path from
//! the webview to the clipboard (DS-009).
//!
//! Failure is a log line and nothing else (W8 step 6, Q-006): FR-013 defines
//! no failure oracle and this module invents no error surface.

use ipc_contract::{ClipboardWrite, WebviewToShell};
use tauri::image::Image;
use tauri::AppHandle;
// Deliberately file-scoped and used only by `PluginClipboard` below: this
// module IS the clipboard edge (design DS-010: "the production impl is the
// only place `ClipboardExt` appears").
use tauri_plugin_clipboard_manager::ClipboardExt;

/// Why one write failed — a busy clipboard or a PNG that would not decode.
/// Carries the underlying message; never rendered as UI (Q-006).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardError(String);

impl ClipboardError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl std::fmt::Display for ClipboardError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ClipboardError {}

/// The one-method port surface design C3 names (`ClipboardPort::write`) with
/// the two write primitives underneath it. Splitting the primitives out is
/// what makes DS-009's mapping an assertion instead of a claim: gate command
/// 4's recording fake observes **exactly one `write_text` per `Text`** and
/// **exactly one `write_image` per `ImagePng`**, byte-identical — the row the
/// design's split table pins ("`ClipboardPort` write mapping (DS-009/DS-010)").
///
/// There is deliberately no `read_text` / `read_image` method on this trait:
/// architecture's write-only rule is structural here, and `PluginClipboard`
/// implements nothing else.
pub trait ClipboardPort {
    /// Plain text onto the clipboard (FR-013(iii)'s markup string).
    fn write_text(&self, text: &str) -> Result<(), ClipboardError>;

    /// PNG bytes onto the clipboard (FR-013(ii)'s rasterized diagram).
    fn write_image(&self, bytes: &[u8]) -> Result<(), ClipboardError>;

    /// Design C3's dispatch: the contract payload to the right primitive —
    /// one call, one write, nothing else (W8 step 6).
    fn write(&self, payload: ClipboardWrite) -> Result<(), ClipboardError> {
        match payload {
            ClipboardWrite::Text(text) => self.write_text(&text),
            ClipboardWrite::ImagePng(bytes) => self.write_image(&bytes),
        }
    }
}

/// The `image-png` decode the design's C3 sketch rides (a feature of an
/// already-allowed dependency — D1's "Tauri APIs", no new manifest edge).
/// Kept as its own function so the decode itself is a headless unit: a tiny
/// fixture PNG must come out at its pinned width × height before any OS
/// clipboard is involved.
pub fn decode_png(bytes: &[u8]) -> Result<Image<'static>, ClipboardError> {
    Image::from_bytes(bytes)
        .map_err(|error| ClipboardError::new(format!("PNG decode failed: {error}")))
}

/// The production port: the plugin, reached only through this type (D1).
pub struct PluginClipboard<'a> {
    app: &'a AppHandle,
}

impl<'a> PluginClipboard<'a> {
    pub fn new(app: &'a AppHandle) -> Self {
        Self { app }
    }
}

impl ClipboardPort for PluginClipboard<'_> {
    fn write_text(&self, text: &str) -> Result<(), ClipboardError> {
        self.app
            .clipboard()
            .write_text(text)
            .map_err(|error| ClipboardError::new(error.to_string()))
    }

    fn write_image(&self, bytes: &[u8]) -> Result<(), ClipboardError> {
        let image = decode_png(bytes)?;
        self.app
            .clipboard()
            .write_image(&image)
            .map_err(|error| ClipboardError::new(error.to_string()))
    }
}

/// W8 step 6's dispatch: hand one deserialized `webview-to-shell` message to
/// the port. Returns `false` for every other message, so the caller can keep
/// its own arms — and nothing outside [`WebviewToShell::WriteClipboard`]
/// ever reaches the clipboard. A failed write is logged where it happens and
/// ends the copy workflow: no crash, no invented error UI (Q-006).
///
/// This is the exact function gate command 4 drives with a recording fake
/// (design's split table: "shell units over the deserialized message").
pub fn deliver(message: &WebviewToShell, port: &dyn ClipboardPort) -> bool {
    let payload = match message {
        WebviewToShell::WriteClipboard(payload) => payload,
        _ => return false,
    };
    if let Err(error) = port.write(payload.clone()) {
        eprintln!("shell: clipboard write failed: {error}");
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// The recording fake of design's split table. It can only see the two
    /// write primitives — the port has no read method to call, which is how
    /// "no read call ever" (architecture's write-only rule) is asserted here.
    #[derive(Debug, Default)]
    struct RecordingPort {
        calls: RefCell<Vec<Recorded>>,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Recorded {
        Text(String),
        Image(Vec<u8>),
    }

    impl RecordingPort {
        fn calls(&self) -> Vec<Recorded> {
            self.calls.borrow().clone()
        }
    }

    impl ClipboardPort for RecordingPort {
        fn write_text(&self, text: &str) -> Result<(), ClipboardError> {
            self.calls
                .borrow_mut()
                .push(Recorded::Text(text.to_string()));
            Ok(())
        }

        fn write_image(&self, bytes: &[u8]) -> Result<(), ClipboardError> {
            self.calls
                .borrow_mut()
                .push(Recorded::Image(bytes.to_vec()));
            Ok(())
        }
    }

    /// A port that always fails — Q-006's "a failure ends the workflow" leg:
    /// `deliver` reports it and nothing panics.
    struct FailingPort;

    impl ClipboardPort for FailingPort {
        fn write_text(&self, _text: &str) -> Result<(), ClipboardError> {
            Err(ClipboardError::new("clipboard busy"))
        }

        fn write_image(&self, _bytes: &[u8]) -> Result<(), ClipboardError> {
            Err(ClipboardError::new("clipboard busy"))
        }
    }

    /// The same literal payloads `ipc-contract` pins (its canonical sample
    /// set), so the shell's dispatch is exercised over the real wire JSON.
    const WRITE_TEXT: &str = r#"{"write_clipboard":{"text":"$$\\int_0^1 x\\,dx$$"}}"#;
    const WRITE_IMAGE: &str =
        r#"{"write_clipboard":{"image_png":[137,80,78,71,13,10,26,10,0,0,0,13]}}"#;

    /// A 3×2 RGBA PNG, generated for this fixture — the dimensions the decode
    /// must come out at are pinned below (design split table: "a tiny fixture
    /// PNG decodes through `Image::from_bytes` to its pinned width × height").
    const FIXTURE_PNG: [u8; 89] = [
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x02, 0x08, 0x06, 0x00, 0x00, 0x00, 0x9d,
        0x74, 0x66, 0x1a, 0x00, 0x00, 0x00, 0x20, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x05, 0xc1,
        0x01, 0x01, 0x00, 0x00, 0x08, 0x80, 0x20, 0xe7, 0x38, 0xa7, 0x39, 0xcd, 0xe9, 0xa9, 0x01,
        0x60, 0x83, 0x1d, 0x06, 0x6b, 0xb3, 0x76, 0x6b, 0x0f, 0x70, 0x95, 0x0a, 0x33, 0xb8, 0xad,
        0x9b, 0xdb, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    #[test]
    fn a_text_payload_reaches_exactly_one_write_text_and_nothing_else() {
        let port = RecordingPort::default();
        let markup = "$$\\int_0^1 x\\,dx$$";
        port.write(ClipboardWrite::Text(markup.to_string()))
            .expect("recording port accepts writes");

        assert_eq!(
            port.calls(),
            vec![Recorded::Text(markup.to_string())],
            "Text -> exactly one write_text, string-identical, no second call of any kind",
        );
    }

    #[test]
    fn an_image_payload_reaches_exactly_one_write_image_byte_identical() {
        let port = RecordingPort::default();
        let png = FIXTURE_PNG.to_vec();
        port.write(ClipboardWrite::ImagePng(png.clone()))
            .expect("recording port accepts writes");

        assert_eq!(
            port.calls(),
            vec![Recorded::Image(png)],
            "ImagePng -> exactly one write_image, byte-identical, no text write alongside",
        );
    }

    /// The listener-dispatch row: a `{"write_clipboard": …}` payload reaches
    /// the port byte- and string-identical, while every other message of the
    /// closed set reaches it never — and a garbled payload never even
    /// deserializes (the enum *is* the boundary).
    #[test]
    fn only_a_write_clipboard_message_reaches_the_port_and_garbled_payloads_never_deserialize() {
        for sample in [WRITE_TEXT, WRITE_IMAGE] {
            let message: WebviewToShell =
                serde_json::from_str(sample).expect("canonical sample must parse");
            let port = RecordingPort::default();
            assert!(
                deliver(&message, &port),
                "the write-clipboard arm must report delivery",
            );
            let expected = match &message {
                WebviewToShell::WriteClipboard(ClipboardWrite::Text(text)) => {
                    Recorded::Text(text.clone())
                }
                WebviewToShell::WriteClipboard(ClipboardWrite::ImagePng(bytes)) => {
                    Recorded::Image(bytes.clone())
                }
                _ => unreachable!("deliver() only accepts the write-clipboard arm"),
            };
            assert_eq!(port.calls(), vec![expected], "payload delivered unchanged");
        }

        // The other two messages: delivered nowhere, port untouched.
        let port = RecordingPort::default();
        for sample in [
            "\"refresh\"",
            r#"{"block_error":{"kind":"mermaid","position":3}}"#,
        ] {
            let message: WebviewToShell =
                serde_json::from_str(sample).expect("canonical sample must parse");
            assert!(!deliver(&message, &port), "no clipboard write for {sample}");
        }
        assert!(
            port.calls().is_empty(),
            "non-clipboard messages reach nothing"
        );

        // Garbled / out-of-contract: never a message, so never a port call.
        for sample in [r#"{"write_clipboard":{"clip":"x"}}"#, r#""open""#] {
            assert!(
                serde_json::from_str::<WebviewToShell>(sample).is_err(),
                "off-contract payload must not deserialize: {sample}",
            );
        }
        assert!(port.calls().is_empty(), "nothing reached the port");
    }

    #[test]
    fn a_failed_write_ends_the_workflow_without_panicking() {
        let message: WebviewToShell =
            serde_json::from_str(WRITE_TEXT).expect("canonical sample must parse");
        assert!(
            deliver(&message, &FailingPort),
            "the arm still reports delivery; the failure is logged, not raised",
        );
    }

    /// Design split table, `ClipboardPort` row: the PNG decode itself, before
    /// any OS clipboard exists — the fixture comes out at its pinned size and
    /// a non-PNG payload is a `ClipboardError`, never a panic.
    #[test]
    fn a_tiny_fixture_png_decodes_to_its_pinned_size() {
        let image = decode_png(&FIXTURE_PNG).expect("fixture PNG must decode");
        assert_eq!((image.width(), image.height()), (3, 2));

        assert!(
            decode_png(b"not an image").is_err(),
            "undecodable bytes are a ClipboardError (W8 step 6 logs it)",
        );
    }
}
