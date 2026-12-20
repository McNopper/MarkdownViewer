//! ipc-contract — the ten messages crossing the shell ⇄ webview boundary
//! (architecture component C4; design DS-003, DS-009, DS-027, DS-031 and
//! AR-1/AR-3/AR-4/AR-8/AR-10).
//!
//! **Types only, serde only, no behavior (D6).** Nothing else lives here: no
//! mapping function, no reference to mdcore — DS-001's payload-in-contract
//! split means `RenderPayload` is *owned* by this crate while mdcore emits its
//! plain `RenderedDocument`, and the shell converts between them in exactly one
//! function (its `to_payload`, part 2b). The crate's manifest declares serde
//! and nothing else, so D6 stays a reviewable manifest claim.
//!
//! **The message set is closed at NINE** (architecture's C4 row - three
//! messages before O8's copy round, four since it, **five since AR-1's grant
//! (T-039)**: `OpenDialog` is the fifth; DS-009 added `WriteClipboard` as the
//! fourth - **seven since AR-3's grant (T-079, `26bbdc2`)**: `Back` and
//! `CloseDocument` are the sixth and seventh - **eight since AR-4's grant
//! (T-095, O41's tab contract)**: `TabAction` is the eighth, the strip's
//! activate/close ask, payloaded with an ORDINAL only - and **nine since
//! AR-8's grant (O47, FR-045)**: `Forward` is the ninth, the field-less
//! Back sibling). One event channel per
//! direction, and each direction enum *is* the complete set of that
//! direction. DS-020 widened the `render` message's **shape** - its payload
//! is now `RenderView` (document + view state) - and added no variant; AR-1,
//! AR-3, AR-4 and AR-8 each added one variant, so the count is NINE and each
//! channel still carries exactly the messages listed here:
//!
//! ```text
//! channel "shell-to-webview":  ShellToWebview::Render(RenderView)
//!                              RenderView { payload: Option<RenderPayload>, view: ViewSettings }
//!                              RenderPayload: Document | Unreadable | Empty   // O36's third arm (DS-027): {"state":"empty"}
//!                              ViewSettings { layout: LayoutMode, zoom: Option<ZoomCommand>,
//!                                action: Option<ViewAction>,       // DS-027 (O36) — one-shot
//!                                fit_width: Option<FitCommand>,    // DS-027 (O36) — one-shot
//!                                drag: Option<DragCommand> }       // DS-027 (O36) — one-shot
//!                                layout wire: "infinite" | "a4_portrait" | "a4_landscape" (DS-023)
//!                                zoom wire:   "in" | "out" | "reset" — one-shot, menu-emitted (DS-022)
//!                                action wire: "open_find" | "select_all" | "copy" — one-shot, Edit menu (DS-027)
//!                                fit_width wire: "on" | "off" — one-shot, View menu (DS-027)
//!                                drag wire:   "enter" | "leave" — one-shot, drag arms (DS-027)
//! channel "webview-to-shell":  WebviewToShell::{Refresh, BlockError, WriteClipboard, OpenDialog,
//!                                               Back, CloseDocument,       // AR-3's sixth/seventh (T-079), field-less
//!                                               TabAction}                 // AR-4's eighth (T-095): { action, tab }
//! ```
//!
//! **Wire spelling — snake_case variant names, serde's default (external)
//! tagging, pinned by the round-trip test.** Design C4 states the handoff from
//! architecture's interface level once: architecture names the messages
//! `write-clipboard` / `image-png` there; the wire form follows the convention
//! the set already uses (`block_error`-style snake_case), so the strings are
//! `render`, `refresh`, `block_error`, `write_clipboard`, `open_dialog`,
//! `back`, `close_document`, `tab_action`,
//! `text`, `image_png` —
//! plus the render envelope's field names `payload` / `view` / `layout` /
//! `zoom` / `action` / `fit_width` / `drag`, the layout vocabulary `infinite`
//! / `a4_portrait` / `a4_landscape`
//! (DS-020's shape, widened by O26 → DS-023) and the one-shot vocabularies
//! `in` / `out` / `reset` (DS-022), `open_find` / `select_all` / `copy`,
//! `on` / `off`, `enter` / `leave` (DS-027) — all pinned as samples).
//! `RenderPayload` is internally tagged on `state` (design:
//! "serde-tagged on `state`"). The canonical payloads, byte for byte:
//!
//! ```json
//! {"render":{"payload":{"state":"document","html":"…","diagnostics":[{"block":1,"kind":"unterminated_math"}]},"view":{"layout":"infinite"}}}
//! {"render":{"payload":{"state":"unreadable","kind":"permission_denied"},"view":{"layout":"infinite"}}}
//! {"render":{"payload":{"state":"empty"},"view":{"layout":"infinite"}}}
//! {"render":{"payload":null,"view":{"layout":"a4_portrait"}}}
//! {"render":{"payload":null,"view":{"layout":"a4_portrait","zoom":"in"}}}
//! {"render":{"payload":null,"view":{"layout":"infinite","action":"open_find"}}}
//! {"render":{"payload":null,"view":{"layout":"infinite","action":"select_all"}}}
//! {"render":{"payload":null,"view":{"layout":"infinite","action":"copy"}}}
//! {"render":{"payload":null,"view":{"layout":"infinite","fit_width":"on"}}}
//! {"render":{"payload":null,"view":{"layout":"infinite","fit_width":"off"}}}
//! {"render":{"payload":null,"view":{"layout":"infinite","drag":"enter"}}}
//! {"render":{"payload":null,"view":{"layout":"infinite","drag":"leave"}}}
//! "refresh"
//! {"block_error":{"kind":"mermaid","position":3}}
//! {"write_clipboard":{"text":"$$\\int_0^1 x\\,dx$$"}}
//! {"write_clipboard":{"image_png":[137,80,78,71,13,10,26,10]}}
//! "open_dialog"
//! "back"
//! "close_document"
//! ```
//!
//! The `payload: null` line is the **view-only update**: `payload: None` +
//! `view` is
//! what the layout menu click emits — no document, no parse, no DOM swap
//! (design W12 step 3b / DS-020). The fourth line is the same view-only form
//! carrying DS-022's one-shot `zoom` step — the menu zoom entry's emission,
//! written only by that click and absent from every state delivery
//! (`skip_serializing_if`), so a re-render can never replay a stale step.
//! The three `action` lines (Edit → Find / Select All / Copy), the two
//! `fit_width` lines (View → Fit Width) and the two `drag` lines (the
//! drag Enter/Leave acknowledgment) are DS-027's O36 one-shot fields — same
//! invariants as `zoom`: written only by their own emitter, absent from every
//! state delivery, never replayed. The `{"state":"empty"}` line is
//! DS-027's third `RenderPayload` arm (File → Close's empty re-present).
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
    /// AR-7 (the FR-022 defect disposition, AC-053): the heading id to land
    /// on after the paint - the fragment half of a `page.md#section` link,
    /// split in the shell's marker route and carried here. Absent = no jump
    /// (`skip_serializing_if`; `serde(default)` keeps every pre-AR-7 payload
    /// valid); an id the document lacks is one log line page-side, never an
    /// error. An envelope widening, not a message - the count stands at
    /// EIGHT.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<String>,
}

/// What the render channel's `payload` carries — serde-tagged on `state`: the
/// three things that can be presented, one message, one `present` entry (DS-004,
/// the third arm added by DS-027 for O36 item 23: the close arm's empty
/// re-present, wire `{"state":"empty"}`, no fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum RenderPayload {
    Document(DocumentPayload),
    Unreadable(ReadError),
    /// DS-027's third arm (O36 item 23): the close-to-empty re-present —
    /// a settled presentation like the other two, not a command.
    Empty,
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

/// DS-027's one-shot Edit-menu action (O36 items 5/22): the menu's reach into
/// the page's find bar and selection. Wire `"open_find" | "select_all" |
/// "copy"`; it rides [`ViewSettings::action`], written only by the Edit-menu
/// click's emission, absent from every state delivery
/// (`skip_serializing_if`), so a re-render can never replay it. The copy half
/// *returns* through [`WebviewToShell::WriteClipboard`] — the action is
/// envelope-out, message-back (FR-017's widening paragraph).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewAction {
    OpenFind,
    SelectAll,
    Copy,
}

/// DS-027's one-shot fit-width command (O36 item 18): explicit `On`/`Off`
/// rather than a toggle, so the menu command is idempotent and each value
/// crosses byte-exactly once (DS-023 (c)'s discipline). Wire `"on" | "off"`;
/// it rides [`ViewSettings::fit_width`], written only by the Fit Width menu
/// click — the page applies the CSS, the shell keeps the mark's session copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FitCommand {
    On,
    Off,
}

/// DS-027's one-shot drag acknowledgment (O36 item 24, branch A): the shell's
/// `DragDropEvent::Enter`/`Leave`/`Drop` arms carry the state through the
/// existing render envelope. Wire `"enter" | "leave"` (`Drop` emits `leave`);
/// it rides [`ViewSettings::drag`], written only by those arms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DragCommand {
    Enter,
    Leave,
}

/// The `view` half of the render message: what the surface applies with every
/// render (design C4). It carries two kinds of thing since O23-O25 (DS-022's
/// three invariants): `layout` keeps its settled-state meaning (single writer
/// shell-side, replayed on every delivery), while `zoom` is the menu click's
/// one-shot **step** — `Option` + `skip_serializing_if`, so a state delivery
/// stays byte-identical to the pre-field wire and a stale step can never be
/// re-applied by a re-render or a file-watch refresh. Since O36 (DS-027) three
/// more one-shot fields ride the same envelope with `zoom`'s invariants
/// applied verbatim — `action` (the Edit menu's reach, items 5/22),
/// `fit_width` (View → Fit Width, item 18) and `drag` (the drag
/// acknowledgment, item 24): each is written only by the emission that asks
/// for it, absent from every state delivery and from every document render,
/// never replayed. Envelope widening, never a message: the variant set does
/// not move. The shell still never learns the scale itself: only the
/// direction the user asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewSettings {
    pub layout: LayoutMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoom: Option<ZoomCommand>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<ViewAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit_width: Option<FitCommand>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drag: Option<DragCommand>,
    /// O44 / FR-042 / AR-6 — the remote-content policy as STATE (it rides
    /// every document delivery like `layout`, absent from the one-shot
    /// view-only emissions): `true` = the page STRIPS remote image srcs
    /// before they can load (the delivery default, secure by default);
    /// `false` = remote images render natively. The page enforces the
    /// strip; the shell holds the policy (no path, no message growth).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_remote_images: Option<bool>,
}

/// The render message's body — DS-020's shape change (design C4): `Some` =
/// present a document/error exactly as before; `None` = the **view-only
/// update** the layout menu click emits (`data-layout` flip with W15 step 4's
/// anchor rule, no swap, no file read, no parse — W12 step 3b) and, since
/// O23-O25, the menu zoom entry's emission carrying DS-022's one-shot
/// `view.zoom` step beside the unchanged `layout` — and, since O36, the
/// Edit-menu `view.action`, Fit Width `view.fit_width` and drag `view.drag`
/// one-shot emissions (DS-027, all three `skip_serializing_if` like `zoom`);
/// it works in `Empty` and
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
    /// AR-4 ruling 1 (since O41): the TAB LIST rides every state delivery —
    /// `Some` on document renders and the empty re-present (the page renders
    /// the strip from it), `None` on the one-shot view-only emissions
    /// (`skip_serializing_if`: their wire stays byte-identical to the
    /// pre-tabs shape), and `Some([])` on the close-to-empty transition so
    /// the strip hides. Inside the one message — the variant set does not
    /// move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tabs: Option<Vec<TabInfo>>,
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

/// AR-4's granted eighth message's vocabulary (T-095, DS-031(c)): exactly
/// two actions — activate a tab, close a tab. Off-vocabulary strings fail
/// closed on both mirrors (the round-trip's reject pins it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TabActionKind {
    Activate,
    Close,
}

/// The payload of the eighth crossing message — the tab strip's ask.
/// `tab` is the shell-assigned tab ORDINAL: a session-stable Vec index, a
/// display id, NEVER a path and never path-shaped (C4's no-path rule as
/// AR-4 bounded it: labels cross as file names inside `render`, ordinals
/// cross here). u32 on the wire, mirrored as `number`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabAction {
    pub action: TabActionKind,
    pub tab: u32,
}

/// The tab list the render message carries (AR-4 ruling 1 — the payload is
/// the state-sync channel, the way AR-2's view-state carry/apply rode it):
/// one entry per open tab, written on every STATE delivery (a document
/// render or the empty re-present) and absent from the one-shot view-only
/// emissions. `label` is the FILE NAME only — never a directory component,
/// never a path (AR-4's bound); `tab` is the same session-stable ordinal
/// `tab_action` names; `active` marks the tab whose document the paired
/// payload displays. The page renders the strip from this list — it is the
/// shell's single truth (no optimistic page-side removal, DS-031(b)).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabInfo {
    pub tab: u32,
    pub label: String,
    pub active: bool,
    /// AR-8's widening (O47, FR-045): the ACTIVE tab's history depths - the
    /// visible Back/Forward BUTTONS' enablement is the page's data (the
    /// native menu's enablement stays shell-side). Required numbers: the
    /// shell always knows them (0 = nothing to step to). Display data,
    /// never a path (C4's bound).
    pub back: u32,
    pub forward: u32,
    /// AR-5's bounded grant (T-105, O42 / FR-039): the tab's full path as
    /// DISPLAY text for the hover tooltip. `Option` because AR-5's guard is
    /// literal - "optional on the wire (absent = no tooltip text, never an
    /// error)" - so the pre-O42 sample round-trips byte-identically while the
    /// shell always writes `Some` (DS-032 (a)). Display-only: the page never
    /// stores or keys it (AR-5 guard (1)); a non-string fails the mirror
    /// closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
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

/// The `webview-to-shell` channel — nine of the ten messages (the shell's
/// `render` completes the set): the explicit
/// re-open — the user's F5/Ctrl+R **or** the bridge's post-subscription
/// startup request (design C3's presentation gate fix; same variant, same
/// wire spelling), FR-007's block-error report, O8's fourth crossing message
/// (DS-009), — since AR-1's grant (T-039) — the field-less fifth
/// `OpenDialog` FR-001's keyboard route emits, — since AR-3's grant
/// (T-079, `26bbdc2`) — the field-less sixth `Back` (FR-031's Alt+← chord)
/// and seventh `CloseDocument` (FR-032's Ctrl+W chord), — since AR-4's
/// grant (T-095, O41's tab contract) — the eighth `TabAction` (the strip's
/// activate/close ask, DS-031(c)'s spelling), — since AR-8's grant (O47,
/// FR-045) — the field-less ninth `Forward`, and — since AR-10's grant
/// (P1's browser-parity keys) — the field-less tenth `ReopenClosedTab`.
/// Closed set: ten messages, no eleventh message exists.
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
    /// AR-3's granted sixth variant (T-079), field-less: the bridge's
    /// `Alt+ArrowLeft` chord emits `"back"` (a bare string on the wire, like
    /// `Refresh`) and the shell re-runs the same state-derived history step
    /// File→Back runs — no path, no history entry crosses (FR-031's step),
    /// no capability entry.
    Back,
    /// AR-3's granted seventh variant (T-079), field-less: the bridge's
    /// Ctrl+W chord emits `"close_document"` and the shell re-runs the same
    /// close step File→Close runs — the document closes, the window stays
    /// (FR-032's ruling holds by construction: nothing about the window
    /// crosses).
    CloseDocument,
    /// AR-4's granted eighth variant (T-095, O41's tab contract): the tab
    /// strip's ask - activate a tab, or close one from its `×`. Payloaded
    /// because a background tab must be NAMED: `tab` is the shell-assigned
    /// ORDINAL (the tab's Vec index for the session) and `action` the
    /// two-value vocabulary - never a path, never content (C4's no-path
    /// bound, AR-4's ruling 2); out-of-range ordinals are logged and
    /// ignored shell-side, and `Close` runs the SAME `close_tab` step
    /// Ctrl+W and File→Close run (one primitive, three routes).
    TabAction(TabAction),
    /// AR-8's granted NINTH variant (O47, FR-045): field-less, the Back
    /// sibling - the `Alt+ArrowRight` chord, the File→Forward entry and the
    /// navbar's Forward button all emit `"forward"` (a bare string on the
    /// wire, like `Back`) and the shell runs the mirror history step
    /// (`open_forward`) on the ACTIVE tab's own stacks. No path and no
    /// history entry crosses (the stacks are shell memory per tab - the
    /// no-path rule holds by construction), no capability entry.
    Forward,
    /// AR-10's granted TENTH variant (P1's browser-parity keys):
    /// field-less, the `Back`/`Forward` family's third - the `Ctrl+Shift+T`
    /// chord emits `"reopen_closed_tab"` (a bare string on the wire) and the
    /// shell re-opens the most recently closed tab through the ONE open
    /// pipeline (`run_open` - so an already-open target activates its tab,
    /// never a duplicate). The closed-tab stack is shell memory (paths never
    /// cross - C4's no-path rule holds by construction), and an empty stack
    /// is the inert end: logged, no-op, never an error (the same defensive
    /// row `Back`'s empty history walks). Browser parity: "reopen closed
    /// tab" repeats - each press pops the next-most-recent close.
    ReopenClosedTab,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    // ------------------------------------------------------------------
    // The canonical sample set — design's Verifiability round-trip row, as
    // re-based by AR-1's grant (T-039), by DS-027's O36 widening (T-078),
    // by AR-3's grant (T-079), by AR-4's grant (T-095), by AR-8's grant
    // (O47) and by AR-10's grant (P1): architecture's C4 conformance row
    // pins "all ten messages",
    // webview→shell's eleven accepts (the four of DS-020's round unchanged —
    // `refresh`, `block_error`, `write_clipboard` with both `text` and
    // `image_png` — plus `"open_dialog"`, AR-1's field-less fifth, plus
    // `"back"` and `"close_document"`, AR-3's field-less sixth/seventh, plus
    // `tab_action` with both action values, AR-4's object-form eighth (T-095),
    // `forward`, AR-8's field-less ninth (O47), and `reopen_closed_tab`,
    // AR-10's field-less tenth (P1),
    // shell→webview's fifteen on the render wire - `payload: Some` over all
    // three `RenderPayload` arms (the crate's own "plus both `RenderPayload`
    // arms" rule, now spent by DS-027's `empty` third arm), the `payload:
    // None` view-only update, its `a4_landscape` twin (every layout value
    // crosses byte-exactly once), DS-022's zoom-carrying view-only form and
    // DS-027's seven one-shot field forms (`action` ×3, `fit_width` ×2,
    // `drag` ×2) - **twenty-six accepts** = DS-027's endpoint **18 accepts**
    // (13 shell→webview + 5 webview→shell, its exact table arithmetic)
    // **plus AR-3's two field-less accepts** (design: "the 18 / 10 / 12
    // endpoint plus the two field-less accepts that round adds") **plus
    // AR-4's two `tab_action` accepts and its tab-list state accept**
    // (T-095) **plus O42's `path`-sibling tabs accept** (AR-5, T-105: 15
    // shell→webview + 9 webview→shell = 24) plus AR-8's one (`forward`)
    // plus AR-10's one (`reopen_closed_tab`) = 26, with
    // **twelve Node rejects / fourteen Rust closed-set asserts** below (the
    // endpoint of DS-023 (e) + DS-027's one motion: three one-shot-field
    // vocabulary rejects join the seven, and AR-4's `action` vocabulary
    // reject joins those; the tree never holds an
    // intermediate). These
    // literals are the wire contract:
    // every spelling below (`render`, `refresh`, `block_error`,
    // `write_clipboard`, `open_dialog`, `back`, `close_document`,
    // `tab_action`, `text`,
    // `image_png`, `payload`, `view`, `layout`, `zoom`, `action`,
    // `fit_width`, `drag`, `activate`, `close`, `tab`, `tabs`, `label`,
    // `active`, `anchor`,
    // `infinite`, `a4_portrait`, `a4_landscape`, `in`, `state`,
    // `document`, `unreadable`, `empty`, …) is design C4's
    // pinned snake_case.
    // ------------------------------------------------------------------
    const RENDER_DOCUMENT: &str = r#"{"render":{"payload":{"state":"document","html":"<p>hi</p>\n","diagnostics":[{"block":1,"kind":"unterminated_math"}],"anchor":"target"},"view":{"layout":"infinite"}}}"#;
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
    /// DS-027's third `RenderPayload` arm (O36 item 23): the close arm's
    /// empty re-present — `{"state":"empty"}`, no fields, one message, one
    /// `present` entry as before.
    const RENDER_EMPTY: &str =
        r#"{"render":{"payload":{"state":"empty"},"view":{"layout":"infinite"}}}"#;
    /// DS-027's one-shot `view.action` — the Edit-menu emissions, one accept
    /// per value (every value crosses byte-exactly once): `open_find` (item
    /// 5), `select_all` and `copy` (item 22).
    const RENDER_ACTION_OPEN_FIND: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite","action":"open_find"}}}"#;
    const RENDER_ACTION_SELECT_ALL: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite","action":"select_all"}}}"#;
    const RENDER_ACTION_COPY: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite","action":"copy"}}}"#;
    /// DS-027's one-shot `view.fit_width` (item 18) — explicit `on`/`off`,
    /// one accept per value.
    const RENDER_FIT_WIDTH_ON: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite","fit_width":"on"}}}"#;
    const RENDER_FIT_WIDTH_OFF: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite","fit_width":"off"}}}"#;
    /// DS-027's one-shot `view.drag` (item 24, branch A) — `enter`/`leave`,
    /// one accept per value.
    const RENDER_DRAG_ENTER: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite","drag":"enter"}}}"#;
    const RENDER_DRAG_LEAVE: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite","drag":"leave"}}}"#;
    const REFRESH: &str = "\"refresh\"";
    const BLOCK_ERROR: &str = r#"{"block_error":{"kind":"mermaid","position":3}}"#;
    const WRITE_TEXT: &str = r#"{"write_clipboard":{"text":"$$\\int_0^1 x\\,dx$$"}}"#;
    const WRITE_IMAGE: &str = r#"{"write_clipboard":{"image_png":[137,80,78,71,13,10,26,10]}}"#;
    /// AR-1's granted fifth message (T-039): a bare string on the wire, like
    /// `Refresh` — the field-less `OpenDialog` the Ctrl+O chord emits.
    const OPEN_DIALOG: &str = "\"open_dialog\"";
    /// AR-3's granted sixth message (T-079): a bare string on the wire, like
    /// `Refresh` — the field-less `Back` the Alt+← chord emits.
    const BACK: &str = "\"back\"";
    /// AR-3's granted seventh message (T-079): a bare string on the wire -
    /// the field-less `CloseDocument` the Ctrl+W chord emits.
    const CLOSE_DOCUMENT: &str = "\"close_document\"";
    /// AR-8's granted ninth message (O47, FR-045): a bare string on the
    /// wire - the field-less `Forward` the Alt+ArrowRight chord, the
    /// File→Forward entry and the navbar's Forward button emit.
    const FORWARD: &str = "\"forward\"";
    /// AR-10's granted tenth message (P1's browser-parity keys, T-167): a
    /// bare string on the wire - the field-less `ReopenClosedTab` the
    /// Ctrl+Shift+T chord emits (browser parity: "reopen closed tab").
    const REOPEN_CLOSED_TAB: &str = "\"reopen_closed_tab\"";
    /// AR-4's granted eighth message (T-095): an OBJECT form on the wire —
    /// the tab strip's asks, one accept per action value (DS-031(c)).
    const TAB_ACTION_ACTIVATE: &str = r#"{"tab_action":{"action":"activate","tab":1}}"#;
    const TAB_ACTION_CLOSE: &str = r#"{"tab_action":{"action":"close","tab":0}}"#;
    /// AR-4 ruling 1's accept: a STATE delivery carrying the tab list — two
    /// entries, one active, labels as file names (never paths).
    const RENDER_TABS: &str = r#"{"render":{"payload":{"state":"document","html":"<p>x</p>","diagnostics":[]},"view":{"layout":"infinite"},"tabs":[{"tab":0,"label":"a.md","active":false,"back":0,"forward":0},{"tab":1,"label":"b.md","active":true,"back":1,"forward":2}]}}"#;
    /// O42 / AR-5's accept (T-105): the tabs sample's SIBLING carrying the
    /// optional `path` display field (DS-032 (a) - the shell's real shape:
    /// `Some` on every state delivery).
    const RENDER_TABS_PATH: &str = r#"{"render":{"payload":{"state":"document","html":"<p>x</p>","diagnostics":[]},"view":{"layout":"infinite"},"tabs":[{"tab":0,"label":"a.md","active":false,"back":0,"forward":0,"path":"docs/notes/a.md"},{"tab":1,"label":"b.md","active":true,"back":2,"forward":0,"path":"docs/notes/nested/b.md"}]}}"#;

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
    /// DS-027's three new rejects — one per new vocabulary: `action`
    /// (`"nonsense"`), `fit_width` (`"toggle_now"`) and `drag` (`"hover"`) —
    /// each carries a valid `layout`, so it fails on ITS OWN string alone
    /// (DS-022's re-shaping rule applied to the O36 fields).
    const BAD_ACTION: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite","action":"nonsense"}}}"#;
    const BAD_FIT_WIDTH: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite","fit_width":"toggle_now"}}}"#;
    const BAD_DRAG: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite","drag":"hover"}}}"#;
    /// AR-4's new reject: the eighth message's `action` vocabulary —
    /// `tab` is valid here (a plain u32), so it fails on the action string
    /// alone (DS-022's re-shaping rule applied to `tab_action`).
    const BAD_TAB_ACTION: &str = r#"{"tab_action":{"action":"nonsense","tab":1}}"#;
    /// AR-4's tab-list shape reject: a `TabInfo` entry missing `label` and
    /// `active` — fails on both mirrors for the SAME intended fault.
    const BAD_TABS: &str =
        r#"{"render":{"payload":null,"view":{"layout":"infinite"},"tabs":[{"tab":0}]}}"#;

    /// Twenty-six accepts: fifteen shell→webview on the render wire (all three
    /// `RenderPayload` arms, the view-only update, its landscape twin, DS-022's
    /// zoom form, DS-027's seven one-shot field forms, AR-4's tab-list
    /// state delivery and O42's `path`-sibling tabs delivery) and the eleven
    /// webview→shell samples — the five unchanged ones plus AR-3's granted
    /// `back` / `close_document` (T-079) plus AR-4's granted `tab_action`
    /// with both action values (T-095) plus AR-8's granted `forward` (O47)
    /// plus AR-10's granted `reopen_closed_tab` (P1). The arithmetic is
    /// DS-027's table (18 = 13 + 5) plus AR-3's two field-less accepts plus
    /// AR-4's two plus AR-4's one tab-list accept plus O42's one
    /// path-sibling accept plus AR-8's one plus AR-10's one field-less
    /// accept.
    const ACCEPT_SAMPLES: [(&str, &str); 26] = [
        ("shell_to_webview", RENDER_DOCUMENT),
        ("shell_to_webview", RENDER_UNREADABLE),
        ("shell_to_webview", RENDER_EMPTY),
        ("shell_to_webview", RENDER_VIEW_ONLY),
        ("shell_to_webview", RENDER_VIEW_ONLY_LANDSCAPE),
        ("shell_to_webview", RENDER_VIEW_ONLY_ZOOM),
        ("shell_to_webview", RENDER_ACTION_OPEN_FIND),
        ("shell_to_webview", RENDER_ACTION_SELECT_ALL),
        ("shell_to_webview", RENDER_ACTION_COPY),
        ("shell_to_webview", RENDER_FIT_WIDTH_ON),
        ("shell_to_webview", RENDER_FIT_WIDTH_OFF),
        ("shell_to_webview", RENDER_DRAG_ENTER),
        ("shell_to_webview", RENDER_DRAG_LEAVE),
        ("shell_to_webview", RENDER_TABS),
        ("shell_to_webview", RENDER_TABS_PATH),
        ("webview_to_shell", REFRESH),
        ("webview_to_shell", BLOCK_ERROR),
        ("webview_to_shell", WRITE_TEXT),
        ("webview_to_shell", WRITE_IMAGE),
        ("webview_to_shell", OPEN_DIALOG),
        ("webview_to_shell", BACK),
        ("webview_to_shell", FORWARD),
        ("webview_to_shell", CLOSE_DOCUMENT),
        ("webview_to_shell", TAB_ACTION_ACTIVATE),
        ("webview_to_shell", TAB_ACTION_CLOSE),
        ("webview_to_shell", REOPEN_CLOSED_TAB),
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
    /// the pinned one: all three `RenderPayload` arms (inside `payload: Some`)
    /// plus DS-020's `payload: None` view-only form and its two O23-O25
    /// widened siblings (the landscape value, DS-023; the zoom step, DS-022)
    /// plus DS-027's seven one-shot field forms on the render side, both
    /// `ClipboardWrite` variants, AR-1's `open_dialog`, AR-3's
    /// `back` / `close_document` and AR-4's `tab_action` (both action
    /// values) on the other - twenty-six accepts, ten
    /// messages (AR-1's grant, T-039; AR-3's, T-079; AR-4's, T-095).
    #[test]
    fn all_ten_messages_round_trip_on_the_rust_side() {
        for sample in [
            RENDER_DOCUMENT,
            RENDER_UNREADABLE,
            RENDER_EMPTY,
            RENDER_VIEW_ONLY,
            RENDER_VIEW_ONLY_LANDSCAPE,
            RENDER_VIEW_ONLY_ZOOM,
            RENDER_ACTION_OPEN_FIND,
            RENDER_ACTION_SELECT_ALL,
            RENDER_ACTION_COPY,
            RENDER_FIT_WIDTH_ON,
            RENDER_FIT_WIDTH_OFF,
            RENDER_DRAG_ENTER,
            RENDER_DRAG_LEAVE,
            RENDER_TABS,
            RENDER_TABS_PATH,
        ] {
            let message: ShellToWebview =
                serde_json::from_str(sample).expect("shell-to-webview sample must parse");
            assert_eq!(serde_json::to_string(&message).unwrap(), sample);
        }
        for sample in [
            REFRESH,
            BLOCK_ERROR,
            WRITE_TEXT,
            WRITE_IMAGE,
            OPEN_DIALOG,
            BACK,
            FORWARD,
            CLOSE_DOCUMENT,
            TAB_ACTION_ACTIVATE,
            TAB_ACTION_CLOSE,
            REOPEN_CLOSED_TAB,
        ] {
            let message: WebviewToShell =
                serde_json::from_str(sample).expect("webview-to-shell sample must parse");
            assert_eq!(serde_json::to_string(&message).unwrap(), sample);
        }

        // The eight-message count in one assertion pair: each direction parses
        // its own enum and refuses the other direction's payloads — the
        // cross-channel sample rides the NEW render wire (it is the same
        // accept constant, re-cast by the shape change) and still fails on
        // DIRECTION, never on its shape.
        assert!(serde_json::from_str::<WebviewToShell>(RENDER_DOCUMENT).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(REFRESH).is_err());
    }

    /// The set is closed on every level — FOURTEEN asserts: unknown messages,
    /// unknown variants, unknown payload arms, malformed shapes, an
    /// off-vocabulary `view.layout`, an off-vocabulary `view.zoom` (DS-022),
    /// the legacy `"a4"` wire spelling (DS-023), DS-027's three one-shot
    /// field vocabularies (`action`, `fit_width`, `drag`),
    /// AR-4's `tab_action.action` vocabulary and AR-4's tab-list shape
    /// (`TabInfo` missing fields) never deserialize
    /// (the enum *is* the contract — a ninth message would be a new
    /// variant, not a new
    /// wire string, and AR-1's granted fifth is the bare string
    /// `"open_dialog"`, which this object's shape is not). The render
    /// rejects carry a VALID `payload` + `view`
    /// envelope, so each fails for its intended fault: `kind: "mystery"`,
    /// the `state` tag, the `layout` vocabulary, the `zoom` vocabulary, the
    /// retired `"a4"` string or one of DS-027's three field strings —
    /// never because the shape change removed a field.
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
        assert!(serde_json::from_str::<ShellToWebview>(BAD_ACTION).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(BAD_FIT_WIDTH).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(BAD_DRAG).is_err());
        assert!(serde_json::from_str::<WebviewToShell>(BAD_TAB_ACTION).is_err());
        assert!(serde_json::from_str::<ShellToWebview>(BAD_TABS).is_err());
    }

    /// C4 conformance, mirror half (architecture's conformance table row):
    /// the SAME payloads the Rust side parsed are handed to the TypeScript
    /// mirror under Node - twenty-six accepts must parse and re-serialize
    /// byte-identically, twelve out-of-contract payloads must be rejected
    /// (AR-1's grant adds the `open_dialog` accept; DS-022 adds the zoom
    /// accept + the `view.zoom` reject; DS-023 adds the landscape accept +
    /// the legacy-`"a4"` reject; DS-027 adds the `empty` payload accept, the
    /// seven one-shot field accepts and the three field-vocabulary rejects;
    /// AR-3 adds the two field-less accepts — "rejects unchanged" there,
    /// since the new bare strings join a list the closed set already
    /// refuses everything outside of); AR-4 adds `tab_action`'s two accepts,
    /// its `action`-vocabulary reject, the tab-list state accept and the
    /// `TabInfo` shape reject (T-095).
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
        // Twelve rejects, each failing for its INTENDED fault on the new wire:
        // direction (cross-channel, re-cast), unknown message, clipboard
        // payload shape, diagnostic `kind`, the `view.layout` vocabulary,
        // the `view.zoom` vocabulary (DS-022), the legacy `"a4"` layout
        // string (DS-023), DS-027's three one-shot field vocabularies
        // (`action`, `fit_width`, `drag` — each with a valid `layout`, so
        // it fails on its own string alone) and AR-4's `tab_action.action`
        // vocabulary (a valid `tab`, so it fails on the action alone).
        // The re-shaped unknown-state
        // sample is Rust-only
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
            ("shell_to_webview", BAD_ACTION),          // fails on `view.action` vocabulary (DS-027)
            ("shell_to_webview", BAD_FIT_WIDTH),       // fails on `view.fit_width` vocabulary
            ("shell_to_webview", BAD_DRAG),            // fails on `view.drag` vocabulary
            ("webview_to_shell", BAD_TAB_ACTION),      // fails on `tab_action.action` (AR-4)
            ("shell_to_webview", BAD_TABS),            // fails on the TabInfo shape (AR-4)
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
        assert_eq!(summary["accepted"], 26, "{summary}");
        assert_eq!(summary["rejected"], 12, "{summary}");
    }
}
