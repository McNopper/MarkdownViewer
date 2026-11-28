//! ipc-contract — the five messages crossing the shell ⇄ webview boundary
//! (architecture component C4; design DS-003, DS-009 and AR-1).
//!
//! **Types only, serde only, no behavior (D6).** Nothing else lives here: no
//! mapping function, no reference to mdcore — DS-001's payload-in-contract
//! split means `RenderPayload` is *owned* by this crate while mdcore emits its
//! plain `RenderedDocument`, and the shell converts between them in exactly one
//! function (its `to_payload`, part 2b). The crate's manifest declares serde
//! and nothing else, so D6 stays a reviewable manifest claim.
//!
//! **The message set is closed at FIVE** (architecture's C4 row — three
//! messages before O8's copy round, four since it, **five since AR-1's grant
//! (T-039)**: `OpenDialog` is the fifth; DS-009 added `WriteClipboard` as the
//! fourth). One event channel per direction, and each direction enum *is* the
//! complete set of that direction. DS-020 widened the `render` message's
//! **shape** — its payload is now `RenderView` (document + view state) — and
//! added no variant; AR-1 added exactly one field-less variant, so the count
//! is FIVE and each channel still carries exactly the messages listed here:
//!
//! ```text
//! channel "shell-to-webview":  ShellToWebview::Render(RenderView)
//!                              RenderView { payload: Option<RenderPayload>, view: ViewSettings }
//!                              ViewSettings { layout: LayoutMode, zoom: Option<ZoomCommand> }
//!                                layout wire: "infinite" | "a4_portrait" | "a4_landscape" (DS-023)
//!                                zoom wire:   "in" | "out" | "reset" — one-shot, menu-emitted (DS-022)
//! channel "webview-to-shell":  WebviewToShell::{Refresh, BlockError, WriteClipboard, OpenDialog}
//! ```
//!
//! **Wire spelling — snake_case variant names, serde's default (external)
//! tagging, pinned by the round-trip test.** Design C4 states the handoff from
//! architecture's interface level once: architecture names the messages
//! `write-clipboard` / `image-png` there; the wire form follows the convention
//! the set already uses (`block_error`-style snake_case), so the strings are
//! `render`, `refresh`, `block_error`, `write_clipboard`, `open_dialog`,
//! `text`, `image_png` —
//! plus the render envelope's field names `payload` / `view` / `layout` /
//! `zoom`, the layout vocabulary `infinite` / `a4_portrait` / `a4_landscape`
//! (DS-020's shape, widened by O26 → DS-023) and the one-shot zoom step
//! vocabulary `in` / `out` / `reset` (DS-022) — all pinned as samples).
//! `RenderPayload` is internally tagged on `state` (design:
//! "serde-tagged on `state`"). The canonical payloads, byte for byte:
//!
//! ```json
//! {"render":{"payload":{"state":"document","html":"…","diagnostics":[{"block":1,"kind":"unterminated_math"}]},"view":{"layout":"infinite"}}}
//! {"render":{"payload":{"state":"unreadable","kind":"permission_denied"},"view":{"layout":"infinite"}}}
//! {"render":{"payload":null,"view":{"layout":"a4_portrait"}}}
//! {"render":{"payload":null,"view":{"layout":"a4_portrait","zoom":"in"}}}
//! "refresh"
//! {"block_error":{"kind":"mermaid","position":3}}
//! {"write_clipboard":{"text":"$$\\int_0^1 x\\,dx$$"}}
//! {"write_clipboard":{"image_png":[137,80,78,71,13,10,26,10]}}
//! "open_dialog"
//! ```
//!
//! The third line is the **view-only update**: `payload: None` + `view` is
//! what the layout menu click emits — no document, no parse, no DOM swap
//! (design W12 step 3b / DS-020). The fourth line is the same view-only form
//! carrying DS-022's one-shot `zoom` step — the menu zoom entry's emission,
//! written only by that click and absent from every state delivery
//! (`skip_serializing_if`), so a re-render can never replay a stale step.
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

/// What the render channel's `payload` carries — serde-tagged on `state`: the
/// two things that can be presented, one message, one `present` entry (DS-004).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum RenderPayload {
    Document(DocumentPayload),
    Unreadable(ReadError),
}

/// FR-019's three layout modes — the shell-owned, menu-marked view value
/// (design C4 / DS-020, widened by O26 → DS-023): three enum strings on the
/// wire, never a path and never document content (C-003). The shell's View
/// menu marks one of these; the surface applies the one it receives (single
/// writer — the frontend keeps no layout store of its own). The wire
/// spelling is design's literal pin, spelled with an explicit
/// `#[serde(rename = …)]` per variant so it is never a derived-spelling
/// question (DS-023 (a)), and the settings record's legacy `"a4"` never
/// reaches this enum: that string is read record-side only (DS-023 (d)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutMode {
    #[serde(rename = "infinite")]
    Infinite,
    #[serde(rename = "a4_portrait")]
    A4Portrait,
    #[serde(rename = "a4_landscape")]
    A4Landscape,
}

/// DS-022's one-shot zoom step as it crosses: the **step** the menu asked
/// for, never a level — the shell never learns the scale (the page owns it
/// in `localStorage`), so it can only forward the direction of the request.
/// Wire `"in" | "out" | "reset"` (snake_case); it rides
/// [`ViewSettings::zoom`], written only by the menu click's emission and
/// never copied into a document render.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ZoomCommand {
    In,
    Out,
    Reset,
}

/// The `view` half of the render message: what the surface applies with every
/// render (design C4). It carries two kinds of thing since O23-O25 (DS-022's
/// three invariants): `layout` keeps its settled-state meaning (single writer
/// shell-side, replayed on every delivery), while `zoom` is the menu click's
/// one-shot **step** — `Option` + `skip_serializing_if`, so a state delivery
/// stays byte-identical to the pre-field wire and a stale step can never be
/// re-applied by a re-render or a file-watch refresh. The shell still never
/// learns the scale itself: only the direction the user asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewSettings {
    pub layout: LayoutMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<ZoomCommand>,
}

/// The render message's body — DS-020's shape change (design C4): `Some` =
/// present a document/error exactly as before; `None` = the **view-only
/// update** the layout menu click emits (`data-layout` flip with W15 step 4's
/// anchor rule, no swap, no file read, no parse — W12 step 3b) and, since
/// O23-O25, the menu zoom entry's emission carrying DS-022's one-shot
/// `view.zoom` step beside the unchanged `layout`; it works in `Empty` and
/// `Unreadable` states too. On the wire the shell always writes the `payload`
/// field explicitly — the view-only form spells it `null` — so every
/// sample carries it. What is true is that serde's `Option` would also accept
/// the field omitted (`None`; no `serde(default)` involved), while the
/// mirror's exact-key check fails closed on that omitted shape — the two
/// sides agree on every sample that actually crosses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderView {
    pub payload: Option<RenderPayload>,
    pub view: ViewSettings,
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

/// The `shell-to-webview` channel — one message: the render, whose payload
/// widened under DS-020 to [`RenderView`] (design C4's shape). ONE variant,
/// as before — only the shape below is what changed: every document
/// presentation rides it with `view`, and the layout menu's click rides it as
/// the `payload: None` view-only update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShellToWebview {
    Render(RenderView),
}

/// The `webview-to-shell` channel — the four messages: the explicit
/// re-open — the user's F5/Ctrl+R **or** the bridge's post-subscription
/// startup request (design C3's presentation gate fix; same variant, same
/// wire spelling), FR-007's block-error report, O8's fourth crossing message
/// (DS-009), and — since AR-1's grant (T-039) — the field-less fifth
/// `OpenDialog` FR-001's keyboard route emits. Closed set: five messages,
/// no sixth message exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebviewToShell {
    /// The re-open trigger — F5/Ctrl+R or the startup request; both answered
    /// by the shell's one state-derived `Refresh` arm.
    Refresh,
    BlockError(BlockError),
    WriteClipboard(ClipboardWrite),
    /// AR-1's granted fifth variant (T-039), field-less by decision: the
    /// bridge's Ctrl+O / Cmd+O chord emits `"open_dialog"` (a bare string on
    /// the wire, like `Refresh`) and the shell runs the SAME dialog flow
    /// File→Open runs — DS-006 unchanged: the dialog, the filter and the
    /// path all stay shell-side, so C4's no-path rule holds and the
    /// two-entry capability floor is untouched.
    OpenDialog,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    // ------------------------------------------------------------------
    // The canonical sample set — design's Verifiability round-trip row, as
    // re-based by AR-1's grant (T-039): "the sample set is all five
    // messages", webview→shell's five accepts (the four of DS-020's round
    // unchanged — `refresh`, `block_error`, `write_clipboard` with both
    // `text` and `image_png` — plus `"open_dialog"`, the field-less fifth),
    // shell→webview's five on the render wire — `payload: Some` over both
    // `RenderPayload` arms (the crate's own "plus both `RenderPayload`
    // arms" rule, spent by nothing here), the `payload: None` view-only
    // update, its `a4_landscape` twin (every layout value crosses
    // byte-exactly once) and DS-022's zoom-carrying view-only form —
    // **ten accepts**, with **seven Node rejects / nine Rust closed-set
    // asserts** below (the endpoint of DS-023 (e): DS-022's `zoom` field and
    // O26's widened layout vocabulary land in ONE motion, so the tree never
    // holds the intermediate nine/six/eight). These
    // literals are the wire contract:
    // every spelling below (`render`, `refresh`, `block_error`,
    // `write_clipboard`, `open_dialog`, `text`, `image_png`, `payload`,
    // `view`, `layout`, `zoom`,
    // `infinite`, `a4_portrait`, `a4_landscape`, `in`, `state`,
    // `document`, `unreadable`, …) is design C4's
    // pinned snake_case.
    // ------------------------------------------------------------------
    const RENDER_DOCUMENT: &str = r#"{"render":{"payload":{"state":"document","html":"<p>hi</p>\n","diagnostics":[{"block":1,"kind":"unterminated_math"}]},"view":{"layout":"infinite"}}}"#;
    const RENDER_UNREADABLE: &str = r#"{"render":{"payload":{"state":"unreadable","kind":"permission_denied"},"view":{"layout":"infinite"}}}"#;
    /// DS-020's view-only update — the form the layout menu click emits
    /// (W12 step 3b): no payload, the portrait value of O26's widened
    /// vocabulary (`a4_landscape` in the sample below, `infinite` in the
    /// payload-carrying samples) — every layout value crosses byte-exactly
    /// once (DS-023 (c)'s "both arms spent by nothing" discipline applied to
    /// a flat enum).
    const RENDER_VIEW_ONLY: &str = r#"{"render":{"payload":null,"view":{"layout":"a4_portrait"}}}"#;
    /// DS-023 (c)'s NEW accept — the landscape view-only form, so all THREE
    /// layout values cross byte-exactly (portrait above, infinite in both
    /// payload-carrying samples, landscape here).
    const RENDER_VIEW_ONLY_LANDSCAPE: &str =
        r#"{"render":{"payload":null,"view":{"layout":"a4_landscape"}}}"#;
    /// DS-022's NEW accept — the zoom-carrying view-only form the menu zoom
    /// entry emits: `layout` delivered unchanged beside the one-shot step,
    /// the field's ONLY accept shape (every state delivery omits `zoom`
    /// entirely — `skip_serializing_if`).
    const RENDER_VIEW_ONLY_ZOOM: &str =
        r#"{"render":{"payload":null,"view":{"layout":"a4_portrait","zoom":"in"}}}"#;
    const REFRESH: &str = "\"refresh\"";
    const BLOCK_ERROR: &str = r#"{"block_error":{"kind":"mermaid","position":3}}"#;
    const WRITE_TEXT: &str = r#"{"write_clipboard":{"text":"$$\\int_0^1 x\\,dx$$"}}"#;
    const WRITE_IMAGE: &str = r#"{"write_clipboard":{"image_png":[137,80,78,71,13,10,26,10]}}"#;
    /// AR-1's granted fifth message (T-039): a bare string on the wire, like
    /// `Refresh` — the field-less `OpenDialog` the Ctrl+O chord emits.
    const OPEN_DIALOG: &str = "\"open_dialog\"";

    /// Out-of-contract payloads: unknown message, cross-channel message,
    /// unknown enum arms, wrong payload shape — and, since DS-020, the new
    /// `view.layout` vocabulary — the closed set refuses them. The two
    /// render rejects are **re-shaped, not left alone**: each now carries a
    /// valid `payload` + `view` envelope and fails on its INTENDED fault
    /// (kind / state tag), never on a field the shape change removed.
    const UNKNOWN_MESSAGE: &str = r#""open""#;
    /// Named when a fifth message was still new (kept as written — AR-1
    /// "touches neither reject"): the granted fifth is the bare string
    /// `"open_dialog"`, so this OBJECT form stays out-of-contract.
    const UNKNOWN_FIFTH_MESSAGE: &str = r#"{"open":null}"#;
    const BAD_DIAGNOSTIC_KIND: &str = r#"{"render":{"payload":{"state":"document","html":"x","diagnostics":[{"block":0,"kind":"mystery"}]},"view":{"layout":"infinite"}}}"#;
    const BAD_CLIPBOARD_SHAPE: &str = r#"{"write_clipboard":{"clip":"x"}}"#;
    /// The new reject: `view.layout` off the three-string `infinite` /
    /// `a4_portrait` / `a4_landscape` vocabulary — cross-mirror, it fails on
    /// the layout string itself.
    const BAD_LAYOUT: &str = r#"{"render":{"payload":null,"view":{"layout":"nonsense"}}}"#;
    /// DS-022's new reject: `view.zoom` off the `in`/`out`/`reset`
    /// vocabulary — `layout` is valid here, so it fails on the zoom string
    /// alone (the field's whole point: a closed set on the field that
    /// widened).
    const BAD_ZOOM: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite","zoom":"nonsense"}}}"#;
    /// DS-023 (c)/(d)'s new reject: the legacy `"a4"` spelling is OFF THE
    /// WIRE vocabulary on both mirrors — it survives only as the settings
    /// record's read-side mapping (`settings.rs` restores it as
    /// `A4Portrait`; the record has history, the wire does not — a protocol
    /// that ships shell and webview together must not accept a string the
    /// TypeScript mirror refuses).
    const BAD_LEGACY_LAYOUT: &str = r#"{"render":{"payload":null,"view":{"layout":"a4"}}}"#;

    /// Ten accepts: five shell→webview on the render wire (both
    /// `RenderPayload` arms, the view-only update, its landscape twin and
    /// DS-022's zoom form) and the five
    /// webview→shell samples — the four unchanged ones plus AR-1's granted
    /// `open_dialog` (T-039).
    const ACCEPT_SAMPLES: [(&str, &str); 10] = [
        ("shell_to_webview", RENDER_DOCUMENT),
        ("shell_to_webview", RENDER_UNREADABLE),
        ("shell_to_webview", RENDER_VIEW_ONLY),
        ("shell_to_webview", RENDER_VIEW_ONLY_LANDSCAPE),
        ("shell_to_webview", RENDER_VIEW_ONLY_ZOOM),
        ("webview_to_shell", REFRESH),
        ("webview_to_shell", BLOCK_ERROR),
        ("webview_to_shell", WRITE_TEXT),
        ("webview_to_shell", WRITE_IMAGE),
        ("webview_to_shell", OPEN_DIALOG),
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
    /// the pinned one: both `RenderPayload` arms (inside `payload: Some`) plus
    /// DS-020's `payload: None` view-only form and its two O23-O25 widened
    /// siblings (the landscape value, DS-023; the zoom step, DS-022) on the
    /// render side, both `ClipboardWrite` variants and AR-1's `open_dialog`
    /// on the other — ten accepts, five messages (AR-1's grant, T-039).
    #[test]
    fn all_five_messages_round_trip_on_the_rust_side() {
        for sample in [
            RENDER_DOCUMENT,
            RENDER_UNREADABLE,
            RENDER_VIEW_ONLY,
            RENDER_VIEW_ONLY_LANDSCAPE,
            RENDER_VIEW_ONLY_ZOOM,
        ] {
            let message: ShellToWebview =
                serde_json::from_str(sample).expect("shell-to-webview sample must parse");
            assert_eq!(serde_json::to_string(&message).unwrap(), sample);
        }
        for sample in [REFRESH, BLOCK_ERROR, WRITE_TEXT, WRITE_IMAGE, OPEN_DIALOG] {
            let message: WebviewToShell =
                serde_json::from_str(sample).expect("webview-to-shell sample must parse");
            assert_eq!(serde_json::to_string(&message).unwrap(), sample);
        }

        // The five-message count in one assertion pair: each direction parses
        // its own enum and refuses the other direction's payloads — the
        // cross-channel sample rides the NEW render wire (it is the same
        // accept constant, re-cast by the shape change) and still fails on
        // DIRECTION, never on its shape.
        assert!(serde_json::from_str::<WebviewToShell>(RENDER_DOCUMENT).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(REFRESH).is_err());
    }

    /// The set is closed on every level — NINE asserts: unknown messages,
    /// unknown variants, unknown payload arms, malformed shapes, an
    /// off-vocabulary `view.layout`, an off-vocabulary `view.zoom` (DS-022)
    /// and the legacy `"a4"` wire spelling (DS-023) never deserialize (the enum
    /// *is* the contract — a sixth message would be a new variant, not a new
    /// wire string, and AR-1's granted fifth is the bare string
    /// `"open_dialog"`, which this object's shape is not). The render
    /// rejects carry a VALID `payload` + `view`
    /// envelope, so each fails for its intended fault: `kind: "mystery"`,
    /// the `state` tag, the `layout` vocabulary, the `zoom` vocabulary or the
    /// retired `"a4"` string — never because the shape change removed a field.
    #[test]
    fn message_set_is_closed_on_every_level() {
        assert!(serde_json::from_str::<WebviewToShell>(UNKNOWN_MESSAGE).is_err());
        assert!(serde_json::from_str::<WebviewToShell>(UNKNOWN_FIFTH_MESSAGE).is_err());
        assert!(serde_json::from_str::<WebviewToShell>(BAD_CLIPBOARD_SHAPE).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(BAD_DIAGNOSTIC_KIND).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(
            r#"{"render":{"payload":{"state":"nonsense"},"view":{"layout":"infinite"}}}"#
        )
        .is_err());
        assert!(serde_json::from_str::<ShellToWebview>(r#"{"render_payload":{}}"#).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(BAD_LAYOUT).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(BAD_ZOOM).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(BAD_LEGACY_LAYOUT).is_err());
    }

    /// C4 conformance, mirror half (architecture's conformance table row):
    /// the SAME payloads the Rust side parsed are handed to the TypeScript
    /// mirror under Node — ten accepts must parse and re-serialize
    /// byte-identically, seven out-of-contract payloads must be rejected
    /// (AR-1's grant adds the `open_dialog` accept; DS-022 adds the zoom
    /// accept + the `view.zoom` reject; DS-023 adds the landscape accept +
    /// the legacy-`"a4"` reject).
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
        // Seven rejects, each failing for its INTENDED fault on the new wire:
        // direction (cross-channel, re-cast), unknown message, clipboard
        // payload shape, diagnostic `kind`, the `view.layout` vocabulary,
        // the `view.zoom` vocabulary (DS-022) and the legacy `"a4"` layout
        // string (DS-023). The re-shaped unknown-state sample is Rust-only
        // (it has always sat in `message_set_is_closed_on_every_level`,
        // never here).
        for (direction, json) in [
            ("webview_to_shell", RENDER_DOCUMENT), // cross-channel, on the new render wire
            ("webview_to_shell", UNKNOWN_MESSAGE),
            ("webview_to_shell", BAD_CLIPBOARD_SHAPE),
            ("shell_to_webview", BAD_DIAGNOSTIC_KIND), // valid payload + view; fails on `kind`
            ("shell_to_webview", BAD_LAYOUT),          // fails on `view.layout` vocabulary
            ("shell_to_webview", BAD_ZOOM),            // fails on `view.zoom` vocabulary
            ("shell_to_webview", BAD_LEGACY_LAYOUT),   // the retired `"a4"` wire spelling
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
        assert_eq!(summary["accepted"], 10, "{summary}");
        assert_eq!(summary["rejected"], 7, "{summary}");
    }
}
