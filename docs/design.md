# Design: MarkdownViewer

## About this document

This is the **design-stage definition** for MarkdownViewer: the inside of the
eight components that architecture fixed — the type-level contracts each
boundary exposes, the data structures that carry the work, the ordered
workflows connecting them, and the two questions the architecture stage
explicitly left to this stage: who owns the render payload that crosses the
IPC boundary (the D2/D6 tension), and how the frontend's import denial stays
enforceable (the no-global-API pin).

- **Kind:** design definition (V-pipeline stage 4), artifact for
  **T-004** (basis: T-003, architecture DONE).
- **Read by:** the **implementation** stage (it writes code to these
  contracts and creates the files marked *TO BE CREATED BY THE IMPLEMENTATION
  STAGE*), the **test-design** stage (the component-test split in
  *Verifiability* is the skeleton it turns into cases — nothing here is a
  test), and the **owner** (DS-001 and DS-002 are decisions with
  owner-visible effect: how the payload crosses, and the configuration that
  keeps the webview walled off).
- **Input:** `docs/architecture.md` — the boundaries this document must
  **satisfy and never redraw** (components C1–C8, dependency rules D1–D7 with
  their default-deny direction, the conformance table, AD-001…AD-005);
  `docs/system.md` (stack verdict SW-001…SW-010, the confirmed envelope, the
  six-command gate, the external-interface table); `docs/requirements.md`
  (16 ACs / 11 FRs in its post-amendment state, including FR-010 association
  and FR-011 path-launch). Requirement ids (`FR-…`, `NFR-…`, `AC-…`), system
  ids (`SW-…`, `P…`, `Q-…`) and architecture ids (`C…`, `D…`, `AD-…`) are
  citations back to those files, which remain authoritative for *what* and
  *why*.
- **Related:** `docs/architecture.md` (upstream), software-implementation
  stage (downstream), `test-software-design` (verification of these
  component contracts).

Evidence labels, same legend as `system.md` and `architecture.md`:
**[measured]** = read from this dev machine during this stage; **[known]** =
established fact from vendor documentation or long-standing public sources;
**[estimate]** = the author's projection for this workload, explicitly not a
citation. Most statements below are citations to the three upstream
documents and carry no label.

**Scope guard.** This document introduces **no** new scope: no persisted
application state (SW-007), no network capability (Q-003), read-only file
access and no runtime registry writes (system.md's external-interface table;
architecture's runtime boundary), and no external interface beyond the table
system.md already fixes. Where a file does not exist yet, it is marked
**TO BE CREATED BY THE IMPLEMENTATION STAGE**.

## Overview — inherited boundaries, chosen internals

Architecture fixed *where the lines are*; this stage decides *what sits
inside them*. Nothing below moves a line: mdcore still knows nothing of
Tauri (D2), the contract still carries serde types only (D6), the bridge
stays the sole frontend importer of Tauri APIs (D5), and the runtime still
writes nothing (SW-007). The two tensions are resolved as **DS-001**
(RenderPayload ownership) and **DS-002** (the `withGlobalTauri` pin); both
state the D-rules they respect.

Physical layout — organization only; components are responsibilities, and
architecture delegates package layout to this stage:

```text
MarkdownViewer/
  Cargo.toml               workspace: mdcore, watcher, ipc-contract, src-tauri
  mdcore/                  C1 (library crate)
  watcher/                 C2 (library crate)
  ipc-contract/            C4 — Rust side (library crate)
  src-tauri/               C3 shell binary + tauri.conf.json + capabilities/
  frontend/
    contract/              C4 — TypeScript mirror
    render-surface/        C5
    bridge/                C6
    …                      entry script, index markup, bundled assets
  registration/            C7 repo-owned bare-exe scripts (TO BE CREATED)
  tools/                   C8 (verify.mjs, gen-fixtures.mjs — TO BE CREATED)
  fixtures/                generated test inputs (gitignored)
  docs/
```

Crate-per-component where architecture says "module" is a deliberate choice:
the manifest *is* the dependency declaration, so D2/D3/D6 become checkable
the way architecture's conformance table already describes — an undeclared
dependency fails gate commands 3 and 4 ("the build is the import lint"), and
each manifest is small enough to read in review [known: Rust crate kinds].
Shell is the binary crate, so nothing can import it (D1).

## Components — the inside of each boundary

### C1 — mdcore (pure parse core)

Responsibility (architecture C1, part P2): turn `&str` into self-contained
HTML with mermaid/math placeholders and contained diagnostics — GFM +
footnotes + `$…$`/`$$…$$` via pulldown-cmark (SW-002, Q-004); no files, no
windows, no Tauri, no IPC types (D2).

**Contract (type-level):**

```text
mdcore::render_document(source: &str) -> RenderedDocument
```

**The error type — a decision, stated plainly.** `render_document` is
*total*: it returns `RenderedDocument` directly, with no `Result`. That
follows architecture's mdcore contract verbatim ("malformed input yields a
payload with contained error markers — never a panic, never a whole-document
failure") and FR-007's shape (a broken fragment must not take down the view).
mdcore's error type is therefore **`Diagnostic`** — fragment-level, carried
*inside* the output, never returned as a failure:

```text
Diagnostic      { kind: DiagnosticKind, span: Range<usize>, block: BlockId }
DiagnosticKind  = UnterminatedMath          // the one construct mdcore can judge
```

Everything that can fail as *I/O* fails in the shell instead (`ReadError`,
C3), because mdcore never touches a file (D2). Two consequences this design
relies on: mdcore treats input as untrusted and contains no panicking path
over user text — a design rule, not a hope, exercised by the malformed and
10 MB fixtures in gate command 4 — and a `Result` at this level would be a
whole-document failure, which architecture forbids.

**Also produced:** `html: String` and `blocks: Vec<BlockMark>` (see *Data
structures*). The html embeds every mermaid fence and math span as a
placeholder element carrying its own source and its block id, so the payload
is self-contained (architecture's "self-contained HTML payload"; Q-003's
offline rule means nothing in it may reference anything outside the bundle).
Mermaid *syntax* is not mdcore's business — only mermaid.js in the webview
can judge it — which is why FR-007 has two detection points (W6b).

### C2 — watcher

Responsibility (architecture C2, part P4): watch *the currently open* path
with a 100 ms debounce (SW-004), emit change events, handle replace and
rename; it never opens files, never calls mdcore, never imports Tauri (D3).

**Contract (type-level):**

```text
watcher::watch(path: &Path, sink: impl Fn(WatchEvent) + Send + 'static)
    -> Result<WatchHandle, WatchError>
WatchEvent = Changed | Removed            // for the watched path only — no path field
```

- The sink is a callback so the shell decides what a change *means*; the
  watcher decides only *when* (debounce) and *whether the watched path still
  exists*. There is no `path` field because the watcher knows exactly one
  path (architecture C2) — carrying it would invite the shell to trust an
  event about something else.
- **Debounce:** trailing — each event on the path resets a 100 ms timer, and
  one `Changed` is emitted after the burst goes quiet. Editor saves that go
  through write-then-rename arrive as a burst and coalesce into a single
  `Changed`; a file that stays gone past the quiet period yields `Removed`.
  The 100 ms is counted *inside* NFR-PERF-002's 300 ms budget, exactly as
  system.md's confirmation states [estimate figures: system.md's PERF-002
  breakdown].
- **Replace/rename:** after any event that changes the file's identity at
  that path (rename-away, create-at-path), the watcher re-registers on the
  *same* path — it never follows the file elsewhere.
- `WatchHandle` disarms on drop; the state machine in C3 relies on that: one
  live handle per presented document.
- `watch` is a `Result` because registration can fail (watch limits,
  directory permissions). The shell treats `Err` as *no auto-refresh for this
  path*: the document stays presented, and File→Open and the refresh shortcut
  keep working. No requirement covers this edge, so this design invents no
  error UI for it (Q-006 discipline).

### C3 — shell (the orchestrator)

Responsibility (architecture C3, part P1): window and lifecycle, argv
intake at cold start and on instance-forward, the native open dialog,
read-only file read, the single open pipeline, process exit — the only
component allowed to import Tauri APIs (D1), and nothing may depend on it.

**Contracts (type-level):**

```text
shell::LaunchArgs::parse<I: IntoIterator<Item: Into<OsString>>>(args: I) -> LaunchArgs
LaunchArgs { path: Option<PathBuf> }        // first argument only; no flag grammar in v1

shell::open_path(path: &Path) -> Result<RenderedDocument, ReadError>
shell::to_payload(result: Result<RenderedDocument, ReadError>) -> RenderPayload   // DS-001

enum ViewerState {                          // the shell's state machine
    Empty,
    Document { path: PathBuf, watch: Option<WatchHandle>, block_errors: Vec<BlockError> },
    Unreadable(ReadError),
}
```

- `LaunchArgs::parse` is generic over `Into<OsString>` because both intake
  routes feed it: `std::env::args_os()` at cold start (OsString — never the
  UTF-8-panicking `args()`), and the single-instance plugin's forwarded
  `Vec<String>` (architecture's argv flow). Zero arguments ⇒ `path: None` —
  the empty viewer, PERF-003's oracle. More than one argument: the first
  wins, the rest are ignored; there is no flag grammar in v1 (architecture:
  "No flags are consumed"). No extension filter either — the association
  decides which files arrive, and a filter would invent a rejection path
  (Q-006).
- `open_path` is the **one** open pipeline architecture mandates: read-only
  bytes → UTF-8 decode → `render_document`. It is shared by argv intake, the
  File→Open dialog, the single-instance forward and the watcher's re-read —
  there is exactly one place a document enters the app, which is what lets
  FR-001, FR-002 and FR-011 all land on identical behavior.
- `to_payload` is the DS-001 conversion — shell-owned because the shell is
  the only component that may depend on both mdcore and ipc-contract (D1).
- `ViewerState` governs side effects, not display: a watcher exists only in
  `Document`; `Empty` and `Unreadable` hold no path, so refresh is a no-op
  there; every successful open replaces state wholesale, so FR-002's
  "replace, never merge" holds at the state level as well as in the DOM.

**Dialog and menu.** The native open dialog is shell-owned (architecture C3)
and is triggered by the app's own **File → Open…** menu item (accelerator
Ctrl+O / Cmd+O), built by the shell at setup. That is a deliberate choice
(DS-006): the dialog trigger stays on the Rust side, so the shell ⇄ webview
boundary carries exactly the three message kinds system.md and architecture
name (render payload, refresh trigger, block-error) — a webview "Open"
button would have required a fourth crossing message. The dialog filters
`*.md` (FR-001); cancelling it changes nothing.

**Presentation gate.** Tauri events are not replayed to late listeners
[known: Tauri event semantics], and the first payload can finish before the
webview has subscribed. The shell therefore holds
`pending: Option<RenderPayload>` and flushes it from the page-load hook, so
the first `render` is never lost; after page load, emits go straight out.
Shell-internal state only — no crossing message is added for it.

**Single instance** (architecture AD-003): the shell registers
`tauri-plugin-single-instance` at setup [known]; its callback re-enters
`LaunchArgs::parse` on the already-running instance and re-enters the open
pipeline — never a second window, never a dialog (FR-011).

### C4 — ipc-contract

Responsibility (architecture C4): the message types crossing the shell ⇄
webview boundary — types only, serde only, no behavior (D6). Design pins the
physical form: **a workspace crate (Rust) plus a TypeScript mirror under
`frontend/contract/`**. The crate's manifest declares serde and nothing
else, so D6 is checkable exactly like D2 (gate commands 3 and 4 build it;
the manifest is read in review).

**The message set — closed, one channel per direction:**

```text
// event channel "shell-to-webview" — payload:
enum ShellToWebview { Render(RenderPayload) }

// event channel "webview-to-shell" — payload:
enum WebviewToShell {
    Refresh,                                // explicit re-open (SW-004, Q-002)
    BlockError(BlockError),                 // FR-007 reporting
}
```

Serde externally tagged (serde's default JSON form): `{"render": …}`,
`"refresh"`, `{"block_error": …}` — the variant names *are* the contract,
and the TypeScript mirror parses the same JSON. One channel per direction
makes each direction enum the **closed** message set: a new crossing message
would be a new variant that both sides must then handle, and today that set
is exactly architecture's three messages (render payload, refresh trigger,
block-error). `Refresh` is webview→shell because it is the *user's* explicit
re-open (F5); the file-watch trigger never crosses — it lives watcher→shell
in-process (D3).

```text
RenderPayload =                          // serde-tagged on "state"
    | Document(DocumentPayload)           // present the document
    | Unreadable(ReadError)               // FR-006's visible, non-fatal error (DS-004)
DocumentPayload { html: String, diagnostics: Vec<BlockDiagnostic> }
BlockDiagnostic { block: BlockId, kind: DiagnosticKind }
ReadError       { kind: ReadErrorKind }
ReadErrorKind   = Missing | PermissionDenied | NotTextFile | Io
BlockError      { kind: BlockKind, position: BlockId }
BlockKind       = Mermaid | MathInline | MathDisplay
```

Notes that matter:

- **`RenderPayload` is a tagged union of the two things that can be
  presented.** FR-006 requires a *visible* error, and architecture says
  `ReadError` "maps to FR-006's visible, non-fatal error message"; the
  crossing inventory has no separate error message, so the error rides the
  render message as its second state (DS-004). One message, one `present`
  entry — which is also what keeps bridge's dependency on render-surface
  literally the `present` entry D5 names.
- **`ReadError` lives in the contract**, not in mdcore (D2: mdcore never
  sees it) and not as a shell-private type: it crosses inside `RenderPayload`,
  and the contract owns crossing types. The shell returns it directly from
  `open_path` — D1 permits that edge — which avoids a second error type and
  a second mapping for no benefit.
- **No path crosses.** The payload never says which file it came from: no
  requirement asks the view to show it, and a path would drag non-UTF-8
  serialization into the contract. Badge and error copy is owned by
  render-surface, keyed by `kind`.
- **`BlockError.position`** is the block's document-order id — the same id
  the placeholder carries in `html` — so the shell's record and the view's
  badge refer to one thing. Byte spans stay mdcore-internal (they live in
  `Diagnostic`, which is not on the wire).
- The **round-trip test** (gate command 4, architecture's conformance table)
  is unchanged by DS-001: its subject is these contract types — sample JSON
  parses on the Rust side and against the TypeScript mirror, and drift on
  either side fails the test.

### C5 — render-surface

Responsibility (architecture C5, part P3): hold the single DOM copy of the
document, run bundled offline mermaid.js and KaTeX on the placeholders
(SW-003), draw per-block error badges (FR-007), present by replacement —
never merge (FR-002).

**Contract (type-level):**

```text
present(payload: RenderPayload): void
```

- Synchronously replaces the document DOM — the `Document` arm swaps `html`
  in one operation (single DOM copy, NFR-MEM-001; replace-never-merge,
  FR-002/AC-002) — then resolves placeholders per block: KaTeX over the math
  sources, mermaid.run over the diagram sources, each block independent.
  Paint-first, blocks-after is what keeps the first frame inside
  NFR-PERF-001's budget (architecture QA-001: one layout pass; blocks
  resolve on their own).
- The `Unreadable` arm replaces the document with the error state: a visible
  message keyed by `ReadErrorKind`, the window untouched and responsive
  (FR-006/AC-006). File→Open is always available to recover (AC-006's
  "opening a valid file afterwards succeeds").
- A block that fails at resolution time (mermaid syntax, KaTeX parse) is
  replaced **in place** by its badge; the rest of the document is untouched
  and nothing throws past the block (FR-007/AC-007). Parse-time diagnostics
  arriving in `DocumentPayload.diagnostics` get their badge immediately,
  without a resolution attempt.
- On a runtime failure it dispatches a DOM CustomEvent `mv:block-error`
  whose detail is the contract's `BlockError`. The DOM is the reverse path:
  it is not a module edge, so render-surface still imports nothing but the
  contract mirror and the bundled assets (D4), still knows nothing about the
  bridge, and still "emits no shell calls of its own" (architecture).
- Imports: the TypeScript mirror, the bundled static assets. It may not
  import `@tauri-apps/*` (D4), and it has **no interactive controls** — no
  button that could reach the shell without the bridge.

### C6 — bridge

Responsibility (architecture C6): the **sole** frontend module allowed to
import Tauri APIs (D5); delivers payloads into render-surface and sends
signals back.

**Allowed surface — exhaustive:**

```text
imports:  @tauri-apps/api/event  (listen, emit)        // Tauri frontend API  — D5
          frontend/contract/*    (the TS mirror)        // C4 mirror           — D5
          render-surface         (only `present`)       // D5, literally one entry

exports:  start(): void        // called once by the page's entry script; nothing else imports bridge

DOM:      window keydown → F5 (explicit refresh)        // SW-004 / Q-002
          document listener for "mv:block-error"        // C5's CustomEvent — not a module edge
```

- `start()` subscribes the `shell-to-webview` channel and routes
  `ShellToWebview.Render` to `present(payload)` — no interpretation, no
  conversion (DS-001 puts conversion on the Rust side; the mirror type is
  the same type on both sides).
- F5 emits `WebviewToShell.Refresh`; the `mv:block-error` listener emits
  `WebviewToShell.BlockError`. Both are fire-and-forget signals the shell
  owns the answer to. The explicit re-open via File→Open remains available
  as well (SW-004 keeps it).
- It may not: be imported by render-surface (D4's direction), export
  anything to it, contain parse or presentation logic, or open dialogs — the
  window holds no dialog permission at all (DS-002's capability), so the
  crossing inventory cannot grow sideways.

### C7 — bundle-config (build plane)

Responsibility (architecture C7): one declarative `tauri.conf.json` —
`bundle.fileAssociations` feeding all three OS emitters (SW-006), the
NSIS-only Windows target (AD-002), the FR-009 artifact names — plus the
repo-owned registration files for the bare-executable path. Nothing at
runtime (D7): the running app never reads or edits any of it.

Design adds no second source of anything: `bundle.fileAssociations` stays
the single association declaration, and the registration scripts are the
only repo-owned registration material (architecture's association table).

### C8 — gate-tooling (build plane)

Responsibility (architecture C8): the gate driver, the deterministic fixture
generator, and **the lint configurations the six commands read**. The driver
and fixtures are specified by system.md's gate table and are **TO BE CREATED
BY THE IMPLEMENTATION STAGE**; this design adds the content shape of the
lint config, because that is where two decisions of this stage become checks:

- `no-restricted-imports` on `@tauri-apps/*` for every path except
  `bridge/` — D4/D5 as configuration of gate command 5 (architecture's
  conformance table).
- a ban on the global-API identifiers (`__TAURI__`, `__TAURI_INTERNALS__`,
  including the `window.`-qualified forms) — DS-002's use-catcher.
- declared path scopes for vendored assets (`mermaid.min.js`, `katex/…`
  dist) and `node_modules/` — system.md's no-suppression rule: scopes are
  declared up front; diagnostics are never filtered by message text.

Everything else about the gate (six steps, counted zero/zero, order, exit
semantics) is system.md's and unchanged here.

## Design patterns used

- **Observer** — the runtime is one observation chain: the watcher observes
  the file and notifies the shell; the shell notifies the webview over the
  contract; the bridge observes the contract channel and the surface's
  `mv:block-error` events. Every hop is a typed signal; nothing polls.
- **State** — `ViewerState` (Empty / Document / Unreadable) decides which
  side effects are legal: a watcher only in `Document`, refresh only with a
  path, recovery only through an open. Three states, plain transitions, no
  class hierarchy.
- **Adapter (one function)** — `to_payload` adapts mdcore's parse-internal
  `RenderedDocument` to the wire `RenderPayload` (DS-001): one place, one
  direction, one test.

No other pattern earns its keep here — the product is a single pipeline with
one surface (architecture's overview), and factories, facades or a mediator
would name structure the requirements do not have.

## Data structures

The structures that carry work, with their invariants.

**`mdcore::RenderedDocument` — the parsed document representation:**

```text
RenderedDocument { html: String, blocks: Vec<BlockMark>, diagnostics: Vec<Diagnostic> }
BlockMark        { id: BlockId, kind: BlockKind }        // BlockId = u32, document order
```

Invariants: `html` is self-contained — every mermaid fence and math span is
a placeholder element carrying its own source and its block id, and nothing
in it references anything outside the bundle (architecture
"self-contained"; Q-003 offline); every `Diagnostic.block` names a
`BlockMark` that exists; same input ⇒ same output (A-002's deterministic
render); no input can make construction panic (FR-007's containment;
architecture's "never a panic").

**`ipc_contract::RenderPayload` and its payload types** — defined in C4.
Invariants: serde types with no behavior (D6); no path and no
non-UTF-8-able field on the wire; the TypeScript mirror mirrors them
variant-for-variant (the round-trip test's subject).

**`watcher::WatchEvent` / `WatchHandle`** — defined in C2. Invariants:
events only for the watched path; `Changed` only after 100 ms of quiet;
exactly one live handle per presented document (drop disarms).

**`shell::LaunchArgs` — the path-launch argument** — defined in C3.
Invariants: `path` is the first argument only; `None` for zero arguments;
parse never panics, OsString end to end.

**`shell::ViewerState`** — defined in C3. Invariants: at most one
`WatchHandle`, held only in `Document` (`None` there exactly when
registration failed); `block_errors` accumulates only for the currently
presented document and is discarded on every replacement — in memory only,
nothing persisted (SW-007).

**Badge and error copy** — deliberately *not* a data structure: user-facing
strings for `ReadErrorKind`, `DiagnosticKind` and `BlockKind` live in
render-surface, keyed by kind, because presentation is the webview's job
(AD-004).

## DS-001 — RenderPayload ownership (the D2/D6 tension, decided)

**The tension.** The type that crosses the boundary must be a serde type
(D6: ipc-contract depends on serde only), but mdcore may depend on
pulldown-cmark and the standard library and on nothing else — no IPC types
(D2). So the type that crosses and the type mdcore produces cannot be the
same type, and someone must convert.

**Decision: payload-in-contract. The contract owns `RenderPayload`; mdcore
emits a plain intermediate; the shell converts.**

- **Who owns the type:** `ipc-contract` owns `RenderPayload` — architecture
  assigns it there in as many words ("C4 … the message types crossing the
  shell ⇄ webview boundary: **render payload** …"), and it is the type the
  round-trip test and the TypeScript mirror are about. mdcore's output is
  `RenderedDocument`, a plain struct carrying parse-internal material the
  wire never sends (byte spans, the block index).
- **Who converts:** the shell, in exactly one function —
  `to_payload(Result<RenderedDocument, ReadError>) -> RenderPayload`. The
  shell is the only component that may depend on both sides (D1), so it is
  the only legal home for the conversion. Small enums and ids
  (`BlockKind`, `DiagnosticKind`, `BlockId`) are declared in both crates:
  Rust type identity does not cross the D2 wall, so the projection
  re-declares them and the mapping test pins them variant-for-variant.
- **Where it is tested:** a shell unit test in gate command 4 asserts the
  projection field by field — html carried; diagnostics projected from
  `Diagnostic` to `BlockDiagnostic` with the span dropped and the block id
  preserved; both arms reachable (`Ok` ⇒ `Document`, `Err` ⇒ `Unreadable`).
  The contract round-trip test in the same command is untouched: its subject
  is the contract types, which DS-001 does not move.
- **D-rules this type ownership respects, explicitly:** **D1** — the
  conversion edge is shell ⇒ {mdcore, ipc-contract}, both legal, and nothing
  depends on shell; **D2** — mdcore returns a plain struct: no serde derive,
  no contract import, manifest unchanged (pulldown-cmark + std); **D6** —
  ipc-contract holds serde types and nothing else: no mapping function, no
  mdcore reference; **D4/D5** — the frontend sees exactly one
  representation, the TypeScript mirror, and bridge passes it to `present`
  unconverted, so no second mapping appears on the webview side.

**Rejected alternatives, with reasons:**

- *mdcore derives serde and emits the payload directly* — breaks D2's
  dependency list (serde enters mdcore's manifest) and puts a wire concern
  in the headless core that QA-003 exists to protect.
- *the contract converts from mdcore's type* — breaks D6 twice: behavior,
  plus a dependency on mdcore.
- *shell-side mapping with mdcore canonical* (mdcore keeps the name
  `RenderPayload`, the contract carries a projection under another name) —
  legal under D1/D6, but it puts the canonical name on the side that never
  serializes, while architecture's C4 says the contract's message types
  include the render payload; the round-trip test and the mirror would then
  be about a type that is not called the payload. The projection direction
  would be the wrong way round.

**Reconciliation with architecture's signatures.** Architecture writes
`render_document(source: &str) -> RenderPayload` and
`open_path(path) -> Result<RenderPayload, ReadError>`; this design keeps
both *shapes* exactly and splits the name along the boundary architecture
itself draws: `RenderedDocument` where mdcore produces it (D2's side),
`RenderPayload` where it crosses (C4's side). Architecture delegates
detailed signatures to this stage; the direction, the error type and the
message set are unchanged.

## DS-002 — no global Tauri API (the `withGlobalTauri` constraint, pinned)

**The tension.** D4/D5 are enforced by ESLint's `no-restricted-imports`:
`@tauri-apps/*` may be imported only by `bridge/`. That rule only sees
*imports*. If the window were given the global Tauri API
(`app.withGlobalTauri`), any script could call `window.__TAURI__…` without
importing anything, the lint would never fire, and the denial would degrade
to review-only on that path.

**Decision: pin `withGlobalTauri: false`, written explicitly.**

- **Where it is configured:** `src-tauri/tauri.conf.json`, under `app`
  [known: Tauri configuration key] — set as an explicit `false` rather than
  left to whatever the default is, so the pin is a visible line in review
  and a flip is a visible diff. The capability file sits beside it
  (`src-tauri/capabilities/default.json`): the window gets `core:default` —
  the event surface the three messages use — and **nothing else**: no
  `dialog:*` (the dialog is Rust-side, C3), no `http:*` (Q-003: no network
  capability), no frontend `fs:*` (file access is shell-owned, C3/D1).
- **Why the import denial stays enforceable:** with no global API,
  *importing the package is the only way for webview code to reach Tauri* —
  so the set of code that can touch Tauri is exactly the set ESLint can see,
  and the `bridge/`-only exception becomes complete mediation instead of a
  rule with a blind spot. The capability floor reinforces it from the other
  side: even a hypothetical import outside `bridge/` could not open a dialog
  or read a file, because the window holds no such permission.
- **What catches a future flip — two checks, and the honest third:**
  1. **The flip itself:** a shell unit test in gate command 4 reads
     `tauri.conf.json` and asserts `app.withGlobalTauri == false`. Any flip
     fails `cargo test --workspace`, whatever else happens.
  2. **Any use of a flipped global:** gate command 5's ESLint config bans
     the global identifiers outright (`__TAURI__`, `__TAURI_INTERNALS__`,
     `window.__TAURI__`), so code that exploits a flip fails lint even if
     the config-pin test were deleted.
  3. **Deleting the checks themselves:** only review catches that — the
     value is one line of JSON and the guards are one test plus one lint
     rule. Stated honestly: the pin is fail-closed against flips and against
     uses; it is not fail-closed against someone removing the guards, and no
     seventh gate command exists to make it so (the six are system.md's).

DS-002 also fixes the frontend's shape: with no dialog permission in the
window and no global API, the webview's entire ability to affect the shell
is the three contract messages — that is what keeps the message set closed
at architecture's three.

## Files to be created by the implementation stage — content shape

Nothing in this section exists yet; each entry states what the file *does*,
not its contents.

| File | Component | Content shape (what it does) |
|---|---|---|
| `src-tauri/tauri.conf.json` | C7 | App identity and window; `app.withGlobalTauri: false` (DS-002); `frontendDist` naming the built static tree; `beforeBuildCommand` running the frontend build; `bundle.fileAssociations` — the **single** `.md` association declaration (name, description, role) feeding all three OS emitters (SW-006); Windows `bundle.targets` = NSIS only (AD-002); the FR-009 artifact name. |
| `src-tauri/capabilities/default.json` | C3/C7 | `core:default` only — the event channel both directions use; explicitly no dialog, no HTTP, no frontend filesystem permission (DS-002, Q-003, D4). |
| `registration/register.ps1` | C7 | The bare-executable HKCU fallback, user-run, no admin rights [known: HKCU]: writes the `.md` extension key and its `OpenWithProgids` entry under `HKCU\Software\Classes`, the ProgId key (friendly name, icon) and `shell\open\command` = `"<path>\MarkdownViewer.exe" "%1"` — the same command line the installer's verb emits. Build-plane tooling; the runtime app never writes the registry (architecture's runtime boundary). |
| `registration/unregister.ps1` | C7 | The mirror: deletes exactly the keys `register.ps1` created and nothing else — the bare path's uninstall-cleanup counterpart (architecture's association table). |
| frontend build config (bundler config) | C8/build | Transpiles the TypeScript tree (mirror, render-surface, bridge) into the static directory `tauri.conf.json` names, and copies the pinned `mermaid`/`katex` npm dist into the bundle (SW-003/Q-003: offline assets, pinned once in `package-lock.json`). No network imports; runs via `beforeBuildCommand`, i.e. under `tauri build`/`tauri dev` — not as a seventh gate command. |
| `eslint.config.js` (ESLint 9 flat) | C8 | Gate command 5: `no-restricted-imports` on `@tauri-apps/*` outside `bridge/` (D4/D5); the global-API ban (DS-002); declared path scopes for vendored assets and `node_modules/` (system.md's no-suppression rule); zero-warning semantics matching `--max-warnings=0`. |
| `tools/verify.mjs`, `tools/gen-fixtures.mjs` | C8 | **TO BE CREATED BY THE IMPLEMENTATION STAGE** — behavior already fixed by system.md's gate table (six steps, counted zero/zero; seeded, size-asserted fixture set: basic, mermaid, math, malformed, 100 KB, 1 MB, 10 MB). Nothing in this design changes them. |

## Key workflows

Ordered steps, each naming the types it touches. Every workflow's oracle is
listed under *Verifiability* (W1 → AC-012, W2 → AC-016, W3 → AC-001/AC-002,
W4 → AC-011, W5 → AC-016, W6 → AC-006 and AC-007).

### W1 — cold start, no argument

1. The OS starts `MarkdownViewer.exe` with no arguments.
2. shell: `LaunchArgs::parse(env::args_os())` ⇒ `path: None`. No file work,
   no mdcore call, no watcher (architecture: zero arguments ⇒ empty viewer;
   QA-001: the shell does no document work before the window shows).
3. shell: window created and shown; File→Open menu built; single-instance
   plugin registered; `webview-to-shell` listener attached; state =
   `ViewerState::Empty`.
4. webview: loads the bundled static tree (offline, SW-003);
   `bridge.start()` subscribes `shell-to-webview` and wires F5 plus the
   `mv:block-error` listener.
5. render-surface: the initial DOM is the empty state — `present` has not
   been called; the only way to get a document is the menu.

Window shown and interactive within NFR-PERF-003 (AC-012) by construction:
nothing in steps 2–5 touches a file or a parser.

### W2 — shell path-launch (FR-011) — cold and warm

1. The association verb starts `"…\MarkdownViewer.exe" "C:\docs\a.md"`
   [known: the NSIS verb architecture quotes] — or a user types the path on
   the command line; the intake is the same.
2. shell: `LaunchArgs::parse` ⇒ `path = Some(…)`. **Cold:** this process's
   own argv. **Warm:** the process start is intercepted by the
   single-instance plugin, which hands the argv to the running instance;
   that instance re-enters at this step — no second window, no dialog
   (FR-011, AD-003).
3. shell: window shown first (W1 step 3); the open pipeline starts
   independently — window show never waits on read or parse (QA-001 /
   NFR-PERF-003).
4. shell: `open_path(path)` ⇒ read-only bytes → UTF-8 →
   `mdcore::render_document` ⇒ `Result<RenderedDocument, ReadError>`.
   `Err` ⇒ jump to W6(a).
5. shell: `to_payload(Ok(doc))` ⇒ `RenderPayload::Document`; state =
   `ViewerState::Document { path, watch: watcher::watch(path), block_errors: [] }`
   — an `Err` from `watch` (C2's accepted edge) leaves `watch: None`: the
   document is presented, auto-refresh is unavailable for that path.
6. shell: emit `ShellToWebview.Render` — through the presentation gate
   (`pending` flushes at page load if the webview is not subscribed yet, so
   the first payload is never lost).
7. bridge: routes the message to `present(payload)`; render-surface swaps
   the document (FR-002 replace semantics: the new document *is* the view),
   then resolves mermaid and math blocks.
8. The watcher now covers the new path (absent only if registration failed);
   from here W4 covers changes.

No dialog at any point (FR-011). The cold leg is measured against
NFR-PERF-003 and NFR-PERF-001 (AC-012, AC-010); the warm leg is a forward,
which architecture explicitly excludes from those measurements.

### W3 — in-app open dialog

1. The user picks **File → Open…** (menu item, shell-side; accelerator
   Ctrl+O / Cmd+O).
2. shell: the native dialog opens (Tauri's dialog API, Rust side, filter
   `*.md`); `Option<PathBuf>` returns — `None` (cancel) changes nothing.
3. shell: `open_path` → `render_document` → `to_payload` — the *same*
   pipeline as W2 steps 4–6 (architecture: dialog pick and argv share one
   open path).
4. State transition: any current `Document` is replaced wholesale — the old
   `WatchHandle` drops (disarming the old path's watch) and the new path is
   watched; `Empty` and `Unreadable` recover the same way (FR-002 replace,
   AC-002).
5. bridge → `present`: the new document replaces the DOM; none of the
   previous document's content or badges survive (AC-002).

`Err` from `open_path` ⇒ W6(a). A `watch` registration failure leaves the
document presented without auto-refresh (C2's accepted edge).

### W4 — re-render on detected disk change (NFR-PERF-002)

1. The editor writes the watched path; notify-class events arrive at
   `watcher::watch`'s sink.
2. watcher: trailing debounce — each event resets the 100 ms timer; on
   quiet it emits `WatchEvent.Changed`. Bursts, including write-then-rename
   saves, coalesce into one event; if the file's identity changed at the
   path, the watch is re-registered on that same path — it never follows the
   file elsewhere.
3. shell (state is `Document`): `open_path(path)` re-reads →
   `render_document` → `to_payload` → emit `Render`. A `Removed` event (file
   gone past the quiet period) runs the same re-read, which fails ⇒ W6(a)'s
   `RenderPayload::Unreadable` — the error channel already exists, no new
   one is created.
4. bridge → `present`: the DOM is swapped in one operation, blocks resolve
   again (badges are recomputed; `block_errors` in state resets with the
   presentation).
5. **Manual refresh — the refresh trigger:** F5 → bridge emits
   `WebviewToShell.Refresh` → shell re-runs step 3 on the current path; no
   current path (`Empty`/`Unreadable`) ⇒ no-op. File→Open remains the other
   explicit re-open (SW-004). Both triggers run the *same* pipeline, which
   is what makes system.md's confirmation hold: the 100 ms debounce counted
   inside the budget, plus single-pass read/parse, one DOM swap and
   per-block resolution, against the breakdown system.md confirmed for
   300 ms [estimate figures: system.md's PERF-002 confirmation] — the budget
   applies to both trigger paths equally.

### W5 — association-open from the OS (FR-010 → FR-011)

1. **Build plane — not this workflow's runtime:** the deliverable carries
   its association material — installer verbs from `bundle.fileAssociations`
   (Windows/NSIS, AD-002), the `.desktop` entry (Linux), the bundle document
   type (macOS) — or, for the bare executable, the user has run
   `registration/register.ps1`. The packaging gate asserts the OS handler
   listing (AC-015). The runtime app performs no registration
   (architecture's runtime boundary).
2. The user double-clicks a `.md` file (or right-click → Open); the OS
   resolves the handler and starts `MarkdownViewer.exe "%1"` — or, if an
   instance is already running, the single-instance forward delivers the
   path to it.
3. From here it is **exactly W2**: `LaunchArgs::parse` → `open_path` →
   mdcore → `to_payload` → `Render` → `present`. No dialog on either the
   cold or the warm leg (FR-011), and the same renderer as an in-app open —
   "the same rendered state the in-app open produces" (FR-011's own words) —
   within NFR-PERF-003 and NFR-PERF-001 on a cold launch (AC-016).

### W6 — failure paths

**(a) FR-006 — the file cannot be read.** Any entry into `open_path` (W2
step 4, W3 step 3, W4 step 3):

1. `fs::read` or the UTF-8 decode fails ⇒ `ReadError { kind: Missing |
   PermissionDenied | NotTextFile | Io }` — the *only* fallible step on the
   open path; mdcore is never reached and never asked to fail.
2. shell: state → `ViewerState::Unreadable(e)`; any live `WatchHandle`
   drops (nothing is presented, so nothing is watched).
3. shell: `to_payload(Err(e))` ⇒ `RenderPayload::Unreadable` → emit →
   bridge → `present` renders the error state: a visible message keyed by
   kind, window untouched and responsive (FR-006/AC-006).
4. Recovery is the menu: **File → Open…** picks a valid file ⇒ W3 step 3 ⇒
   `Document` again (AC-006's "opening a valid file afterwards succeeds").
   No modal, no second window, no process exit anywhere on this path.

**(b) FR-007 — malformed mermaid or math.** Two detection points, one
containment rule:

1. *Parse-time (math delimiters):* `render_document` finds an unterminated
   `$`/`$$` span, replaces it in place with a placeholder, and records
   `Diagnostic { kind: UnterminatedMath, span, block }` — the fragment never
   reaches the output as raw `$…` text, and the rest of the document parses
   normally (the function is total — C1).
2. The payload crosses as `Document` with `diagnostics` attached;
   render-surface badges those blocks immediately, without attempting
   resolution.
3. *Runtime (mermaid syntax, KaTeX parse):* the block's resolution throws;
   render-surface catches it **at that block**, replaces it with its badge,
   and dispatches `mv:block-error { kind, position }` (C5).
4. bridge forwards it as `WebviewToShell.BlockError` → shell records it in
   `ViewerState::Document.block_errors` — the signal's terminal record, in
   memory only (SW-007). The *visible* indication is render-surface's badge
   (FR-007's oracle checks the view); the shell's record is what makes this
   crossing assertable headlessly, which is where architecture's QA-003 puts
   the testable logic.
5. Nothing on this path can abort the document or the process: containment
   holds at both detection points and every other block keeps rendering
   (FR-007/AC-007: "the application does not crash").

## Error handling (condition → expected behaviour)

| Condition | Expected behaviour | Trace |
|---|---|---|
| File missing / permission denied / not UTF-8 / I/O error | `ReadError` kind → `RenderPayload::Unreadable` → visible error state; window responsive; watcher disarmed; menu recovers | FR-006, AC-006, architecture's `open_path` |
| Dialog cancelled | no state change, no message | FR-001 (the dialog is optional input) |
| Unterminated math delimiters | in-place placeholder + `Diagnostic`; rest of document renders; badge at that block | FR-007, AC-007, architecture's mdcore containment |
| Mermaid or KaTeX runtime failure | per-block badge in place; `BlockError` recorded in the shell; no crash, no whole-document loss | FR-007, AC-007, system.md's IPC row |
| mdcore meets hostile input (binary bytes that decoded as UTF-8, 10 MB, pathological nesting) | total function — no panic, contained output | architecture's mdcore "never a panic", FR-007 |
| Watched file removed past the debounce | `Removed` → re-read fails → the FR-006 channel | Q-002 (watch handles removes), FR-006 |
| Atomic save (rename + create burst) | debounced to one `Changed`, one re-render | SW-004, NFR-PERF-002 |
| `watch` registration fails | document stays presented; auto-refresh unavailable for that path; manual refresh and File→Open still work; no invented error UI | Q-006 discipline; SW-004 keeps explicit re-open |
| Second instance launched | path forwarded to the running instance; same pipeline; no second window | FR-011, AD-003 |
| First payload finishes before the webview subscribes | buffered in `pending`, flushed at page load | Tauri event semantics [known]; architecture's `render` message |
| `Refresh` with no current path | no-op | SW-004 (refresh only matters with a document) |

## Verifiability — the component-test split this design implies

Not tests — the *split*: which contract or workflow gets which test home,
and where each workflow's oracle lives. The test-design stage turns this
into cases; nothing below is written now.

**By contract — all Rust lanes run in gate command 4 (`cargo test
--workspace`):**

| Contract / logic | Test home | What it pins | Gate |
|---|---|---|---|
| `render_document` parse behaviour | mdcore units, over the generated fixtures | GFM/footnote/math output; mermaid fence → placeholder with the source not literal; `$…$` / `$$…$$` → math placeholders | 4 |
| `render_document` containment | mdcore units | malformed fixtures yield a `Diagnostic` and a complete `html`; hostile and 10 MB inputs do not panic | 4 |
| debounce and path discipline | watcher units, timing assertions | one `Changed` per burst, ≥ 100 ms after the last event; re-arm keeps the same path; `Removed` only after sustained absence | 4 |
| `LaunchArgs::parse` | shell units | 0 args ⇒ `None`; first argument wins; OsString-safe; no flag grammar | 4 |
| `open_path` error mapping | shell units | missing / permission / non-UTF-8 / I/O ⇒ the right `ReadErrorKind`; read-only | 4 |
| **`to_payload` (DS-001)** | shell units | field-by-field projection; both `RenderPayload` arms; span dropped, block id preserved; enum variants equal across crates | 4 |
| `ViewerState` transitions | shell units | watcher armed only in `Document`; disarm on every exit from `Document`; `block_errors` reset per presentation | 4 |
| contract round-trip (architecture's C4 check) | ipc-contract units driving the mirror under Node | sample JSON for every variant parses on the Rust side and against the TypeScript mirror; drift fails | 4 |
| **`withGlobalTauri` pin (DS-002)** | shell unit reading `tauri.conf.json` | `app.withGlobalTauri == false` | 4 |

**By lint — gate command 5:** the D4/D5 import denial and the DS-002
global-API ban, as configuration of `eslint.config.js`, exactly where
architecture's conformance table places them.

**Honest limit (architecture's, restated so this design does not pretend
otherwise):** the six-command gate has no JavaScript unit runner. The
webview's own behaviour — badges, replacement, paint-first ordering — is
covered by the fixture-driven packaging and performance gates and by the
test stages; keeping decision logic in Rust (QA-003, AD-004) is what keeps
that gap small. End-to-end wiring (the right event names, the right payload
shape in the real app) is exercised by those same fixture runs.

**Workflow oracles:**

| Workflow | Oracle (requirement AC id) |
|---|---|
| W1 cold start, no argument | **AC-012** (NFR-PERF-003: window shown and interactive ≤ 1.5 s) |
| W2 shell path-launch | **AC-016** (FR-011: rendered, no dialog); the cold leg also **AC-012** and **AC-010** (NFR-PERF-001) |
| W3 in-app open dialog | **AC-001** (FR-001 render), **AC-002** (FR-002 replace); its failure leg **AC-006** |
| W4 re-render on disk change | **AC-011** (NFR-PERF-002 ≤ 300 ms with the 100 ms debounce inside it) |
| W5 association-open | **AC-016** (FR-011 runtime leg); the registration half **AC-015** (FR-010, packaging gate) and **AC-009** (FR-009 artifact) |
| W6(a) unreadable file | **AC-006** (FR-006: visible error, responsive window, recovery) |
| W6(b) malformed mermaid/math | **AC-007** (FR-007: both spots badged, rest renders, no crash), plus **AC-003 / AC-004 / AC-005** for the healthy mermaid/math legs the same pipeline serves |

The gate's own zero/zero outcome remains **AC-014**'s and is not re-tested
here.

## Open questions

None blocking this stage. Deliberately untouched, as upstream left them:
installer formats beyond NSIS, distribution channels, package-manager
packaging and auto-update (SW-010 / Q-005), and every Q-006 extra (dark
theme, table of contents, export, recent files). Two micro-decisions are
explicitly *implementation's* within these contracts rather than open
questions: the badge and error strings (owned by render-surface, keyed by
kind) and the concrete frontend build tool behind the bundler config named
above.

## Decision index (DS-ids)

- **DS-001** RenderPayload ownership: the contract owns the wire payload,
  mdcore emits `RenderedDocument`, the shell converts in one tested
  function — respects D1/D2/D6 (and D4/D5); the round-trip test's subject
  does not move. Cost: one projection function and its unit test.
- **DS-002** `withGlobalTauri: false` pinned explicitly, capability at
  `core:default`; the flip is caught by a command-4 config-pin test, uses by
  command-5's global-API ban, and deletion of the guards only by review —
  stated honestly. Cost: one test and two lint rules.
- **DS-003** ipc-contract is a workspace crate plus TypeScript mirror, with
  one event channel per direction and a closed, externally tagged direction
  enum — D6 manifest-checkable, message set fixed at architecture's three.
- **DS-004** FR-006's visible error rides `RenderPayload::Unreadable`: no
  fourth crossing message, one `present` entry, D5's edge list stays
  literal.
- **DS-005** the shell is a three-state machine (`ViewerState`); watcher
  arming and refresh eligibility fall out of the states instead of ad-hoc
  flags.
- **DS-006** the open dialog is triggered by the native File→Open menu, not
  a webview control: the dialog stays in C3 (architecture), the boundary
  keeps exactly three messages, and the capability floor makes a
  webview-side dialog impossible anyway.
- **DS-007** the block-error reverse path runs over a DOM CustomEvent:
  render-surface imports nothing new (D4), bridge's module edges stay
  exactly what D5 lists, and the shell's record is the headless seam for
  FR-007's crossing.
- **DS-008** physical layout: four workspace crates plus a static frontend
  tree — organization only; crate-per-component makes the D2/D3/D6 manifests
  checkable by the build (architecture delegated layout to this stage).
