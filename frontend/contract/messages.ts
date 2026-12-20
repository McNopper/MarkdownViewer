// ipc-contract — the TypeScript mirror of the eight crossing messages
// (architecture component C4; design DS-003 / DS-009 / DS-020 / DS-027 /
// DS-031; AR-1 / AR-3 / AR-4; D5's
// bridge-side import).
//
// This mirrors the Rust crate `ipc-contract` **variant-for-variant over the
// same wire JSON**: serde's externally tagged form with snake_case variant
// names, `RenderPayload` internally tagged on `state` (three arms since
// DS-027: `document` / `unreadable` / `empty`), the render message's
// DS-020 envelope (`{payload, view}` with `view.layout` in
// `infinite`/`a4_portrait`/`a4_landscape` since O26 — DS-023 — and the
// optional one-shot `view.zoom` step in `in`/`out`/`reset` since O23–O25
// — DS-022 — plus the optional one-shot `view.action` /
// `view.fit_width` / `view.drag` fields since O36 — DS-027)
// — the types below ARE the wire shapes (that is what makes this a mirror
// and not a second model).
// The parse functions are this side's serde: they accept exactly those shapes
// — every key, every tag, every arm, no extras — and throw on anything else,
// so drift on either side fails the round-trip test in `ipc-contract` (gate
// command 4, architecture's C4 conformance row).
//
// Types and parsing only: no behavior, no conversion, no Tauri (D4/D5 — the
// bridge imports this and hands the parsed value to `present` unchanged;
// DS-001's pass-through rule applies on this side too).

/// Document-order id of a block (Rust `BlockId = u32`).
export type BlockId = number;

export type BlockKind = "mermaid" | "math_inline" | "math_display";

export type DiagnosticKind = "unterminated_math";

export type ReadErrorKind = "missing" | "permission_denied" | "not_text_file" | "io";

export interface BlockDiagnostic {
  block: BlockId;
  kind: DiagnosticKind;
}

export interface DocumentPayload {
  html: string;
  diagnostics: BlockDiagnostic[];
  /** AR-7 (AC-053): the heading id to land on after the paint - the
   *  fragment half of a `page.md#section` link, split in the shell's
   *  marker route. Absent = no jump (`skip_serializing_if`). */
  anchor?: string;
}

export interface ReadError {
  kind: ReadErrorKind;
}

export interface BlockError {
  kind: BlockKind;
  position: BlockId;
}

/** serde `#[serde(tag = "state")]`: `{"state":"document", …}` /
 *  `{"state":"unreadable", …}` / `{"state":"empty"}` (DS-027's third arm —
 *  O36 item 23's close-to-empty re-present, no fields). */
export type RenderPayload =
  | ({ state: "document" } & DocumentPayload)
  | ({ state: "unreadable" } & ReadError)
  | { state: "empty" };

/** serde's explicit per-variant `#[serde(rename)]` (DS-023 (a)): `"infinite"`
 *  / `"a4_portrait"` / `"a4_landscape"` (design C4 / DS-020, widened by O26 —
 *  the pre-O26 pair `"infinite" | "a4"` is superseded; `"a4"` survives only as
 *  the settings record's read-side mapping and stays OFF this wire). */
export type LayoutMode = "infinite" | "a4_portrait" | "a4_landscape";

/** DS-022's one-shot zoom step (snake_case): the menu click's direction,
 *  never a level — the shell never learns the scale. */
export type ZoomCommand = "in" | "out" | "reset";

/** DS-027's one-shot Edit-menu action (O36 items 5/22) — the menu's reach
 *  into the page: open the find bar, select all, copy the selection. */
export type ViewAction = "open_find" | "select_all" | "copy";

/** DS-027's one-shot fit-width command (O36 item 18) — explicit on/off, never
 *  a toggle, so the menu command is idempotent. */
export type FitCommand = "on" | "off";

/** DS-027's one-shot drag acknowledgment (O36 item 24, branch A) — the
 *  shell's Enter/Leave arms (`Drop` emits `leave`). */
export type DragCommand = "enter" | "leave";

/** The `view` half of the render message — the shell-owned, menu-marked
 *  `layout` value the surface applies with every render, plus (since
 *  O23–O25) the optional one-shot `zoom` step the menu zoom entry emits
 *  (DS-022: still no scale crosses — only the direction) and (since O36)
 *  the three optional one-shot fields DS-027 adds — `action` (the Edit
 *  menu's reach), `fit_width` (View → Fit Width) and `drag` (the drag
 *  acknowledgment). Each is written only by its own emission and absent from
 *  every state delivery (`skip_serializing_if` on the Rust side), so the
 *  wire stays byte-identical to the pre-field shape whenever none was asked
 *  for. */
export interface ViewSettings {
  layout: LayoutMode;
  zoom?: ZoomCommand;
  action?: ViewAction;
  fit_width?: FitCommand;
  drag?: DragCommand;
  /** O44 / FR-042 / AR-6 — the remote-content policy as state: `true` =
   *  the page strips remote image srcs before they can load (the delivery
   *  default); `false` = remote images render natively. */
  block_remote_images?: boolean;
}

/** DS-020's render body: `payload` `Some` presents a document/error exactly
 *  as before; `null` is the **view-only update** the layout menu click emits
 *  (attribute flip + anchor re-scroll, no DOM swap). `tabs` (AR-4 ruling 1)
 *  is the optional tab list — present on every state delivery, absent from
 *  the one-shot view-only emissions. */
export interface RenderView {
  payload: RenderPayload | null;
  view: ViewSettings;
  tabs?: TabInfo[];
}

/** Externally tagged: `{"text": …}` / `{"image_png": [b…]}` (snake_case, bytes as a number array). */
export type ClipboardWrite = { text: string } | { image_png: number[] };

/** AR-4's granted eighth message's vocabulary (T-095, DS-031(c)): exactly
 *  two actions — activate a tab, close a tab; anything else fails closed. */
export type TabActionKind = "activate" | "close";

/** The payload of the eighth crossing message — the tab strip's ask. `tab`
 *  is the shell-assigned tab ORDINAL (session-stable Vec index): a display
 *  id, NEVER a path (C4's no-path bound as AR-4 wrote it). u32 ↔ number. */
export interface TabAction {
  action: TabActionKind;
  tab: number;
}

/** AR-4 ruling 1's tab-list entry (one per open tab, state deliveries only).
 *  `label` is the FILE NAME only — never a directory component, never a path;
 *  `tab` is the same ordinal `tab_action` names; `active` marks the tab the
 *  paired payload displays. */
export interface TabInfo {
  tab: number;
  label: string;
  active: boolean;
  /** AR-8 (O47 / FR-045): the tab's own history depths - the visible
   *  Back/Forward BUTTONS' enablement. Required numbers (the shell always
   *  knows them; 0 = nothing to step to). */
  back: number;
  forward: number;
  /** AR-5's bounded grant (T-105, O42 / FR-039): the full path as DISPLAY
   *  text for the hover tooltip. Optional on the wire (absent = no tooltip,
   *  never an error); a present value must be a string or the parse fails
   *  closed. Display-only: never stored, never keyed (AR-5 guard (1)). */
  path?: string;
}

/** The `shell-to-webview` channel — one message, its shape widened under
 *  DS-020 (`RenderView`); the variant count did not move. */
export type ShellToWebview = { render: RenderView };

/** The `webview-to-shell` channel — closed at ten since AR-10's grant
 *  (T-167): `block_error` / `write_clipboard` / `tab_action` are the object
 *  forms, and the
 *  bare strings are `refresh` (F5/Ctrl+R/startup), `open_dialog` (AR-1's
 *  field-less fifth), `back` (AR-3's sixth — the Alt+← chord) and
 *  `close_document` (AR-3's seventh — the Ctrl+W chord); `tab_action`
 *  (AR-4's eighth — the strip's `{action, tab}`) joins as the first
 *  payloaded ask since `write_clipboard`, `forward` (AR-8's ninth — the
 *  Alt+ArrowRight chord) and `reopen_closed_tab` (AR-10's tenth — the
 *  Ctrl+Shift+T chord, browser parity: "reopen closed tab") are the
 *  field-less siblings of `back`. */
export type WebviewToShell =
  | "refresh"
  | { block_error: BlockError }
  | { write_clipboard: ClipboardWrite }
  | "open_dialog"
  | "back"
  | "forward"
  | "close_document"
  | "reopen_closed_tab"
  | { tab_action: TabAction };

function fail(message: string): never {
  throw new Error(`ipc-contract: ${message}`);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** Exact key set — the wire shape admits no extra and no missing key. */
function exactKeys(value: Record<string, unknown>, keys: readonly string[]): boolean {
  return (
    Object.keys(value).length === keys.length &&
    keys.every((key) => Object.prototype.hasOwnProperty.call(value, key))
  );
}

function describe(value: unknown): string {
  try {
    return JSON.stringify(value) ?? String(value);
  } catch {
    return String(value);
  }
}

function checkBlockId(value: unknown, where: string): BlockId {
  if (typeof value !== "number" || !Number.isInteger(value) || value < 0 || value > 0xffffffff) {
    fail(`${where}: block id must be a u32, got ${describe(value)}`);
  }
  return value;
}

function checkBlockKind(value: unknown, where: string): BlockKind {
  if (value !== "mermaid" && value !== "math_inline" && value !== "math_display") {
    fail(`${where}: unknown block kind ${describe(value)}`);
  }
  return value;
}

function checkBlockDiagnostic(value: unknown): BlockDiagnostic {
  if (!isRecord(value) || !exactKeys(value, ["block", "kind"])) {
    fail(`block diagnostic must be {block, kind}, got ${describe(value)}`);
  }
  checkBlockId(value.block, "block diagnostic");
  if (value.kind !== "unterminated_math") {
    fail(`block diagnostic: unknown kind ${describe(value.kind)}`);
  }
  return value as unknown as BlockDiagnostic;
}

function checkRenderPayload(value: unknown): RenderPayload {
  if (!isRecord(value)) {
    fail(`render payload must be an object, got ${describe(value)}`);
  }
  if (value.state === "document") {
    // AR-7: `anchor` is OPTIONAL (absent = no jump) - the ALLOWED key set
    // grows by one, the required set does not.
    const keys = Object.keys(value);
    const required = ["state", "html", "diagnostics"];
    const allowed = ["state", "html", "diagnostics", "anchor"];
    if (!required.every((k) => keys.includes(k)) || keys.some((k) => !allowed.includes(k))) {
      fail(`document payload must be {state, html, diagnostics[, anchor]}, got ${describe(value)}`);
    }
    if (typeof value.html !== "string") {
      fail(`document payload: html must be a string, got ${describe(value.html)}`);
    }
    if (value.anchor !== undefined && typeof value.anchor !== "string") {
      fail(`document payload: anchor must be a string when present, got ${describe(value.anchor)}`);
    }
    if (!Array.isArray(value.diagnostics) || !value.diagnostics.every(checkBlockDiagnostic)) {
      fail(`document payload: diagnostics must be block diagnostics, got ${describe(value.diagnostics)}`);
    }
    return value as unknown as RenderPayload;
  }
  if (value.state === "unreadable") {
    if (!exactKeys(value, ["state", "kind"])) {
      fail(`unreadable payload must be {state, kind}, got ${describe(value)}`);
    }
    if (
      value.kind !== "missing" &&
      value.kind !== "permission_denied" &&
      value.kind !== "not_text_file" &&
      value.kind !== "io"
    ) {
      fail(`unreadable payload: unknown ReadErrorKind ${describe(value.kind)}`);
    }
    return value as unknown as RenderPayload;
  }
  if (value.state === "empty") {
    // DS-027's third arm (O36 item 23): `{"state":"empty"}` — no fields.
    if (!exactKeys(value, ["state"])) {
      fail(`empty payload must be {state}, got ${describe(value)}`);
    }
    return value as unknown as RenderPayload;
  }
  return fail(`render payload: unknown state ${describe(value.state)}`);
}

/** `ViewSettings` — `layout` plus any subset of the ONE-SHOT fields (since
 *  O23–O25 `zoom`, since O36 `action` / `fit_width` / `drag`); any other key
 *  set, layout string or field vocabulary fails closed. The shell never
 *  writes a one-shot field as `null` — an explicit `null` reaches the
 *  vocabulary check below and is refused here while Rust's `Option` would
 *  accept it: samples are the contract (the same documented asymmetry
 *  `zoom` has always had). */
function checkViewSettings(value: unknown): ViewSettings {
  if (!isRecord(value)) {
    fail(`view settings must be an object with {layout} plus one-shot fields, got ${describe(value)}`);
  }
  const knownKeys = ["layout", "zoom", "action", "fit_width", "drag", "block_remote_images"];
  const keys = Object.keys(value);
  if (!keys.includes("layout") || !keys.every((key) => knownKeys.includes(key))) {
    fail(`view settings must be {layout} plus known one-shot fields, got ${describe(value)}`);
  }
  if (
    value.layout !== "infinite" &&
    value.layout !== "a4_portrait" &&
    value.layout !== "a4_landscape"
  ) {
    fail(`view settings: unknown layout ${describe(value.layout)}`);
  }
  if (
    Object.prototype.hasOwnProperty.call(value, "zoom") &&
    value.zoom !== "in" &&
    value.zoom !== "out" &&
    value.zoom !== "reset"
  ) {
    fail(`view settings: unknown zoom step ${describe(value.zoom)}`);
  }
  if (
    Object.prototype.hasOwnProperty.call(value, "action") &&
    value.action !== "open_find" &&
    value.action !== "select_all" &&
    value.action !== "copy"
  ) {
    fail(`view settings: unknown action ${describe(value.action)}`);
  }
  if (
    Object.prototype.hasOwnProperty.call(value, "fit_width") &&
    value.fit_width !== "on" &&
    value.fit_width !== "off"
  ) {
    fail(`view settings: unknown fit_width ${describe(value.fit_width)}`);
  }
  if (
    Object.prototype.hasOwnProperty.call(value, "drag") &&
    value.drag !== "enter" &&
    value.drag !== "leave"
  ) {
    fail(`view settings: unknown drag ${describe(value.drag)}`);
  }
  if (
    Object.prototype.hasOwnProperty.call(value, "block_remote_images") &&
    typeof value.block_remote_images !== "boolean"
  ) {
    fail(`view settings: block_remote_images must be a boolean, got ${describe(value.block_remote_images)}`);
  }
  return value as unknown as ViewSettings;
}

function checkTabInfo(value: unknown): TabInfo {
  if (!isRecord(value)) {
    fail(`tab info must be an object, got ${describe(value)}`);
  }
  const allowed = ["tab", "label", "active", "back", "forward", "path"];
  const keys = Object.keys(value);
  if (
    keys.length > allowed.length ||
    keys.some((key) => !allowed.includes(key)) ||
    !Object.prototype.hasOwnProperty.call(value, "tab") ||
    !Object.prototype.hasOwnProperty.call(value, "label") ||
    !Object.prototype.hasOwnProperty.call(value, "active") ||
    !Object.prototype.hasOwnProperty.call(value, "back") ||
    !Object.prototype.hasOwnProperty.call(value, "forward")
  ) {
    fail(`tab info must be {tab, label, active, back, forward, path?}, got ${describe(value)}`);
  }
  if (typeof value.tab !== "number" || !Number.isInteger(value.tab) || value.tab < 0 || value.tab > 0xffffffff) {
    fail(`tab info: tab must be a u32 ordinal, got ${describe(value.tab)}`);
  }
  // AR-8 (O47 / FR-045): the history depths - required u32s (the buttons'
  // enablement data).
  for (const depth of ["back", "forward"] as const) {
    if (
      typeof value[depth] !== "number" ||
      !Number.isInteger(value[depth]) ||
      value[depth] < 0 ||
      value[depth] > 0xffffffff
    ) {
      fail(`tab info: ${depth} must be a u32 depth, got ${describe(value[depth])}`);
    }
  }
  if (typeof value.label !== "string") {
    fail(`tab info: label must be a string, got ${describe(value.label)}`);
  }
  if (typeof value.active !== "boolean") {
    fail(`tab info: active must be a boolean, got ${describe(value.active)}`);
  }
  // AR-5 guard: a present path must be a string (a non-string fails closed);
  // an ABSENT path is fine (optional wire, DS-032 (a)).
  if (Object.prototype.hasOwnProperty.call(value, "path") && typeof value.path !== "string") {
    fail(`tab info: path must be a string, got ${describe(value.path)}`);
  }
  return value as unknown as TabInfo;
}

/** DS-020's render envelope — `{payload, view}`, both keys required (the
 *  view-only form spells `payload` `null`, never omits it) — plus the
 *  optional `tabs` list since AR-4 (allowed beside the two, never replacing
 *  either: any other key set fails closed). The payload is
 *  checked first, so an off-contract payload fails on ITS fault; the `view`
 *  vocabulary checks (layout, then the one-shot zoom step) are the last
 *  thing a well-formed envelope can fail on. */
function checkRenderView(value: unknown): RenderView {
  if (!isRecord(value)) {
    fail(`render view must be an object, got ${describe(value)}`);
  }
  const allowed = ["payload", "view", "tabs"];
  const keys = Object.keys(value);
  if (
    !Object.prototype.hasOwnProperty.call(value, "payload") ||
    !Object.prototype.hasOwnProperty.call(value, "view") ||
    keys.length > allowed.length ||
    keys.some((key) => !allowed.includes(key))
  ) {
    fail(`render view must be {payload, view, tabs?}, got ${describe(value)}`);
  }
  if (value.payload !== null) {
    checkRenderPayload(value.payload);
  }
  checkViewSettings(value.view);
  if (Object.prototype.hasOwnProperty.call(value, "tabs")) {
    if (!Array.isArray(value.tabs) || !value.tabs.every(checkTabInfo)) {
      fail(`render view: tabs must be tab infos, got ${describe(value.tabs)}`);
    }
  }
  return value as unknown as RenderView;
}

function checkBlockError(value: unknown): BlockError {
  if (!isRecord(value) || !exactKeys(value, ["kind", "position"])) {
    fail(`block error must be {kind, position}, got ${describe(value)}`);
  }
  checkBlockKind(value.kind, "block error");
  checkBlockId(value.position, "block error");
  return value as unknown as BlockError;
}

function checkClipboardWrite(value: unknown): ClipboardWrite {
  if (!isRecord(value)) {
    fail(`clipboard write must be an object, got ${describe(value)}`);
  }
  if (exactKeys(value, ["text"])) {
    if (typeof value.text !== "string") {
      fail(`clipboard text must be a string, got ${describe(value.text)}`);
    }
    return value as unknown as ClipboardWrite;
  }
  if (exactKeys(value, ["image_png"])) {
    if (
      !Array.isArray(value.image_png) ||
      !value.image_png.every(
        (byte) => typeof byte === "number" && Number.isInteger(byte) && byte >= 0 && byte <= 255,
      )
    ) {
      fail(`clipboard image_png must be a u8 array, got ${describe(value.image_png)}`);
    }
    return value as unknown as ClipboardWrite;
  }
  return fail(`clipboard write must be {text} or {image_png}, got ${describe(value)}`);
}

function checkTabAction(value: unknown): TabAction {
  if (!isRecord(value) || !exactKeys(value, ["action", "tab"])) {
    fail(`tab action must be {action, tab}, got ${describe(value)}`);
  }
  if (value.action !== "activate" && value.action !== "close") {
    fail(`tab action: unknown action ${describe(value.action)}`);
  }
  if (typeof value.tab !== "number" || !Number.isInteger(value.tab) || value.tab < 0 || value.tab > 0xffffffff) {
    fail(`tab action: tab must be a u32 ordinal, got ${describe(value.tab)}`);
  }
  return value as unknown as TabAction;
}

/** Parse one `shell-to-webview` payload; throws on anything off-contract.
 *  The envelope is `{payload, view}` plus — since AR-4's grant (T-095) — the
 *  optional `tabs` list (AR-4 ruling 1: the tab strip's state rides this one
 *  message; absent from the one-shot view-only emissions). */
export function parseShellToWebview(value: unknown): ShellToWebview {
  if (!isRecord(value) || !exactKeys(value, ["render"])) {
    fail(`shell-to-webview payload must be {render}, got ${describe(value)}`);
  }
  checkRenderView(value.render);
  return value as unknown as ShellToWebview;
}

/** Parse one `webview-to-shell` payload; throws on anything off-contract.
 *  The five bare strings are `refresh` (F5/Ctrl+R/startup), `open_dialog`
 *  (AR-1's field-less Ctrl+O request) and — since AR-3's grant (T-079) —
 *  `back` (the field-less Alt+← request) and `close_document` (the
 *  field-less Ctrl+W request), plus — since AR-10's grant (T-167) —
 *  `reopen_closed_tab` (the field-less Ctrl+Shift+T request, the browser's
 *  "reopen closed tab"); the object forms add `block_error`,
 *  `write_clipboard` and — since AR-4's grant (T-095) — `tab_action`
 *  ({action, tab}, DS-031(c)). */
export function parseWebviewToShell(value: unknown): WebviewToShell {
  if (typeof value === "string") {
    if (
      value === "refresh" ||
      value === "open_dialog" ||
      value === "back" ||
      value === "forward" ||
      value === "close_document" ||
      value === "reopen_closed_tab"
    ) {
      return value;
    }
    return fail(`webview-to-shell: unknown message ${describe(value)}`);
  }
  if (isRecord(value)) {
    if (exactKeys(value, ["block_error"])) {
      checkBlockError(value.block_error);
      return value as unknown as WebviewToShell;
    }
    if (exactKeys(value, ["write_clipboard"])) {
      checkClipboardWrite(value.write_clipboard);
      return value as unknown as WebviewToShell;
    }
    if (exactKeys(value, ["tab_action"])) {
      checkTabAction(value.tab_action);
      return value as unknown as WebviewToShell;
    }
  }
  return fail(`webview-to-shell: unknown message ${describe(value)}`);
}
