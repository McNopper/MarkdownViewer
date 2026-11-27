//! ipc-contract — the four messages crossing the shell ⇄ webview boundary
//! (architecture component C4; design DS-003 and DS-009).
//!
//! **Types only, serde only, no behavior (D6).** Nothing else lives here: no
//! mapping function, no reference to mdcore — DS-001's payload-in-contract
//! split means `RenderPayload` is *owned* by this crate while mdcore emits its
//! plain `RenderedDocument`, and the shell converts between them in exactly one
//! function (its `to_payload`, part 2b). The crate's manifest declares serde
//! and nothing else, so D6 stays a reviewable manifest claim.
//!
//! **The message set is closed at FOUR** (architecture's C4 row — no fifth
//! message; DS-009 added `WriteClipboard` as the fourth). One event channel
//! per direction, and each direction enum *is* the complete set of that
//! direction:
//!
//! ```text
//! channel "shell-to-webview":  ShellToWebview::Render(RenderPayload)
//! channel "webview-to-shell":  WebviewToShell::{Refresh, BlockError, WriteClipboard}
//! ```
//!
//! **Wire spelling — snake_case variant names, serde's default (external)
//! tagging, pinned by the round-trip test.** Design C4 states the handoff from
//! architecture's interface level once: architecture names the messages
//! `write-clipboard` / `image-png` there; the wire form follows the convention
//! the set already uses (`block_error`-style snake_case), so the strings are
//! `render`, `refresh`, `block_error`, `write_clipboard`, `text`, `image_png`.
//! `RenderPayload` is internally tagged on `state` (design: "serde-tagged on
//! `state`"). The canonical payloads, byte for byte:
//!
//! ```json
//! {"render":{"state":"document","html":"…","diagnostics":[{"block":1,"kind":"unterminated_math"}]}}
//! {"render":{"state":"unreadable","kind":"permission_denied"}}
//! "refresh"
//! {"block_error":{"kind":"mermaid","position":3}}
//! {"write_clipboard":{"text":"$$\\int_0^1 x\\,dx$$"}}
//! {"write_clipboard":{"image_png":[137,80,78,71,13,10,26,10]}}
//! ```
//!
//! The TypeScript mirror under `frontend/contract/` parses the same JSON, and
//! architecture's C4 conformance round-trip (gate command 4, the unit tests
//! below) feeds **the same payloads to both sides** — Rust serde and the
//! mirror under Node — so drift on either side fails the test.

use serde::{Deserialize, Serialize};

/// Document-order id of a block — declared in both crates: Rust type identity
/// does not cross the D2 wall (DS-001; mdcore declares its own `BlockId`).
pub type BlockId = u32;

/// The block kinds the payload and the error signal name (design C1/C4 —
/// re-declared here for the same DS-001 reason).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKind {
    Mermaid,
    MathInline,
    MathDisplay,
}

/// The diagnostic kind mdcore can judge on its own (design C1) — carried over
/// the wire without its byte span: spans stay mdcore-internal (design C4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticKind {
    UnterminatedMath,
}

/// A parse-time diagnostic as it crosses: the block id the surface badges and
/// its kind. The `Diagnostic.span` is deliberately not part of it (DS-001).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockDiagnostic {
    pub block: BlockId,
    pub kind: DiagnosticKind,
}

/// FR-006's visible, non-fatal read failure — a contract type (it crosses
/// inside `RenderPayload`; D2 keeps it out of mdcore, DS-004 keeps it out of
/// the message set).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadErrorKind {
    Missing,
    PermissionDenied,
    NotTextFile,
    Io,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadError {
    pub kind: ReadErrorKind,
}

/// The document half of the render message: self-contained html plus the
/// contained parse-time diagnostics. No path crosses (design C4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentPayload {
    pub html: String,
    pub diagnostics: Vec<BlockDiagnostic>,
}

/// What the render channel carries — serde-tagged on `state`: the two things
/// that can be presented, one message, one `present` entry (DS-004).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum RenderPayload {
    Document(DocumentPayload),
    Unreadable(ReadError),
}

/// FR-007's runtime block-error signal: the kind the surface failed on and the
/// document-order block id — the same id the placeholder carries in `html`
/// (design C4), so the shell's record and the view's badge name one thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockError {
    pub kind: BlockKind,
    pub position: BlockId,
}

/// O8's clipboard payload (FR-013): math markup as written, or PNG bytes of a
/// rendered diagram — bytes as a JSON number array (DS-009's decision: no
/// base64, no handle, no image type crossing).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClipboardWrite {
    Text(String),
    ImagePng(Vec<u8>),
}

/// The `shell-to-webview` channel — one message: the render payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShellToWebview {
    Render(RenderPayload),
}

/// The `webview-to-shell` channel — the other three messages: the explicit
/// re-open — the user's F5 **or** the bridge's post-subscription startup
/// request (design C3's presentation gate fix; same variant, same wire
/// spelling, the set stays four), FR-007's block-error report, and O8's
/// fourth crossing message (DS-009). Closed set: no fifth message exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebviewToShell {
    /// The re-open trigger — F5 or the startup request; both answered by
    /// the shell's one state-derived `Refresh` arm.
    Refresh,
    BlockError(BlockError),
    WriteClipboard(ClipboardWrite),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    // ------------------------------------------------------------------
    // The canonical sample set — design's split table: "the sample set is
    // all four messages, `write_clipboard` with both `text` and
    // `image_png` included", plus both `RenderPayload` arms. These literals
    // are the wire contract: every spelling below (`render`, `refresh`,
    // `block_error`, `write_clipboard`, `text`, `image_png`, `state`,
    // `document`, `unreadable`, …) is design C4's pinned snake_case.
    // ------------------------------------------------------------------
    const RENDER_DOCUMENT: &str = r#"{"render":{"state":"document","html":"<p>hi</p>\n","diagnostics":[{"block":1,"kind":"unterminated_math"}]}}"#;
    const RENDER_UNREADABLE: &str =
        r#"{"render":{"state":"unreadable","kind":"permission_denied"}}"#;
    const REFRESH: &str = "\"refresh\"";
    const BLOCK_ERROR: &str = r#"{"block_error":{"kind":"mermaid","position":3}}"#;
    const WRITE_TEXT: &str = r#"{"write_clipboard":{"text":"$$\\int_0^1 x\\,dx$$"}}"#;
    const WRITE_IMAGE: &str = r#"{"write_clipboard":{"image_png":[137,80,78,71,13,10,26,10]}}"#;

    /// Out-of-contract payloads: unknown message, cross-channel message,
    /// unknown enum arms, wrong payload shape — the closed set refuses them.
    const UNKNOWN_MESSAGE: &str = r#""open""#;
    const UNKNOWN_FIFTH_MESSAGE: &str = r#"{"open":null}"#;
    const BAD_DIAGNOSTIC_KIND: &str = r#"{"render":{"state":"document","html":"x","diagnostics":[{"block":0,"kind":"mystery"}]}}"#;
    const BAD_CLIPBOARD_SHAPE: &str = r#"{"write_clipboard":{"clip":"x"}}"#;

    const ACCEPT_SAMPLES: [(&str, &str); 6] = [
        ("shell_to_webview", RENDER_DOCUMENT),
        ("shell_to_webview", RENDER_UNREADABLE),
        ("webview_to_shell", REFRESH),
        ("webview_to_shell", BLOCK_ERROR),
        ("webview_to_shell", WRITE_TEXT),
        ("webview_to_shell", WRITE_IMAGE),
    ];

    /// The Node side of architecture's C4 row: parse each payload with the
    /// TypeScript mirror and re-serialize it byte-identically; the out-of-
    /// contract list must be rejected. Drift on either side fails this test.
    const MIRROR_DRIVER: &str = r##"
import { pathToFileURL } from "node:url";
let raw = "";
for await (const chunk of process.stdin) raw += chunk;
const request = JSON.parse(raw);
const mirror = await import(pathToFileURL(request.mirror).href);
let accepted = 0;
let rejected = 0;
for (const item of request.samples) {
  let roundTripped = false;
  let failure = "no failure recorded";
  try {
    const parsed = item.direction === "shell_to_webview"
      ? mirror.parseShellToWebview(JSON.parse(item.json))
      : mirror.parseWebviewToShell(JSON.parse(item.json));
    roundTripped = JSON.stringify(parsed) === item.json;
    if (!roundTripped) failure = "re-serialization drifted to " + JSON.stringify(parsed);
  } catch (error) {
    failure = error instanceof Error ? error.message : String(error);
  }
  if (item.expect === "accept" && !roundTripped) {
    process.stderr.write("mirror failed to round-trip " + item.json + ": " + failure + "\n");
    process.exit(1);
  }
  if (item.expect === "reject" && roundTripped) {
    process.stderr.write("mirror accepted out-of-contract payload " + item.json + "\n");
    process.exit(1);
  }
  if (item.expect === "accept") accepted += 1;
  else rejected += 1;
}
process.stdout.write(JSON.stringify({ accepted, rejected }));
"##;

    /// C4 conformance, Rust half: every sample deserializes into the right
    /// direction enum and re-serializes byte-identically — serde's spelling is
    /// the pinned one, both `RenderPayload` arms and both `ClipboardWrite`
    /// variants included.
    #[test]
    fn all_four_messages_round_trip_on_the_rust_side() {
        for sample in [RENDER_DOCUMENT, RENDER_UNREADABLE] {
            let message: ShellToWebview =
                serde_json::from_str(sample).expect("shell-to-webview sample must parse");
            assert_eq!(serde_json::to_string(&message).unwrap(), sample);
        }
        for sample in [REFRESH, BLOCK_ERROR, WRITE_TEXT, WRITE_IMAGE] {
            let message: WebviewToShell =
                serde_json::from_str(sample).expect("webview-to-shell sample must parse");
            assert_eq!(serde_json::to_string(&message).unwrap(), sample);
        }

        // The four-message count in one assertion pair: each direction parses
        // its own enum and refuses the other direction's payloads.
        assert!(serde_json::from_str::<WebviewToShell>(RENDER_DOCUMENT).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(REFRESH).is_err());
    }

    /// The set is closed on every level: unknown messages, unknown variants,
    /// unknown payload arms and malformed shapes never deserialize (the enum
    /// *is* the contract — a fifth message would be a new variant, not a new
    /// wire string).
    #[test]
    fn message_set_is_closed_on_every_level() {
        assert!(serde_json::from_str::<WebviewToShell>(UNKNOWN_MESSAGE).is_err());
        assert!(serde_json::from_str::<WebviewToShell>(UNKNOWN_FIFTH_MESSAGE).is_err());
        assert!(serde_json::from_str::<WebviewToShell>(BAD_CLIPBOARD_SHAPE).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(BAD_DIAGNOSTIC_KIND).is_err());
        assert!(
            serde_json::from_str::<ShellToWebview>(r#"{"render":{"state":"nonsense"}}"#).is_err()
        );
        assert!(serde_json::from_str::<ShellToWebview>(r#"{"render_payload":{}}"#).is_err());
    }

    /// C4 conformance, mirror half (architecture's conformance table row):
    /// the SAME payloads the Rust side parsed are handed to the TypeScript
    /// mirror under Node — six accepts must parse and re-serialize
    /// byte-identically, four out-of-contract payloads must be rejected.
    #[test]
    fn typescript_mirror_parses_the_same_payloads_round_trip() {
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("ipc-contract sits in the workspace root");
        let mirror = workspace
            .join("frontend")
            .join("contract")
            .join("messages.ts");
        let mirror = mirror.to_str().expect("utf-8 repository path");

        let mut samples: Vec<serde_json::Value> = Vec::new();
        for (direction, json) in ACCEPT_SAMPLES {
            samples.push(serde_json::json!({
                "direction": direction,
                "json": json,
                "expect": "accept",
            }));
        }
        for (direction, json) in [
            ("webview_to_shell", RENDER_DOCUMENT), // cross-channel
            ("webview_to_shell", UNKNOWN_MESSAGE),
            ("webview_to_shell", BAD_CLIPBOARD_SHAPE),
            ("shell_to_webview", BAD_DIAGNOSTIC_KIND),
        ] {
            samples.push(serde_json::json!({
                "direction": direction,
                "json": json,
                "expect": "reject",
            }));
        }
        let request = serde_json::json!({ "mirror": mirror, "samples": samples });

        let mut child = std::process::Command::new("node")
            .args(["--input-type=module", "-e", MIRROR_DRIVER])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("node must be on PATH — a documented gate prerequisite (system.md)");
        {
            use std::io::Write;
            let mut stdin = child.stdin.take().expect("stdin pipe");
            stdin
                .write_all(request.to_string().as_bytes())
                .expect("write the round-trip request");
        } // stdin closes here, ending the driver's input.
        let output = child.wait_with_output().expect("node mirror driver");
        assert!(
            output.status.success(),
            "mirror round-trip failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let summary: serde_json::Value =
            serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
                panic!("driver output unusable ({error}): {:?}", output.stdout)
            });
        assert_eq!(summary["accepted"], 6, "{summary}");
        assert_eq!(summary["rejected"], 4, "{summary}");
    }
}
