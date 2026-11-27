# Design: MarkdownViewer

## About this document

This is the **design-stage definition** for MarkdownViewer: the inside of the
eight components that architecture fixed — the type-level contracts each
boundary exposes, the data structures that carry the work, the ordered
workflows connecting them, and the two questions the architecture stage
explicitly left to this stage: who owns the render payload that crosses the
IPC boundary (the D2/D6 tension), and how the frontend's import denial stays
enforceable (the no-global-API pin). The **O8/O9 post-verdict round** (this
file's Wave-B pass) adds: the contract's **fourth** crossing message
(`WriteClipboard`), three workflows (W7 search, W8 copy, W9 theme) with the
copy-control placement this stage owns, the two watch items architecture
routed down (diagram legibility over the dark surface, the native title
bar), and an honest status pass over this file's own file markers. The
**O11 post-verdict round** (this file's fullscreen pass) adds no decision id:
it amends **DS-002**'s capability floor by the one entry FR-016 itself
authorizes and adds **W10**, the fullscreen toggle workflow, plus its test
homes and oracle. The **W11 drop round** (architecture's drag-drop decision,
AD-009, committed) adds no decision id either: it writes **W11**, the
gesture route's workflow, with the shell-side count check and rejected-drop
kind architecture routed down ("the workflow detail (count check + error
kind) is design's"), plus its test home and the AC-020 oracle — no message,
no capability, no config. The **first-render fix round** (T-017, repairing
finding F1 from T-016's measured leg) adds no decision id either: it
amends **C3's presentation gate** so its "first render is never lost" claim
holds against the measured emission-vs-subscription ordering — the
page-load flush keeps its `pending` slot and gains a replay path (the
bridge emits the existing `Refresh` as a startup request once its
subscription resolves; the shell re-derives the presentation from state) —
no message, no capability, no config.

- **Kind:** design definition (V-pipeline stage 4), artifact for
  **T-004** (basis: T-003, architecture DONE).
- **Read by:** the **implementation** stage (it writes code to these
  contracts, creates any file this document marks **PENDING** — none does
  since part 2 landed every file one listed — and finishes
  what the landed files marked **exists** still lack), the **test-design**
  stage (the component-test split in *Verifiability* is the skeleton it turns
  into cases — nothing here is a test), and the **owner** (DS-001, DS-002
  and — since this round — DS-009…DS-013 are decisions with owner-visible
  effect: how the payload crosses, the configuration that keeps the webview
  walled off, where copy/search/theme live inside the surface, and how the
  two watch items are called).
- **Input:** `docs/architecture.md` — the boundaries this document must
  **satisfy and never redraw** (components C1–C8, dependency rules D1–D7 with
  their default-deny direction, the conformance table, AD-001…AD-009);
  `docs/system.md` (stack verdict SW-001…SW-012, the confirmed envelope, the
  six-command gate, the external-interface table); `docs/requirements.md`
  (21 ACs / 16 FRs in its post-amendment state, including FR-010 association,
  FR-011 path-launch, O8's FR-012 search / FR-013 copy / FR-014 skins, O9's
  C-005 and O11's FR-016 fullscreen). Requirement ids (`FR-…`, `NFR-…`,
  `AC-…`), system ids (`SW-…`, `P…`, `Q-…`) and architecture ids (`C…`,
  `D…`, `AD-…`) are citations back to those files, which remain
  authoritative for *what* and *why*.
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
system.md already fixes. The O8/O9 round adds none either: W7–W9 build
FR-012/FR-013/FR-014 with **no new dependency in either tree** (the frontend
adds none — find, skins and canvas rasterization are engine built-ins
[known: HTML canvas, CSS custom properties, DOM]; the one new component
anywhere is the clipboard plugin, which is architecture's own D1 + command-6
row), **six commands stay six**, storage stays none-persist and the network
stays none. The O11 round adds none either: W10's toggle is one
already-granted getter plus one capability-gated core command — no new
dependency in either tree, no contract type, no fifth message, storage and
network unchanged, **six commands stay six**. The W11 drop round adds none
either: the native events already arrive shell-side (AD-009) — no contract
type, no fifth message, no capability, no config change, no dependency, no
new number, storage and network unchanged, **six commands stay six**. The first-render fix round adds none
either: it reuses the existing `Refresh` as the bridge's startup request —
no contract type, no fifth message, no capability, no config change, no
dependency, storage and network unchanged, **six commands stay six**.
File markers in this document read: **exists** = landed in the tree (checked on
disk this round), **PENDING** = genuinely not created yet — and no marker
reads PENDING today: part 2 landed every file one listed (see *Landed vs
pending* in the Overview).

## Overview — inherited boundaries, chosen internals

Architecture fixed *where the lines are*; this stage decides *what sits
inside them*. Nothing below moves a line: mdcore still knows nothing of
Tauri (D2), the contract still carries serde types only (D6), the bridge
stays the sole frontend importer of Tauri APIs (D5), and the runtime still
writes nothing (SW-007). The two tensions are resolved as **DS-001**
(RenderPayload ownership) and **DS-002** (the `withGlobalTauri` pin); both
state the D-rules they respect. The O8/O9 round adds five more decisions in
the same form — **DS-009…DS-013** (the fourth crossing message, the copy
controls, search, skins plus watch item (a), and watch item (b)) — and none
of them moves a line either: same D-rules, same six commands, same
no-persistence and no-network scope. The **O11 round** likewise adds no
decision id: it amends **DS-002**'s capability floor by exactly the one entry
FR-016 authorizes (`core:window:allow-set-fullscreen`, architecture's
Sec-Fullscreen) and adds **W10** below — no message, no dependency, the
crossing set still four, same six commands. The **W11 drop round** takes the
same shape: **W11** below plus the drop-intake gate in C3's contract — the
mechanism is architecture's (AD-009: native events, shell-side), so this
round adds no message (the set stays four), no capability, no config change,
no dependency, same six commands. The **first-render fix round** likewise
adds no decision id: it amends C3's presentation gate — the page-load flush
gains a replay through the existing `Refresh` (the bridge's startup
request, answered state-side) — and the rows that quote it; no message (the
set stays four), no capability, no config change, no dependency, same six
commands.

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
  registration/            C7 repo-owned bare-exe scripts (exists — T-005)
  tools/                   C8 (verify.mjs, gen-fixtures.mjs — exists — T-005;
                           build-frontend.mjs — exists since part 2, 2f7aaa5)
  fixtures/                generated test inputs (gitignored)
  docs/
```

**Landed vs pending, read on disk this round:** exists — `mdcore/`,
`watcher/` and `ipc-contract/` (the workspace `members` line reads exactly
the four crates: mdcore, ipc-contract, watcher, src-tauri), `src-tauri/`
(main.rs with the two DS-002 pin tests, `tauri.conf.json`, `capabilities/`,
icons), `frontend/` (`index.html` from part 1; `contract/`, `render-surface/`
and `bridge/` sources plus `entry.ts` since part 2), `registration/`,
`tools/`, `fixtures/`, plus the build-plane configs (`Cargo.toml` workspace,
root `eslint.config.js`, `deny.toml`, `package.json` + lock, `tsconfig.json`);
**PENDING** — none. Part 2 landed every entry this block once listed as
pending — 9e5d049 brought `ipc-contract/` and the TS mirror, 2f7aaa5 brought
`watcher/`, the frontend sources and the bundler wiring (Files table below)
— so this snapshot and the Files table's "exists since part 2" read one
truth.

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
intake at cold start and on instance-forward, the native open dialog, the
FR-015 drag-drop intake (native drop events, Rust-side),
read-only file read, the single open pipeline, process exit — the only
component allowed to import Tauri APIs (D1), and nothing may depend on it.

**Contracts (type-level):**

```text
shell::LaunchArgs::parse<I: IntoIterator<Item: Into<OsString>>>(args: I) -> LaunchArgs
LaunchArgs { path: Option<PathBuf> }        // first argument only; no flag grammar in v1

shell::open_path(path: &Path) -> Result<RenderedDocument, ReadError>
shell::to_payload(result: Result<RenderedDocument, ReadError>) -> RenderPayload   // DS-001

shell::drop_intake(paths: Vec<PathBuf>) -> Result<PathBuf, ReadError>   // FR-015 gate: one .md file (W11)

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
  File→Open dialog, the single-instance forward, the watcher's re-read and
  the drop (W11) — there is exactly one place a document enters the app,
  which is what lets FR-001, FR-002, FR-011 and FR-015 all land on identical
  behavior ("a second route, not a second pipeline").
- `to_payload` is the DS-001 conversion — shell-owned because the shell is
  the only component that may depend on both mdcore and ipc-contract (D1).
- `ViewerState` governs side effects, not display: a watcher exists only in
  `Document`; refresh eligibility falls out of the states too — `Document`
  re-reads, `Unreadable` re-presents its recorded reason (no path to
  re-read), only `Empty` is a no-op (nothing to present) — since the
  first-render fix, whose `Refresh` arm answers state, not F5 alone;
  every successful open replaces state wholesale, so FR-002's
  "replace, never merge" holds at the state level as well as in the DOM.

**Dialog and menu.** The native open dialog is shell-owned (architecture C3)
and is triggered by the app's own **File → Open…** menu item (accelerator
Ctrl+O / Cmd+O), built by the shell at setup. That is a deliberate choice
(DS-006): the dialog trigger stays on the Rust side, so opening a file adds
**no** crossing message — the set is architecture's four (render payload,
refresh trigger, block-error, and since O8 the clipboard write), and a
webview "Open" button would have been a fifth message *and* a dialog
permission the capability floor already denies (DS-002). The dialog filters
`*.md` (FR-001); cancelling it changes nothing.

**Drag-and-drop intake (FR-015, architecture AD-009).** The native drop
events arrive Rust-side: the shell registers the runtime listener
(`Builder::on_webview_event`, the callback architecture measured) where
`open_path` already lives, so the drop joins argv and the dialog as intake
owned by C3 — `dragDropEnabled` stays at its default `true` and no config
key exists to touch. `drop_intake` is the **count check**, and it runs
*here, before any open*: the `paths: Vec<PathBuf>` payload is first held in
this callback (D1 — the shell is the only component that may touch Tauri,
and the webview receives no path at all, since relaying one would be the
fifth crossing message), file access is shell-owned (C3; DS-002's no
frontend `fs:*` floor), and a render-side check would need a path it can
never hold. Its rejection kind is the existing `NotTextFile` — "not a single
accepted document" — so the contract, its mirror and the round-trip sample
set grow **nothing** for the drop (architecture measured the `Unreadable`
surface as AC-020's error and says design amends no enum for it). W11 walks
the gesture, the gate and the rejected-drop path in order.

**Presentation gate.** Tauri events are not replayed to late listeners
[known: Tauri event semantics], and the first payload can finish before the
webview has subscribed. The shell therefore holds
`pending: Option<RenderPayload>` and flushes it from the page-load hook;
after page load, emits go straight out — and because the flush alone can
still race the subscription (the defect record below), the gate has a
second half: once the bridge's `listen()` subscription resolves, the bridge
emits the existing `WebviewToShell.Refresh` as a **startup request**, which
the shell's `Refresh` arm answers by re-deriving the presentation from
state — `Document` ⇒ re-run the one open pipeline (W2 steps 4–6),
`Unreadable` ⇒ re-present the recorded `ReadError` as the same
`RenderPayload::Unreadable` (no path is held, so no re-read; recovery stays
File→Open — W6(a)), `Empty` ⇒ silent no-op (nothing was ever held). The
answer comes from *state*, not from `pending`, so it also repairs any other
emission that raced ahead of the subscription (a watcher re-read landing
during startup). Both halves are shell/bridge wiring over existing
messages: `pending` stays shell-internal state — no crossing message is
added for it, and with the replay path the first `render` is never lost.

**Ordering guarantee — what prevents the race now.** `listen()` resolves
only after its registration invoke completes [measured from the vendored
source `node_modules/@tauri-apps/api/event.js`: `listen` returns the
`plugin:event|listen` invoke], so every emit issued after that instant
reaches the listener. The startup request is emitted after that instant by
construction, and the shell's answering emission is causally downstream of
receiving it — it therefore happens after the subscription, always. The
page-load flush is safe in both interleavings: flush **after** the
subscription ⇒ the first payload is delivered directly; flush **before** it
(the measured case) ⇒ that emission's loss is irrelevant, because the
startup request re-derives and re-delivers; subscription before page load ⇒
the startup answer is held in `pending` and flushed at page load to an
already-registered listener. No interleaving leaves the first presentation
undelivered. Residual, accepted and stated: when the flush already
delivered post-subscription and the startup answer emits as well, `present`
runs twice for one payload — idempotent under FR-002's replace semantics
(same bytes unless the file changed mid-flight, where the newer read wins);
no user-visible difference. A rejected `listen` is logged console-local:
with no listener no message can reach the page, so there is nothing to
replay and no retry loop is invented (Q-006).

**First-render race — defect record (T-017; found by T-016,
review-confirmed).** The pre-fix text of this paragraph claimed: "Tauri
events are not replayed to late listeners … holds
`pending: Option<RenderPayload>` and flushes it from the page-load hook, so
the first `render` is never lost"; W2 step 6 repeated it ("`pending`
flushes at page load if the webview is not subscribed yet, so the first
payload is never lost") and the error-handling row repeated it again
("buffered in `pending`, flushed at page load"). The claim held only under
an ordering the design never stated: T-016 measured page load at **+717
ms** while the bridge's async `listen` completed at **+718-720 ms** — the
flush emitted the held payload into no listener and nothing replayed it, so
AC-010's first render missed the 2000 ms bound in **5/5** runs (nothing
presented inside a 10 000 ms window; F5 rendered at min 1520 ms, n=5 —
pipeline fine, first payload lost), and the reviewer reproduced the loss
**3/3** (`loadEventFired` → `listen` → empty final state). Implementation
cannot fix this alone: the protocol — when the shell may emit and what
re-requests delivery — is design-owned (the message set, the W-row ordering
and the risk row live in this document), the implementation tests this
document's letter
(`the_first_payload_is_held_until_page_load_then_flushed_once`), and the
closed four-message set constrains the space: no capability, no fs, **FOUR
stays FOUR**. Candidates judged: **(b)** a subscription-ready signal is a
**fifth** message — forbidden (architecture measured the set at four; C4's
enum is closed); **(c)** "flush only after a frontend-ready indication"
needs the webview to *send* that indication — a fifth message unless it
reuses an existing one, in which case it collapses into (a); **(d)**
shell-side re-read/flush "on connect" has no signal to fire on —
`on_page_load` is the closest shell-side hook and T-016 measured it firing
*before* the subscription resolves, so no shell-side-only ordering exists;
moving the flush behind "a bridge-confirmed listen" makes the bridge's
confirmation the mechanism, which is (a). **Chosen: (a)** — the bridge
emits the existing `WebviewToShell.Refresh` after subscribing (the startup
request), answered by the state-derived re-presentation above. Feasibility
verified both ways: the shell-side `Refresh` arm already exists
(`handle_webview_message`'s `Refresh` case → `run_open`,
`src-tauri/src/pipeline.rs`), while design's W-rows as written did **not**
permit an unprompted emit (C4's channel note, C6's F5 bullet, W1 step 4,
W4 step 5 and the risk row all tied `Refresh` to the user's F5) — those
rows are amended here, in this fix. Crossing impact: **none** — no variant,
no wire spelling (`"refresh"` unchanged), no round-trip sample change, no
capability entry, no fifth message; only `Refresh`'s *trigger* semantics
widen (F5 **or** the startup request), which the C4 restatement, the
W-rows and the risk rows carry.

**Single instance** (architecture AD-003): the shell registers
`tauri-plugin-single-instance` at setup [known]; its callback re-enters
`LaunchArgs::parse` on the already-running instance and re-enters the open
pipeline — never a second window, never a dialog (FR-011).

**Clipboard writes (O8, since this round).** The shell owns the system
clipboard (architecture C3/AD-006) and is the only component that touches
it. Its `webview-to-shell` listener gains exactly one arm with an outside
side effect — `WriteClipboard(ClipboardWrite)` — routed through a one-method
port so the mapping is testable headlessly instead of only against a live OS
clipboard:

```text
trait ClipboardPort { fn write(&self, payload: ClipboardWrite) -> Result<(), ClipboardError>; }

// production impl, Rust-side only (architecture: the plugin's JS package is never imported):
//   Text(s)         => plugin.write_text(s)
//   ImagePng(bytes) => tauri::image::Image::from_bytes(&bytes) → plugin.write_image(&[img])
```

- **Write-only, never read** (architecture's interface rule): this design
  names no call to `read_text` / `read_image` anywhere, and the command-4
  unit below asserts the port never observes one.
- The PNG decode rides tauri's optional **`image-png` feature** — a feature
  of an already-allowed dependency (D1: "Tauri APIs"), not a new direct
  dependency, so no manifest grows an edge; the transitive `image`/`png`
  crates enter `Cargo.lock` like the plugin's own transitives and become
  command 6's set to check (both dual-licensed MIT/Apache-2.0, on the
  approved sixteen) **[known: docs.rs tauri 2.12.0 feature list and
  `tauri::image::Image::from_bytes` gating, plus tauri-plugin-clipboard-manager
  2.5.0's `write_image(&[Image])`, read this round]**.
- A `ClipboardError` (clipboard busy, decode failure) ends the copy workflow
  with a log line and no UI — FR-013 defines no failure oracle, and this
  design invents no error surface (Q-006 discipline).

### C4 — ipc-contract

Responsibility (architecture C4): the message types crossing the shell ⇄
webview boundary — types only, serde only, no behavior (D6). Design pins the
physical form: **a workspace crate (Rust) plus a TypeScript mirror under
`frontend/contract/`**. The crate's manifest declares serde and nothing
else, so D6 is checkable exactly like D2 (gate commands 3 and 4 build it;
the manifest is read in review).

**The message set — closed, one channel per direction; FOUR since O8:**

```text
// event channel "shell-to-webview" — payload:
enum ShellToWebview { Render(RenderPayload) }

// event channel "webview-to-shell" — payload:
enum WebviewToShell {
    Refresh,                                // explicit re-open (SW-004, Q-002) — F5 or the startup request (C3's gate fix, W2 step 9)
    BlockError(BlockError),                 // FR-007 reporting
    WriteClipboard(ClipboardWrite),         // O8's fourth message — FR-013(ii)/(iii)
}

ClipboardWrite =                           // architecture's tagged `text | image-png` payload
    | Text(String)                         // FR-013(iii): math markup, delimiters as written
    | ImagePng(Vec<u8>)                    // FR-013(ii): PNG bytes of one rendered diagram
```

Serde externally tagged (serde's default JSON form): `{"render": …}`,
`"refresh"`, `{"block_error": …}`, and — the fourth —
`{"write_clipboard": {"text": …}}` / `{"write_clipboard": {"image_png": […b]}}`
— the variant names *are* the contract, and the TypeScript mirror parses the
same JSON. **Wire spelling — this stage's handoff from architecture, stated
once:** architecture names the message `write-clipboard` and the payload
`image-png` at its interface level; the wire form follows the convention the
set already uses — snake_case, exactly like `block_error` — so the strings
are `write_clipboard` and `image_png`, pinned by the round-trip test. One
channel per direction makes each direction enum the **closed** message set:
a new crossing message would be a new variant that both sides must then
handle, and today that set is exactly architecture's **four** messages
(render payload, refresh trigger, block-error, write-clipboard —
architecture's C4 row and copy section; three before this round, and no
other O8/O9 item adds a fifth — the first-render fix adds none either, it
*reuses* `Refresh`). `Refresh` is webview→shell because it carries the
explicit re-open — the user's F5, and since the first-render fix the
bridge's post-subscription startup request (C3, W2 step 9), both answered
by the same state-derived arm; the trigger widening adds no variant and no
spelling, so the set stays four. The file-watch trigger never crosses — it
lives watcher→shell in-process (D3).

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
- **`ClipboardWrite` carries bytes as `Vec<u8>` — a decision, not a
  default.** The JSON number array is verbose, but the alternatives to it
  each carry a real cost: base64 needs an encoder on the webview side and
  a decoder in the shell, and the only dependency-free home for that decode
  is hand-rolled shell code — it adds no dependency and imports nothing, so
  it breaks no D-rule, but it is code to write, test and keep — while the
  crate route violates D1's default-deny list (or D6's serde-only manifest,
  if it lived in the contract), and either way base64-in-payload still
  ships the PNG as a JSON event string, costing size and latency on the
  wire and it does not escape Tauri's "not suitable for bigger messages" caveat
  (cited below). Bytes-over-the-wire is the honest shape: PNG is exactly
  what `canvas.toBlob('image/png')` yields and what `Image::from_bytes`
  consumes (C3). Size is stated, not waved away: Tauri's own guidance is
  that event payloads are JSON strings and "not suitable for bigger
  messages" **[known: Tauri v2 calling-frontend docs, read this round]**, so
  W8 pins the rasterization to the diagram's natural pixel size (no
  upscaling) — a flowchart lands in the tens-of-KB PNG class [estimate] —
  and AC-018's real-app copy run is the verification hook. If a platform's
  event channel refuses a payload of that class, that is a finding to carry
  **up** (the four-message set is architecture's; this file owns only the
  spelling) — never a silent redesign at implementation time.
- **`WriteClipboard` crosses on user action only** — no shell state change,
  no `ViewerState` transition (W8), and the shell side is write-only: the
  plugin's read APIs are named nowhere in this design (architecture's
  interface rule).
- The **round-trip test** (gate command 4, architecture's conformance table)
  is unchanged by DS-001: its subject is these contract types — sample JSON
  parses on the Rust side and against the TypeScript mirror, and drift on
  either side fails the test. Since O8 the sample set it pins is **all four
  messages**, both `ClipboardWrite` variants included (architecture's C4
  conformance row).

### C5 — render-surface

Responsibility (architecture C5, part P3): hold the single DOM copy of the
document, run bundled offline mermaid.js and KaTeX on the placeholders
(SW-003), draw per-block error badges (FR-007), present by replacement —
never merge (FR-002) — and, since O8, host the three reading affordances
**inside this boundary**: the find bar (FR-012), the skin control (FR-014)
and the per-block copy controls with their canvas rasterization (FR-013),
all contract-free except the single copy message the bridge forwards.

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
  resolve on their own). The swap also **invalidates the find state**:
  `FindState` clears and `FindIndex` drops — O(1), no text re-walk inside
  NFR-PERF-002's 300 ms window (system.md's mandate 2, carried structurally
  in W7).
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
  contract mirror and the bundled assets (D4) and still knows nothing about
  the bridge — the module form of architecture's C5 rule that its one
  shell-bound emission reaches the shell only *through* the bridge (O8's
  `write-clipboard` is dispatched the same way — see the imports bullet
  below).
- Imports: the TypeScript mirror, the bundled static assets. It may not
  import `@tauri-apps/*` (D4). Since O8 it **does** host interactive
  controls — the find bar, the skin control and the per-block copy
  affordances — and every one of them stays inside the surface: controls
  either change local state only (find, skins — contract-free, exactly
  architecture's search/skins sections) or dispatch a DOM CustomEvent the
  **bridge** forwards (`mv:write-clipboard`, the DS-007 pattern applied a
  second time). No control reaches the shell except through the bridge —
  architecture C5's rule stands: its "only shell-bound emission … sent
  through the bridge".

**The O8 surface — three controls, one mounting rule:**

- **Mounting:** render-surface's module *self-mounts* — it registers its
  document-level keydown (Ctrl/Cmd+F, FR-012's platform-standard shortcut)
  and a delegated click handler for its controls at module load. The entry
  script imports bridge, bridge imports `present`, and that import is what
  loads the module — so **no second export appears** on render-surface and
  D5's edge stays literally the `present` entry, while the chrome (and the
  launch-default skin, W9) exists before any document does (W1).
- **Find bar** (W7): a chrome strip across the top of the document viewport —
  query input, match count, previous/next, close — owning `FindState`
  (Data structures). It never crosses the boundary.
- **Skin control** (W9): a three-way segment at that strip's right end —
  dark | bright | system, exactly FR-014's three skins — owning
  `SkinState`. It never crosses the boundary either.
- **Copy affordances** (W8): **placement is this stage's** (FR-013
  delegates it — "its placement and appearance belong to the design stage"):
  one control per rendered diagram and one per rendered formula, all plain
  focusable `button`s revealed on hover and persistent on keyboard focus —
  a corner button on the diagram figure, a corner button on a display-math
  block, and an adjacent chip on an inline `$…$` run (FR-013(iii) names
  `$…$` markup as a payload, so that formula needs a control too — a named
  payload with no way to reach it would be a dead clause). The payload
  sources are already in the presented DOM: each math placeholder carries
  its original markup (C1's placeholder invariant) and the diagram's
  resolved SVG sits in its block — no lookup outside `present`'s output.
- **Figure canvas (watch item (a), decided in DS-012):** every diagram
  figure sits on a fixed light-neutral canvas that is **not** one of the
  skin variables — mermaid's pixels are content (FR-014's fence) and the
  surface under them keeps contrast in all three skins.

### C6 — bridge

Responsibility (architecture C6): the **sole** frontend module allowed to
import Tauri APIs (D5); delivers payloads into render-surface and sends
signals back.

**Allowed surface — exhaustive:**

```text
imports:  @tauri-apps/api/event  (listen, emit)        // Tauri frontend API  — D5
          @tauri-apps/api/window (isFullscreen, setFullscreen)  // O11 fullscreen chord — D5
          frontend/contract/*    (the TS mirror)        // C4 mirror           — D5
          render-surface         (only `present`)       // D5, literally one entry

exports:  start(): void        // called once by the page's entry script; nothing else imports bridge

DOM:      window keydown → F5 (explicit refresh)        // SW-004 / Q-002
          window keydown → F11 / Ctrl+Cmd+F (fullscreen chord, since O11)  // FR-016 → W10
          document listener for "mv:block-error"        // C5's CustomEvent — not a module edge
          document listener for "mv:write-clipboard"    // C5's copy CustomEvent — not a module edge
```

- `start()` subscribes the `shell-to-webview` channel and routes
  `ShellToWebview.Render` to `present(payload)` — no interpretation, no
  conversion (DS-001 puts conversion on the Rust side; the mirror type is
  the same type on both sides). **Since the first-render fix**, once that
  subscription promise resolves the bridge also emits
  `WebviewToShell.Refresh` — the startup request C3's presentation gate
  replays through (W2 step 9) — and a rejected `listen` is logged
  console-local with no retry loop (Q-006: a page no listener can reach
  cannot be told anything).
- F5 emits `WebviewToShell.Refresh` (the user's trigger; the startup
  request above is the same message from the second, startup trigger); the
  `mv:block-error` listener emits
  `WebviewToShell.BlockError`; the `mv:write-clipboard` listener (O8)
  emits `WebviewToShell.WriteClipboard(payload)` **unchanged** — the bridge
  never inspects or converts the payload (the pass-through rule of DS-001
  applies to it too), and it never imports the plugin's JS package: the
  message *is* the only path to the clipboard, which is what keeps D4/D5
  literal. The first two are fire-and-forget signals the shell owns the
  answer to; the third is fire-and-forget with the shell's clipboard write
  as its answer. The explicit re-open via File→Open remains available
  as well (SW-004 keeps it).
- The fullscreen chord (O11, traced in W10) reads `isFullscreen()` and calls
  `setFullscreen(!current)` — Tauri **core window commands** over IPC, gated
  by DS-002's capability entry, deliberately *not* crossing messages: the
  contract gains no type, and architecture measured the four-message set
  unchanged (no fullscreen type anywhere in the contract or its mirror).
- It may not: be imported by render-surface (D4's direction), export
  anything to it, contain parse or presentation logic, or open dialogs — the
  window holds no dialog permission at all (DS-002's capability), so the
  crossing inventory cannot grow sideways. Its imports grew by exactly one
  line in O11 — `@tauri-apps/api/window`, which D4/D5 cover exactly as they
  cover today's imports (architecture's Sec-Fullscreen: their rows read true
  unchanged); three entries stood through O8, four stand now, and the
  plugin's JS package stays out.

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
generator, and **the lint configurations the six commands read**. Status on
disk this round: the driver and the fixtures **exist** — implementation part
1 (T-005) landed `tools/verify.mjs` (read this pass: exactly system.md's six
steps, 1-fmt … 6-deny, with the npm license inventory inside step 6) and
`tools/gen-fixtures.mjs` with the generated `fixtures/` set (basic, mermaid,
math, malformed, 100 KB, 1 MB, 10 MB), plus `eslint.config.js` (read this
pass: the flat config over `*.js` and `*.ts` with the D4/D5 and DS-002 rules
bound) and the two DS-002 config-pin tests in `src-tauri/src/main.rs`. This
design adds the content shape of the lint config, because that is where two
decisions of this stage become checks:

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
  `mv:block-error` / `mv:write-clipboard` events (the second, since O8, is
  the first pattern reused verbatim: the DOM is the reverse path, a
  CustomEvent is not a module edge — D4/D5 stay literal). Every hop is a
  typed signal; nothing polls.
- **State** — `ViewerState` (Empty / Document / Unreadable) decides which
  side effects are legal: a watcher only in `Document`, refresh
  re-deriving only what the state holds (re-read in `Document`, the
  recorded reason in `Unreadable`, nothing in `Empty` — the first-render
  fix's answer), recovery only through an open. Three states, plain
  transitions, no class hierarchy.
- **Adapter (one function)** — `to_payload` adapts mdcore's parse-internal
  `RenderedDocument` to the wire `RenderPayload` (DS-001): one place, one
  direction, one test.
- **Port (one method)** — `ClipboardPort` (C3) puts the OS clipboard behind
  a one-method trait, so O8's write mapping is a recording-fake unit inside
  gate command 4 rather than behavior only a live app can exhibit — QA-003
  extended to the clipboard edge.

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
variant-for-variant (the round-trip test's subject — **all four messages**
since O8). `ClipboardWrite` joins the same set: `Text` is a `String`
(UTF-8-safe by construction), `ImagePng` is `Vec<u8>` (number-array-safe on
every JSON path) — still no path, no handle and no image *type* crossing.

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

**`render-surface::FindState` / `FindIndex` (O8 search — C5-internal, no
contract type):**

```text
FindState  { open: bool, query: String, matches: Vec<MatchRange>,
             current: Option<usize>, epoch: u64 }
FindIndex  { segments: Vec<TextSegment>, epoch: u64 }   // built lazily; dropped by present()
TextSegment { node: Text, start: usize }                // a live DOM text node + its text offset
MatchRange  { start: (Text, usize), end: (Text, usize) } // document order
```

Invariants: the index holds **node references and offsets, never a copy of
the document text** (system.md's mandate 3 — a small structure over
already-counted text, MEM-001's single-DOM rule kept literal); it exists
only between the first find invocation and the next `present` — nothing
builds at first paint (mandate 1), and the drop at `present` is O(1) with
no synchronous re-walk inside PERF-002's 300 ms window (mandate 2);
`matches` is derived per query and lives in memory only (SW-007 — no search
state is ever persisted).

**`render-surface::SkinState` (O8 skins — C5-internal):**

```text
SkinState { skin: Skin },   Skin = Dark | Bright | System   // exactly FR-014's three
effective = Dark | Bright                                   // derived: System resolves via prefers-color-scheme
```

Invariants: the launch value is always `System` — nothing is read at
startup (SW-007; FR-014's not-remembered rule); the state is one enum in
memory and is never written anywhere; the diagram figure's canvas
(`--mv-figure-canvas`) is deliberately **outside** the skin variable set, so
switching skins can never move figure contrast (FR-014's content fence —
DS-012, watch item (a)).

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
message set all still match architecture's own (four messages since O8 —
the same set architecture's Interfaces bullet lists, spelled per C4's
convention).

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
  (`src-tauri/capabilities/default.json`): since O11 the window's
  `permissions` array is
  **`["core:default", "core:window:allow-set-fullscreen"]`** —
  `core:default` stays the app capability (the event surface the four
  messages use: since O8, `core:event:default` carries both channels, the
  plugin is called Rust-side and needs no frontend permission) and the
  fullscreen permission joins it per architecture's Sec-Fullscreen
  authorization (FR-016 demands the window-state change itself; measured
  there: `allow-set-fullscreen` exists in the manifest but is absent from
  `core:window:default`). Everything else stays denied: no
  `dialog:*` (the dialog is Rust-side, C3), no `http:*` (Q-003: no network
  capability), no frontend `fs:*` (file access is shell-owned, C3/D1) — and
  the manifest's `allow-set-fullscreen-on-monitor` /
  `allow-set-simple-fullscreen` deliberately stay out (one window, one
  chord — architecture's no-invented-scope note).
- **The O11 floor growth — config and expected set move in ONE round.**
  Architecture's handoff is explicit: this design amends DS-002's floor
  first, and implementation applies the config **and** the pin test together
  (a review-visible policy change, like any capability diff, never a silent
  flip). The pair, written out so neither side can be applied alone:
  1. `src-tauri/capabilities/default.json` — `permissions` reads exactly
     **`["core:default", "core:window:allow-set-fullscreen"]`** (the new
     entry second; the file's own `description` line names the floor, so it
     is rewritten with the array).
  2. the command-4 config-pin test `capability_is_core_default_only` — its
     EXPECTED SET grows from `["core:default"]` to exactly
     **`["core:default", "core:window:allow-set-fullscreen"]`**, and its
     assertion message ("must be exactly `core:default`") is reworded to
     the new set.
  Applied together they pass; applied apart — either direction — gate
  command 4 fails, which is the pairing working. The deny-list meaning of
  the pin is otherwise unchanged: *nothing but these two entries*.
- **The contrast, stated once (architecture's wording, in step with the
  capability-application sync):** this entry
  is no precedent for the still-declined `core:window:allow-set-theme`
  (DS-013). Architecture no longer compresses FR-014's scope to state it:
  FR-014's own text applies the skin *to the whole window: title bar/chrome,
  document background, text, and controls*, and where that scope lands - the
  native title bar CSS cannot reach - is this document's **DS-013** to
  decide - and FR-016 asks for the *window state change itself*. The asymmetry is
  requirement-demand: FR-016 demands the mechanism, so the minimal surface
  that carries it sits inside the requirement's authorization (the same
  argument that authorized FR-013's clipboard plugin) — while FR-014 never
  demanded a capability, so `allow-set-theme` stays declined.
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
window and no global API, everything the webview can do reaches the shell
either as one of the four contract messages or — since O11 — as the single
capability-gated core command `set_fullscreen` (W10), which adds no contract
type at all. The message set therefore stays closed at architecture's four:
O8's `WriteClipboard` rides the same event surface (`core:default` unchanged
by that round), and O11's fullscreen rides Tauri's own IPC — not a fifth
event (architecture measured the contract and its mirror free of any
fullscreen type).

## DS-009 — the fourth crossing message: `WriteClipboard` (O8 copy, decided)

**The tension.** Copy involves the shell (architecture AD-006: the plugin is
called Rust-side only), so two of FR-013's three payloads must cross the
boundary — while the set was closed at three, the capability sat at
`core:default` (O8's floor; the array's only later growth is DS-002's O11
fullscreen entry), and D4/D5 deny the frontend every Tauri access outside the
bridge.

**Decision: one new variant, nothing else grows.** `WebviewToShell` gains
`WriteClipboard(ClipboardWrite)` with `Text(String) | ImagePng(Vec<u8>)`;
C4 pins the wire spelling (`write_clipboard`, `text`, `image_png`) and the
round-trip pins all four messages; the bridge forwards it from C5's
`mv:write-clipboard` CustomEvent (DS-007's pattern, reused); the shell maps
it through `ClipboardPort` to the plugin (C3). Everything else stays exactly
where it was:

- **D4/D5:** no frontend module imports the plugin's JS package — the
  message *is* the only path to the clipboard, so the ESLint import denial
  still covers every frontend Tauri import, and bridge's import list does
  not change for this decision (three entries at O8; O11's
  `@tauri-apps/api/window` is C6's, not copy's).
- **Capability:** no entry added for copy — `core:default` carries both
  channels (`core:event:default`: `allow-listen` / `allow-emit`, read this
  pass from the scaffold's ACL manifest) and the plugin is invoked
  Rust-side, so its `clipboard-manager:*` entries stay absent
  (architecture's capability statement honored literally; the O11 growth in
  DS-002 is not copy's).
- **D1 / D2 / D6:** the contract only gains a serde enum (D6); mdcore never
  learns of it (D2); the plugin crate and tauri's `image-png` feature stay
  on shell's side of the edge (D1).
- **FR-013(i) crosses nothing** by design — selection copy stays the
  engine's native copy (W8 step 1).
- **No fifth message:** nothing else in O8/O9 needs to cross — search and
  skins emit nothing (architecture's search/skins sections) and the file
  dialog stays Rust-side (DS-006).

Cost: one variant pair, one listener arm, one round-trip row.

## DS-010 — copy controls and the clipboard port (W8's internals, decided)

**Placement — FR-013 hands it to this stage, so here it is:** one control
per rendered diagram and per rendered formula — a corner button on the
diagram figure (sitting on the fixed canvas), a corner button on a
display-math block, an adjacent chip on an inline `$…$` run (FR-013(iii)
names `$…$` markup as a payload, so that formula needs a control too);
hover-revealed, focus-persistent, keyboard-operable `button`s (C5 states the
rule, W8 runs it). Rejected: one global "copy block" toolbar button (the
reader must say *which* block — FR-013's affordance is per-block), and
copy controls on ordinary text (selection copy already owns that case; a
redundant control is UI the requirement does not ask for).

**Rasterization stays in the webview** (architecture's copy section): the
diagram exists only as resolved SVG inside the surface, and
`canvas.toBlob('image/png')` is an engine built-in — so no npm dependency
enters (C-005's JS side gains nothing) and Rust gains no SVG rasterizer
(the rejected alternative, architecture's reasoning).

**The shell-side seam:** `ClipboardPort` (C3) — a recording fake in gate
command 4 pins `Text ⇒ exactly one write_text`, `ImagePng ⇒ exactly one
write_image`, and **no read call ever** (write-only, architecture's rule,
now assertable headlessly); the production impl is the only place
`ClipboardExt` appears (D1).

## DS-011 — search: `FindState` + a lazy, single-copy index (W7's internals, decided)

**Decision:** search is C5-internal — a `FindState` over a lazily built
`FindIndex` of text-node references, indicated by an **overlay layer**
(rectangles from the match ranges' client rects) instead of wrapping matches
in DOM elements.

- The overlay never mutates the presented DOM: replace-never-merge and the
  single-DOM copy stay literal, and KaTeX/mermaid subtrees are never touched
  (no layout repair after a find).
- System.md's three-part index mandate becomes **structure, not hope**:
  lazy build off the first-frame path (mandate 1), O(1) invalidation at
  `present` so no re-walk happens inside the 300 ms window (mandate 2), node
  references with no copy of the text (mandate 3). Each is an invariant of
  the data structures above, so a regression shows up in review and in the
  AC-017 / AC-010 / AC-011 runs.
- Matching is plain case-insensitive literal text, with the query-length
  tail carried across adjacent segments (a phrase split across text nodes
  still matches; the carry is O(query), never O(document)) — no regex, no
  wildcards, no case toggle, no replace (FR-012's floor, C-003).
- No contract message, no capability, no dependency, no seventh command —
  architecture's search section honored; command 5 lints the TypeScript.

Rejected: `window.find()` (unstyleable indication, no count, no match list —
fails FR-012's four elements), and materializing one lowercased copy of the
whole document to match against (duplicates the 1 MB text — breaks mandate 3
and MEM-001's single-copy rule).

## DS-012 — skins: session-only `SkinState` over CSS variables; watch item (a) DECIDED

**Decision (FR-014):** `Skin = Dark | Bright | System` as a `SkinState`
inside render-surface, applied through a `data-skin` attribute whose CSS
custom-property sets swap document background, text, chrome, controls and
find bar; `System` resolves through `prefers-color-scheme` with a
`matchMedia` change listener so a live OS flip restyles the window; the
launch value is `System` and nothing is ever persisted (SW-007 — requirements
made the no-memory rule a *requirement*, so this is compliance, not a gap).
No contract message, no capability, no dependency (architecture's skins
section).

**Watch item (a) — diagram legibility over the dark surface: the call is a
legible canvas.** Of the three options architecture recorded (legible canvas
/ neutral diagram theme / explicit scope-out), the choice is **the fixed
canvas**, because:

- *The lever sits on the surface, not in the figure.* FR-014 fences diagram
  **pixels** as content ("not re-themed"); the watch is about what they sit
  on. Mermaid emits a literal palette over a transparent background
  **[known: mermaid's SVG rendering]**, so contrast is decided entirely by
  the surface beneath — the one thing this stage is allowed to move.
- *Both alternatives lose.* Forcing a neutral mermaid theme changes the
  figure's own pixels for no gain: a theme does not paint a background, so
  the canvas problem remains — a cost with no fix. Scoping out leaves dark
  mode with unreadable diagrams, an avoidable defect against US-007's
  "comfortable to read at any time", for the price of one CSS rule.
- *Mechanism:* `--mv-figure-canvas`, a fixed light-neutral value **outside**
  the skin variable set, is the diagram figure's background in all three
  skins — the figure looks identical dark-to-bright, exactly as content
  should, and no skin switch can move it.
- *Honest boundary:* formula glyphs are laid out from the document's text
  color **[known: KaTeX output inherits the surrounding `color` — it sets no
  independent text color]**, so math tracks the skin by inheritance and needs
  no canvas; if a fixture run shows any KaTeX element rendering in a fixed
  dark color, the identical fixed-canvas rule applies to the formula block —
  same mechanism, no new scope, settled in the same place (C5's figure rule).
- *Nothing escalates:* the fence stays as written — architecture's watch
  text routes escalation only if the fence itself would have to move, and it
  does not.

## DS-013 — native title-bar theming: watch item (b) DECIDED — deferred, with reason

**The call: out of scope this round; deferred to the owner with its costs
named.** In the order it resolves:

1. **What the oracle can see.** AC-019 observes the *document surface's*
   computed colors, and FR-014's mechanism (system.md's fixed choice) is the
   CSS variable set — the surface the session skin controls end to end. The
   native OS title bar is platform chrome CSS cannot reach (architecture's
   honest boundary, final).
2. **Route 1 — shell-side theme set — cannot work inside the fixed
   boundary.** A `set_theme` call needs `core:window:allow-set-theme`,
   which `core:window:default` does not grant **[measured: the scaffold's
   `src-tauri/gen/schemas/acl-manifests.json` — the default set carries the
   window getters, `allow-theme` among them, plus
   `allow-internal-toggle-maximize`, and not `allow-set-theme`]**; and the
   shell cannot learn the *session* skin without a signal — the OS
   preference alone cannot distinguish "the user chose bright while the OS
   says dark". That signal would be a fifth crossing message (architecture's
   four-count forbids exactly that), and capability growth *for the skin*
   is what architecture declined to authorize (FR-014's boundary — the
   asymmetry is stated once, in DS-002).
3. **Route 2 — a webview-drawn title bar (`decorations: false`) — carries a
   measured cost the sketch did not.** Pure decoration is capability-free,
   but a *usable* borderless window needs the drag region
   (`allow-start-dragging`) and the buttons (`allow-minimize`,
   `allow-close`) — none of them in `core:window:default` **[measured: same
   ACL manifest]** — so this route costs three capability grants plus
   redrawing macOS's traffic lights ourselves: a window-chrome redesign on
   all three platforms that FR-014 never asked for (it asks for skins).
4. **Therefore:** the app's own chrome — top strip, controls, find bar,
   document surface — *is* skinned (that is the "title bar/chrome" a reader
   sees inside the window), and the **native** title bar follows the
   platform preference, which is platform behavior. If the owner reads
   FR-014 as demanding the native bar too, that is a requirements-round
   decision with the two routes' costs above on the table — an escalation,
   never a hidden capability bolted on during implementation.

Closed here so the watch item carries a decision instead of drifting.

## Files — landed state and content shape

Status read on disk this round: **every** entry below reads **exists** —
T-005's scaffold plus part 2 (9e5d049 brought `ipc-contract/` and the TS
mirror; 2f7aaa5 brought `watcher/`, the frontend sources, the bundler wiring
and the zlib pin) — each cell states what the file does, and no entry is
uncreated, so none of them is pending (the Overview's *Landed vs pending*
block reads the same truth).

| File | Component | Content shape (what it does) |
|---|---|---|
| `src-tauri/tauri.conf.json` | C7 | **exists** (T-005; read this pass): app identity (`productName` MarkdownViewer - the FR-009 name), window, `app.withGlobalTauri: false` (DS-002), `bundle.fileAssociations` - the **single** `.md` association declaration (ext, name, description, mimeType, role) feeding all three OS emitters (SW-006) - Windows `bundle.targets: ["nsis"]` (AD-002), `bundle.windows.nsis.installMode: currentUser`. **Part 2 (2f7aaa5) landed what this pass marked pending:** the build rewiring - `beforeBuildCommand`/`beforeDevCommand` (`npm run build`) and the built static tree as `frontendDist: "../dist"` (superseding the part-1 `../frontend` value this pass read; bundler row below) - and architecture's O9 compliance pin `bundle.windows.nsis.compression: "zlib"` - **absent when this document read the file** (the shipped compressor was then the LZMA default), the key now EXISTS, so the shipped compressor is zlib (pinned by command 4's `nsis_compression_is_pinned_to_zlib_and_associations_stay_intact`); this row routed it to part 2 per architecture's handoff, and part 2 landed it. |
| `src-tauri/capabilities/default.json` | C3/C7 | **exists** (T-005; read this pass) and **O11 pair APPLIED (implementation's O11 round):** `permissions` reads exactly `["core:default", "core:window:allow-set-fullscreen"]` - `core:default` is the event channel both directions use, the second entry is O11's single fullscreen permission; explicitly no dialog, no HTTP, no frontend filesystem permission (DS-002, Q-003, D4), and the file's floor-describing `description` line was rewritten with the array. Unchanged by O8: the fourth message rides the same channel (DS-009). Applied in ONE motion with the pin test's expected set (DS-002's pair, architecture's handoff) - either half alone fails gate command 4. |
| `registration/register.ps1` | C7 | **exists** (T-005; read this pass): the bare-executable HKCU fallback, user-run, no admin rights [known: HKCU]: writes the `.md` extension key and its `OpenWithProgids` entry under `HKCU\Software\Classes`, the ProgId key (friendly name, icon) and `shell\open\command` = `"<path>\MarkdownViewer.exe" "%1"` — the same command line the installer's verb emits. Build-plane tooling; the runtime app never writes the registry (architecture's runtime boundary). |
| `registration/unregister.ps1` | C7 | **exists** (T-005): the mirror — deletes exactly the keys `register.ps1` created and nothing else — the bare path's uninstall-cleanup counterpart (architecture's association table). |
| frontend build config (bundler config) | C8/build | **exists since part 2 (2f7aaa5; read this pass)** - `tools/build-frontend.mjs`, the design this row then marked PENDING: typechecks the TypeScript tree (`tsc --noEmit`), transpiles it (mirror, render-surface, bridge) with the pinned **esbuild-wasm** into the static directory `tauri.conf.json` names (`dist/`), and copies the pinned `mermaid`/`katex` npm dist into the bundle (SW-003/Q-003: offline assets, pinned once in `package-lock.json`). No network imports; runs via `beforeBuildCommand`, i.e. under `tauri build`/`tauri dev` - not as a seventh gate command. |
| `eslint.config.js` (ESLint 9 flat) | C8 | **exists** (T-005's gate-gap round; read this pass): gate command 5 over `*.js` **and** `*.ts` with typescript-eslint bound — `no-restricted-imports` on `@tauri-apps/*` outside `bridge/` (D4/D5), the global-API ban in all four identifier forms (DS-002), declared path scopes for vendored assets and `node_modules/` (system.md's no-suppression rule), zero-warning semantics matching `--max-warnings=0`. The O8 frontend code (W7–W9) rides this command with no new command. |
| `tools/verify.mjs`, `tools/gen-fixtures.mjs` | C8 | **exists** (T-005; read this pass): behavior fixed by system.md's gate table — the driver carries exactly the six steps (1 fmt, 2 clippy, 3 build, 4 test, 5 eslint, 6 deny + the npm license inventory inside that step) with counted zero/zero; the generator is seeded and size-asserted, and produced the `fixtures/` set (basic, mermaid, math, malformed, 100 KB, 1 MB, 10 MB). Nothing in this design changes them. |

## Key workflows

Ordered steps, each naming the types it touches. Every workflow's oracle is
listed under *Verifiability* (W1 → AC-012, W2 → AC-016, W3 → AC-001/AC-002,
W4 → AC-011, W5 → AC-016, W6 → AC-006 and AC-007) — and since the O8 round,
W7 → AC-017, W8 → AC-018, W9 → AC-019 (the three new workflows below), since
O11, W10 → AC-021, and since the drop round, W11 → AC-020.

### W1 — cold start, no argument

1. The OS starts `MarkdownViewer.exe` with no arguments.
2. shell: `LaunchArgs::parse(env::args_os())` ⇒ `path: None`. No file work,
   no mdcore call, no watcher (architecture: zero arguments ⇒ empty viewer;
   QA-001: the shell does no document work before the window shows).
3. shell: window created and shown; File→Open menu built; single-instance
   plugin registered; `webview-to-shell` listener attached; state =
   `ViewerState::Empty`.
4. webview: loads the bundled static tree (offline, SW-003);
   `bridge.start()` subscribes `shell-to-webview` and wires F5, the
   fullscreen chord (W10), and the `mv:block-error` and `mv:write-clipboard`
   listeners (C6); once the subscription resolves it emits the startup
   `Refresh` (C3's gate fix) — a silent no-op here: `ViewerState::Empty`
   holds nothing to re-present (the path-launch leg is W2 step 9).
   render-surface's
   chrome — find shortcut, skin control, launch-default `SkinState = System`
   — mounted when its module loaded (C5's mounting rule; W9 step 1).
5. render-surface: the initial DOM is the empty state — `present` has not
   been called; the only way to get a document is the menu. The skin
   variables are already resolved (system ⇒ the OS preference), so the empty
   surface itself shows the launch skin.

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
   (`pending` flushes at page load if the webview is not subscribed yet;
   if that flush still loses the race — T-016 measured +717 ms vs
   +718-720 ms — step 9's startup request re-derives and re-delivers, so
   the first payload is never lost).
7. bridge: routes the message to `present(payload)`; render-surface swaps
   the document (FR-002 replace semantics: the new document *is* the view),
   then resolves mermaid and math blocks.
8. The watcher now covers the new path (absent only if registration failed);
   from here W4 covers changes.
9. bridge/shell: the replay half of the presentation gate (C3's
   first-render fix) — whenever the bridge's `listen()` subscription
   resolves (measured to land right around page load, so before or after
   step 6's flush), the bridge emits the startup `Refresh`; the shell
   answers through the same `Refresh` arm by re-running steps 4–6 on the
   presented state (`Document` ⇒ re-read, `Unreadable` ⇒ re-present the
   recorded reason with no path to re-read, `Empty` ⇒ silent no-op) and
   step 7 delivers it to the now-registered listener. If the flush already
   delivered (the subscription won the race), this answer is a second,
   idempotent `present` of the same document — replace semantics, same
   bytes: no user-visible difference.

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
   `WebviewToShell.Refresh` → shell re-runs step 3 on the current path;
   `Empty` ⇒ silent no-op (nothing to present), `Unreadable` ⇒
   re-presents the recorded `ReadError` with no re-read (the state holds
   no path — recovery stays File→Open). File→Open remains the other
   explicit re-open (SW-004), and since the first-render fix the bridge's
   startup request (W2 step 9) is a third source for this same arm (C3
   states the state-derived answer). Every trigger runs the *same*
   pipeline, which is what makes system.md's confirmation hold: the 100 ms
   debounce counted
   inside the budget, plus single-pass read/parse, one DOM swap and
   per-block resolution, against the breakdown system.md confirmed for
   300 ms [estimate figures: system.md's PERF-002 confirmation] — the budget
   applies to every trigger path equally.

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

### W7 — in-document search (FR-012, O8)

1. The user presses Ctrl+F (Cmd+F on macOS) — exactly one modifier held, so
   the fullscreen chord's Ctrl+Cmd+F (W10) never opens the bar. render-surface's
   document
   keydown handler — registered at module load (C5) — opens the find bar and
   focuses the query input. The handler consumes **only** this chord: native
   selection copy (Ctrl/Cmd+C) and the context-menu Copy stay untouched
   (W8 step 1).
2. Typing updates `FindState { open, query, matches, current, epoch }`. On
   the **first** invocation only, render-surface builds `FindIndex` — the
   ordered `TextSegment` list over the presented document's text nodes
   (node reference + offset, **no copy of the text**: mandate 3, MEM-001's
   single-DOM rule). The build happens here and never at `present` —
   mandate 1: no find work on the first-frame critical path (PERF-001 must
   hold with search present — AC-010/AC-011 unchanged).
3. Matching: each segment is lowercased transiently and scanned for the
   case-insensitive literal query (FR-012's plain matching — no regex, no
   wildcards, no case toggle, no replace: C-003), with the query-length tail
   carried across adjacent segments so a phrase split across text nodes still
   matches — the carry is O(query length), never O(document). Results land
   in `matches: Vec<MatchRange>` in document order.
4. Indication: for each `MatchRange` render-surface draws a highlight
   rectangle in the find overlay from the range's client rects — **the
   document DOM is never mutated** (replace-never-merge and the single-DOM
   copy stay literal; KaTeX/mermaid subtrees untouched). The active match
   takes the stronger class; the count reads `current+1 / matches.len()`, or
   "no matches" at zero. That is FR-012's four elements: query input, match
   indication (active distinguishable), match count, next/previous.
5. Next/previous move `current` through the matches with wrap in both
   directions (FR-012), scrolling the active rect into view; Enter ⇒ next,
   Shift+Enter ⇒ previous, Esc ⇒ close the bar — the same four elements on
   their standard bindings.
6. Any `present` (W2/W3/W4/W5's re-entry) invalidates: `FindState` clears
   and `FindIndex` drops — O(1), **no synchronous re-walk inside PERF-002's
   300 ms window** (mandate 2). The next invocation rebuilds lazily from the
   swapped DOM.
7. Nothing crosses the boundary at any step: no contract message, no
   capability, no dependency (architecture's search section), and command 5
   lints the TypeScript.

Traces: AC-017's indication + count N ⇒ step 4; the document-order walk with
wrap-around ⇒ step 5; zero with a no-match indication ⇒ step 4; and its
non-regression clause (PERF-001/PERF-002 unchanged with search present) ⇒
steps 2 and 6, which are structural.

### W8 — copy content (FR-013, O8) — three payloads

1. **(i) Selected document text — nothing of ours runs.** The user selects
   rendered text and invokes Ctrl/Cmd+C (or the context-menu Copy): the
   webview engine's own native copy puts the selection on the clipboard as
   plain text. render-surface does not intercept that chord (W7 step 1 binds
   only Ctrl/Cmd+F), the bridge emits nothing, and no message crosses —
   architecture's copy decision deliberately leaves FR-013(i) to the engine.
2. **Control activation:** the user activates a block's copy affordance (C5
   placement, DS-010): the diagram figure's corner button, a display-math
   block's corner button, or an inline `$…$` chip — click or keyboard.
3. **Payload assembly, inside render-surface (D4 intact):**
   - *math — FR-013(iii):* read the placeholder's stored source — the exact
     `$…$` / `$$…$$` string as written (C1's placeholder invariant; nothing
     outside the presented DOM is consulted) ⇒ `ClipboardWrite.Text(markup)`.
   - *diagram — FR-013(ii):* take the block's resolved mermaid SVG ⇒
     `rasterize(svg) -> Promise<Uint8Array | null>` — serialize the SVG to a
     data URL, decode into an `Image`, draw it on an ordinary canvas **at
     the diagram's natural pixel size** (no upscaling — the payload-size
     stance C4 states), `canvas.toBlob('image/png')` ⇒ bytes ⇒
     `ClipboardWrite.ImagePng(bytes)`. Engine built-ins only: no npm
     dependency enters either tree (C-005's JS side gains nothing).
4. render-surface dispatches the DOM CustomEvent `mv:write-clipboard` whose
   detail is the contract payload — DS-007's pattern a second time: a DOM
   hop is not a module edge, so render-surface still imports only the mirror
   and the bundled assets (D4).
5. bridge's listener forwards it **unchanged** as
   `WebviewToShell.WriteClipboard(payload)` on the existing `webview-to-shell`
   channel — `core:event:default` already grants `allow-emit`/`allow-listen`
   (read this pass), so **no capability entry**; the plugin's JS package is
   never imported (D4/D5 literal).
6. shell: the listener's `WriteClipboard` arm calls `ClipboardPort::write`
   (C3): `Text` ⇒ plugin `write_text`; `ImagePng` ⇒
   `tauri::image::Image::from_bytes` ⇒ plugin `write_image` — write-only,
   never read (AD-006). A `ClipboardError` (busy clipboard, decode failure)
   is logged and ends the workflow: no crash, no invented error UI (Q-006 —
   FR-013 defines no failure oracle).
7. Nothing else runs: no file read, no parse, no state change —
   `ViewerState` is untouched and nothing is written to disk, so AC-018's
   checksum leg (no file changes) holds by construction.

If rasterization returns `null` (step 3): no event, no message, no crash —
the control no-ops, containment the same rule W6(b) applies to blocks.

Traces: AC-018's three legs ⇒ steps 1 (selection text), 6 (diagram PNG
reaches the clipboard, no mermaid source — the source never left the DOM's
attributes), 6 (exact `$$\int_0^1 x\,dx$$` string from step 3); its
checksum leg ⇒ step 7.

### W9 — skins (FR-014, O8) — dark / bright / system

1. **Launch:** render-surface's module sets `SkinState { skin: System }` —
   in memory only — and applies `data-skin="system"` to the surface root.
   CSS resolves `system` through `@media (prefers-color-scheme: dark)` to
   the dark or bright variable set. **No storage is read or written**: every
   launch begins in system (FR-014's launch rule; SW-007).
2. **Live OS follow:** a `matchMedia('(prefers-color-scheme: dark)')` change
   listener re-resolves the computed skin **only while `skin == System`** —
   flipping the OS preference while running restyles the window without a
   restart (FR-014).
3. **User switch:** activating the skin control (C5's three-way segment,
   DS-010 placement) runs `applySkin(skin: Skin)` → `SkinState` + the
   `data-skin` attribute ⇒ the CSS custom properties swap ⇒ background,
   text, chrome, controls and find bar restyle **immediately while the
   document stays displayed** — no `present`, no re-read, no reload
   (FR-014's switch leg; no parse work enters either PERF window: a variable
   swap is a style recalc).
4. **The figure canvas does not move:** `--mv-figure-canvas` sits outside
   the skin set (DS-012, watch item (a)) — diagram pixels keep their
   contrast in every skin, and formula glyphs follow the surface's text
   color.
5. **Quit:** nothing is written anywhere (SW-007) ⇒ the next launch
   re-enters step 1 in system mode — AC-019's not-remembered leg.

Exactly three skins (`Skin = Dark | Bright | System`), no fourth option, no
persistence, no contract message, no capability, no dependency. The *native*
OS title bar does not participate in this workflow — DS-013 defers it with
reason.

Traces: AC-019's OS-dark launch ⇒ step 1; the bright / dark / system runtime
switches ⇒ step 3; the live OS flip ⇒ step 2; relaunch-in-system ⇒ step 5 —
each observable as the document surface's computed background/text colors,
which the skin set owns.

### W10 — fullscreen toggle (FR-016, O11)

The chord handling lives where architecture put it — the bridge (C6 owns the
chord and its `set_fullscreen` call) — and the path crosses no contract type
at any step. Ordered steps with the types they touch:

1. **The chord.** The user presses the platform chord: **F11** on Windows
   and Linux, **Ctrl+Cmd+F** on macOS (FR-016's exact bindings). A `keydown`
   listener wired by `bridge.start()` (C6; W1 step 4) matches it —
   `key === "F11"`, or `Ctrl && Cmd && key === "f"` on macOS — and
   `preventDefault()`s it. The match is exact on modifiers: F11 involves
   none, and the macOS chord requires *both* modifiers, while W7's find
   binds exactly one (W7 step 1), so no keydown event matches both
   handlers. The listener is **unconditional** — no `ViewerState` and no
   document condition — so the chord behaves the same in the empty view
   (FR-016's named-case note; architecture: "the listener is
   unconditional").
2. **Read, then toggle — one command both ways.** The bridge reads
   `isFullscreen()` — already granted by `core:default` (measured in
   architecture's ACL read: the default set carries
   `allow-is-fullscreen`) — then invokes the core window command
   `setFullscreen(!current)`: `true` enters, `false` exits, the *same*
   command with a bool in both directions (architecture's Sec-Fullscreen).
   The getter is authoritative state, so nothing can desync from an
   OS-side state change; a local mirrored boolean was rejected for exactly
   that reason — it can only drift, and the cycle-twice oracle would then
   see a wrong second toggle.
3. **The crossing — a capability-gated core command, not a message.** Both
   calls run over Tauri's own IPC from the bridge, the one frontend module
   D4/D5 allow to reach Tauri (`@tauri-apps/api/window`, C6's fourth import
   entry), and the write is gated by `core:window:allow-set-fullscreen`
   (DS-002's amended floor; measured: absent from `core:window:default`,
   present in the manifest — architecture's Sec-Fullscreen). The shell runs
   no listener on this path and the contract gains no type: architecture
   measured the contract and its mirror free of any fullscreen type — **the
   crossing set stays FOUR**, and the C4 round-trip row ("all four
   messages") is untouched.
4. **Window state only; geometry on exit is the platform's.** The window
   enters or leaves fullscreen; on exit the platform's own un-fullscreen
   behavior restores the pre-fullscreen size and position (architecture:
   not measured in its stage — AC-021's three-OS oracle observes it, and a
   platform that fails to restore sends the answer up, never silent geometry
   bookkeeping in the shell).
5. **The document stays displayed.** This path touches neither
   `ViewerState`, nor the read / parse / `to_payload` pipeline, nor
   `present`: no reload, no re-open, no re-render. FR-016's stability
   clause carries FR-014's existing rule ("the current document stays
   displayed - no reload and no file re-open"), whose oracle across a
   surface switch is AC-019 — AC-021 re-checks the same rule on the
   toggle, twice over.
6. **Skins and search are untouched across the toggle.** Nothing in steps
   1–4 writes `SkinState`, `data-skin`, `FindState` or `FindIndex` — W9's
   skin switch works in fullscreen exactly as in the windowed view, and
   W7's find runs unchanged (FR-016's skins/search clauses): the toggle
   changes no document text and no skin variable.
7. **Nothing else grows.** No new message, no new type, no capability
   beyond DS-002's one entry, no dependency, no menu entry, no new number
   (FR-016: no new time or size budget — NFR-PERF-001/-002's triggers are
   not re-armed and nothing launches), and fullscreen is never remembered —
   there is nothing to persist (SW-007), so a relaunch starts windowed
   (AC-021's last leg).

**Discoverability is not designed here, on purpose.** FR-016 as written
requires only the chord — requirements leaves how a reader *finds* the
feature *unguaranteed* (a View/menu entry is not required by FR-016 as
written) — so this design invents none; the deferred note lives under
*Open questions*.

Traces: chord entry and exit ⇒ steps 1–2; the exit carried by the chord
alone, with no title-bar or window-chrome button involved ⇒ steps 1–2
(the chord path consults no chrome — DS-013's deferred native title bar
does not participate); document still displayed ⇒ step 5; skin and search
unchanged across the toggle ⇒ step 6; no new numbers, relaunch windowed ⇒
step 7 — all under **AC-021**, whose legs (enter, restore, cycle twice,
chord-alone exit, relaunch windowed) are the oracle.

### W11 — drag-and-drop open (FR-015, AD-009)

Architecture fixed the mechanism — option (a), Tauri's native drag-drop
handled shell-side — and routed the rest here: "the workflow detail (count
check + error kind) is design's". The drop is a **second route into FR-001's
rendered state, not a second open pipeline** (FR-015; system.md's *Drag-and-
drop onto the view* row — its mechanism deferral is answered by
architecture's drop section, the clause retiring on system's next touch of
the row). Ordered steps with the types they touch:

1. **The gesture.** The user drags a file over the window and drops it. With
   `dragDropEnabled` at its default `true` — the scaffold's config carries no
   such key, so nothing is flipped (AD-009) — the runtime's native handler
   consumes the gesture on all three OSes, and no HTML5 `drop` event reaches
   the webview (on Windows the native handler *replaces* WebView2's —
   architecture's measured config quote). The OS supplies the standard drag
   cursor; this design shows nothing of its own mid-drag — FR-015/AC-020
   observe only the drop's outcome — so architecture's offered drag-over
   highlight ("design's polish call") is deliberately **not spent**: no
   listener, no highlight, nothing invented the requirement does not ask for
   (Q-006 discipline, the same stance DS-013 takes).
2. **Native paths arrive shell-side.** The runtime delivers
   `tauri::DragDropEvent::Drop { paths: Vec<PathBuf> }` to the shell's
   builder callback (`Builder::on_webview_event`, the exact listener
   architecture measured — C3, where `open_path` and the dialog already
   live). The webview never sees a path: relaying one would be the fifth
   crossing message, and reading the file webview-side would be the second
   open pipeline — both rejected in architecture's drop section, which also
   measured the contract grep-clean of `drag`/`drop` types.
3. **The count check — shell, before any open.** `drop_intake(paths)` runs
   the acceptance gate: exactly one item (`paths.len() == 1`), the item is a
   file rather than a directory, and its extension is `.md` — the dialog's
   accepted set restated, nothing added (FR-015: one rule for both routes,
   "drag-and-drop introduces no new accepted type"). The gate sits ahead of
   `open_path` because the paths are *first held* in this shell callback (D1:
   only the shell may touch Tauri), file access is shell-owned (C3, DS-002's
   no frontend `fs:*` floor), and the render side holds no path to count
   against — a check there would require the fifth message the contract
   closes. Checking shape and extension *before* the read is also what keeps
   the rejection deterministic: `fs::read` on a folder maps to different
   `std::io::ErrorKind`s per platform (IsADirectory on Unix,
   PermissionDenied on Windows) **[known: std::fs on a directory]**, while
   the gate yields one kind everywhere. It is a pure
   `Vec<PathBuf>` → `Result<PathBuf, ReadError>` function, so gate command 4
   tests it headlessly beside the
   `LaunchArgs::parse`/`open_path` units — architecture's conformance row
   already parks "the FR-015 filter rule" in shell's drop-intake lane.
4. **Rejected ⇒ W6(a), unchanged.** The gate's `Err` is
   `ReadError { kind: NotTextFile }` — this design's kind for "not a single
   accepted document", which covers multi-item, folder and wrong type with
   one honest word; a `.md` path that passes the gate and then fails to read
   keeps the kind `open_path` gives it in step 5 (missing / permission /
   I/O), exactly as today. No new kind and no enum change: `Diagnostic` is mdcore's
   parse-level machinery (FR-007) and never runs on this route, and
   architecture measured the existing surface as AC-020's error — the
   rejected drop rides `ViewerState::Unreadable(e)` → `to_payload(Err(e))` →
   `RenderPayload::Unreadable` → visible message keyed by kind. The error
   becomes what is displayed, exactly as a rejected File→Open pick does —
   FR-015's one-operation-one-failure-rule clause — so any current
   `Document` is replaced by it and its `WatchHandle` drops with the state
   (W6(a) step 2); the window stays responsive, and a later valid drop or
   dialog pick recovers (AC-020).
5. **Accepted ⇒ the same open path as W3.** `drop_intake(Ok(path))` hands the
   path to `open_path` → `mdcore::render_document` → `to_payload` — W3 step 3
   verbatim, the *one* pipeline (FR-015's core sentence) — and the state
   transition is W3 step 4's: the old `WatchHandle` drops (the previous
   document's watch released) and `watcher::watch(path)` arms on the dropped
   path, so the watch follows what is now displayed (FR-015's watch rule,
   Q-002). `Err` from `open_path` ⇒ W6(a); a `watch` `Err` ⇒ C2's accepted
   edge, document presented without auto-refresh.
6. **Present the switch.** Emit `ShellToWebview.Render` → bridge →
   `present`: B replaces A wholesale — none of A's content or badges
   survives (FR-002 as AC-020 states it). From here W4 covers the dropped
   path: a disk change to B refreshes into the view, which is AC-020's
   watch-follow leg. `ViewerState::Empty` and `Unreadable` take the same
   route with nothing to replace (FR-015's empty-view clause).
7. **Nothing else grows.** No file is written, moved, copied, imported or
   renamed — the gate and `open_path` are read-only, so every involved file
   keeps its checksum (C-003; AC-020's last leg). **No fifth message**: the
   drop never crosses — architecture measured the set at FOUR and grep-clean
   of drop types, so C4's enums and the round-trip row's "all four messages"
   are untouched. **No capability**: architecture measured no drag-drop
   permission to add (the only `drag` tokens in the catalog are the window
   move/resize commands), so DS-002's floor stays exactly
   `["core:default", "core:window:allow-set-fullscreen"]` and the pin tests
   keep passing untouched. No config change, no dependency, no new number
   (drop-to-render rides the confirmed envelope's existing 300 ms row), and
   nothing persisted (SW-007).

Traces: the gesture and the native shell-side delivery ⇒ steps 1–2
(architecture AD-009 + drop section); the count check and its D-rule
placement ⇒ step 3 (D1/C3, DS-002's file-access floor, architecture's
drop-intake conformance row); the rejected drop as FR-006 with one failure
rule for drop and dialog ⇒ step 4; the switch with the watch following the
dropped path ⇒ steps 5–6 (FR-002, FR-015, Q-002); drop = open, nothing else
⇒ step 7 (C-003) — all under **AC-020** (verified in requirements: "AC-020
(FR-015)"), whose legs — B replaces A, a change to B refreshes, `.png` or
folder drop shows a visible FR-006 error with a responsive window and a
later valid drop opening it, checksums unchanged — are the oracle.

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
| Rejected drop — more than one item, a folder, or a non-`.md` file | `drop_intake` fails before any read ⇒ `NotTextFile` → the same `Unreadable` path: the visible error replaces the current document, window responsive, the old watch released; a later valid drop or File→Open recovers | FR-015, AC-020, FR-006 (W11 step 4) |
| First payload finishes before the webview subscribes (measured: page load +717 ms vs bridge `listen` +718-720 ms) | buffered in `pending`, flushed at page load; a flush that still loses the race is repaired by the bridge's post-subscription startup `Refresh`, which re-derives the presentation from state — never lost | Tauri event semantics [known]; architecture's `render` message; C3's presentation-gate fix (T-017) |
| Startup `Refresh` answered after the page-load flush already delivered | a second `present` of the same document — idempotent under FR-002's replace semantics (same bytes unless the file changed mid-flight, where the newer read wins); no user-visible difference | C3's presentation-gate fix; FR-002 replace |
| `Refresh` with no current path | `Empty`: silent no-op (nothing to present); `Unreadable`: re-presents the recorded `ReadError` as the same `RenderPayload::Unreadable` — no re-read (no path held), recovery stays File→Open | SW-004 (refresh re-derives only what the state holds); DS-005; W4 step 5 |
| bridge `listen` subscription rejects | logged console-local; no startup request goes out and no message can reach a page with no listener — no retry loop, no invented UI | Q-006 discipline; C3's presentation-gate fix |
| Find query matches nothing | count reads zero with a no-match indication; the bar stays open — a result, not an error | FR-012, AC-017 |
| Diagram rasterization fails (`toBlob` yields null / the SVG will not decode) | no `mv:write-clipboard` event, no message, no crash; the control no-ops and no error UI is invented | FR-013 has no failure oracle; Q-006 discipline; W8's containment note |
| Clipboard write fails in the shell (plugin `Err`, decode failure) | `ClipboardError` logged, workflow ends; document and files untouched | FR-013 (write-only, AD-006); Q-006 discipline |
| Skin selected, then the OS preference flips (or the reverse) | the explicit `dark`/`bright` choice wins; `system` alone follows the OS — one computed skin at a time | FR-014, AC-019 |
| `setFullscreen` rejects (capability absent, platform refuses) | the bridge logs it and the workflow ends; no message, no crash, no invented error UI; window state unchanged — a platform that fails the toggle or the geometry restore is a finding that carries up, never shell bookkeeping | FR-016 has no failure oracle; Q-006 discipline; architecture's fullscreen section |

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
| **`drop_intake` acceptance gate (W11)** | shell units, the FR-015 filter rule's lane | one path only, file-not-directory, `.md` extension ⇒ accepted set identical to the dialog filter; every rejection ⇒ `NotTextFile` before any read; gate never writes | 4 |
| **`to_payload` (DS-001)** | shell units | field-by-field projection; both `RenderPayload` arms; span dropped, block id preserved; enum variants equal across crates | 4 |
| `ViewerState` transitions | shell units | watcher armed only in `Document`; disarm on every exit from `Document`; `block_errors` reset per presentation | 4 |
| **presentation gate + `Refresh` arm (C3, since the first-render fix)** | shell units | `stage` holds before page load and flushes once, emits straight out after; the `Refresh` arm re-derives per state — `Document` ⇒ re-run the open path, `Unreadable` ⇒ re-present the recorded reason, `Empty` ⇒ no-op — so a post-subscription startup request yields an emission whenever the state holds a presentation (`Empty` stays a no-op) (the live ordering itself is W2's AC-010 run) | 4 |
| contract round-trip (architecture's C4 check) | ipc-contract units driving the mirror under Node | sample JSON for every variant parses on the Rust side and against the TypeScript mirror; drift fails — the sample set is **all four messages**, `write_clipboard` with both `text` and `image_png` included | 4 |
| **`withGlobalTauri` pin (DS-002)** | shell unit reading `tauri.conf.json` | `app.withGlobalTauri == false` | 4 |
| **capability-floor pin, expected set (DS-002, since O11)** | shell unit reading `capabilities/default.json` | the permissions array is exactly `["core:default", "core:window:allow-set-fullscreen"]` — no `dialog:*` / `http:*` / `fs:*` creeps in; the set change and the config land in one round, so this unit is what fails if either half moves alone | 4 |
| **`ClipboardPort` write mapping (DS-009/DS-010)** | shell units with a recording fake port | `Text` ⇒ exactly one `write_text`; `ImagePng` ⇒ exactly one `write_image`; **no read call ever**; a tiny fixture PNG decodes through `Image::from_bytes` to its pinned width × height | 4 |
| **`WriteClipboard` listener dispatch (C3)** | shell units over the deserialized message | a `{"write_clipboard": …}` payload reaches the port byte- and string-identical; unknown/garbled payloads never reach it (the enum is closed) | 4 |

**By lint — gate command 5:** the D4/D5 import denial and the DS-002
global-API ban, as configuration of `eslint.config.js`, exactly where
architecture's conformance table places them — and, since the gate-gap round
landed the TypeScript parser, the same config lints the O8 code (W7's find,
W9's skins, W8's controls and rasterizer) and O11's chord handler (W10,
incl. its `@tauri-apps/api/window` import inside `bridge/`) with **no
seventh command**.

**Honest limit (architecture's, restated so this design does not pretend
otherwise):** the six-command gate has no JavaScript unit runner. The
webview's own behaviour — badges, replacement, paint-first ordering, and
since O8 the find walk (W7), the skin switch (W9) and the copy controls with
their rasterization (W8), and since O11 the fullscreen chord handler (W10) —
is covered by that lint, by the fixture-driven
packaging and performance gates and by the test stages; keeping decision
logic in Rust (QA-003, AD-004) is what keeps that gap small — `ClipboardPort`
(DS-010) exists precisely so the clipboard edge does not sit in the gap.
End-to-end wiring (the right event names, the right payload shape —
`write_clipboard` among them — in the real app) is exercised by those same
fixture runs.

**Webview-side homes — where W7/W8/W9 and W10 get checked (and why W11's
drop has no webview home at all), stated as homes (the no-JS-unit-runner
limit stands):**

| Behaviour | Test home (honest) | Gate lane |
|---|---|---|
| W7 find — indication, count N, document-order walk with wrap, zero-match | AC-017's fixture-driven run (planted term, known N); its non-regression clause = AC-010/AC-011 re-run with search present | 5 (lint of the TS), packaging/performance runs, test stages |
| W8 copy — three payloads reaching the clipboard | AC-018's real-app run (selection text / diagram PNG / exact markup / checksum); the Rust seam (port mapping, listener dispatch) is command 4 above | 4 (Rust seam), 5 (lint), test stages |
| W9 skins — launch = system, runtime switches, live OS flip, not-remembered | AC-019's run over the document surface's computed colors | 5 (lint), test stages |
| W10 fullscreen — chord enters and exits (F11 / Ctrl+Cmd+F), chord-alone exit, document stays displayed, skin/search untouched | AC-021's real-app run on all three OSes (enter, restore geometry, cycle twice, relaunch windowed); the chord *handler* itself has no JS unit home — lint only | 5 (lint of the TS), test stages |
| W11 drag-and-drop open — switch, watch follows the dropped path, rejected drop visible, recovery, checksums unchanged | AC-020's real-app run (drag fixtures onto the view; native events are consumed shell-side, so there is **no frontend file to lint or unit** — that absence is the architecture decision, AD-009); the gate itself is the command-4 shell unit above | 4 (Rust gate), test stages |
| Find/skin/copy *control* code obeying D4/D5 + DS-002 | command 5's configuration (import denial, global-API ban) over the `.ts` tree — same rules, new files | 5 |
| The figure-canvas rule (DS-012) holding across skins | visual/fixture review of the rendered diagram in each skin (contrast is the observable; no new number) | test stages |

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
| W7 in-document search | **AC-017** (FR-012: indication + count N, document-order walk with wrap, zero with a no-match indication) — and its non-regression clause is **AC-010 / AC-011** running unchanged with search present |
| W8 copy, three payloads | **AC-018** (FR-013: selection text as plain text, diagram as image data with no mermaid source, exact `$$\int_0^1 x\,dx$$` markup; file checksum unchanged ⇒ C-003) |
| W9 skins | **AC-019** (FR-014: OS-dark launch surface, runtime bright/dark/system switches with the document displayed, live OS flip, relaunch in system — not remembered) |
| W10 fullscreen toggle | **AC-021** (FR-016: chord enters, the same chord alone exits with no title-bar/chrome button, document stays displayed with no reload, skin and search unaffected, geometry restored, cycle twice, relaunch windowed — no new numbers) |
| W11 drag-and-drop open | **AC-020** (FR-015: B replaces A with none of A's content or badges left, a change to B on disk refreshes — the watch follows the dropped path, a `.png` or folder drop shows a visible FR-006 error with a responsive window and no silent swallow, a later valid drop opens it, checksums unchanged before and after) |

The gate's own zero/zero outcome remains **AC-014**'s and is not re-tested
here.

## Open questions

None blocking this stage. Deliberately untouched, as upstream left them:
installer formats beyond NSIS, distribution channels, package-manager
packaging and auto-update (SW-010 / Q-005), and the **remaining** Q-006
extras (table of contents, export, recent files — the dark theme is no
longer among them: it is in scope as FR-014 and designed in W9/DS-012).
Two micro-decisions are explicitly *implementation's* within these contracts
rather than open questions: the badge and error strings (owned by
render-surface, keyed by kind) and the concrete frontend build tool behind
the bundler config named above. Three honest carriers, not open questions
when this stage wrote — one since delivered: the **native title bar** is
*decided* deferred (DS-013 — with its escalation
path to requirements if the owner wants it), and architecture's O9 compliance
pin `bundle.windows.nsis.compression: "zlib"` — **genuinely pending part-2
implementation** when this document read the file (then absent) — has since
been applied in `tauri.conf.json` (part 2, 2f7aaa5): this document tracked it,
the implementation stage applied it. The third is **fullscreen
discoverability (O11)**: FR-016 as written requires only the platform chord,
so requirements leaves how a reader *finds* the feature **unguaranteed** —
a View-menu entry is *not* required, and W10 deliberately invents none. If
the owner wants one, it is a requirements-round ask first (it would add menu
chrome FR-016 never asked for, and architecture rejected exactly that as the
chord-grab route); nothing in W10, DS-002 or AC-021's oracle depends on it.
Deferred, not designed.

## Decision index (DS-ids)

- **DS-001** RenderPayload ownership: the contract owns the wire payload,
  mdcore emits `RenderedDocument`, the shell converts in one tested
  function — respects D1/D2/D6 (and D4/D5); the round-trip test's subject
  does not move. Cost: one projection function and its unit test.
- **DS-002** `withGlobalTauri: false` pinned explicitly; the capability
  floor is `["core:default"]` and, since O11, exactly
  `["core:default", "core:window:allow-set-fullscreen"]` — the growth
  authorized by FR-016 itself (`set-theme` stays declined: FR-014 never
  demanded a capability). The flip is caught by a command-4 config-pin
  test, the expected set by its sibling pin test (config + test in one
  round, per architecture's handoff), uses by
  command-5's global-API ban, and deletion of the guards only by review —
  stated honestly. Cost: one test and two lint rules, plus the one
  capability entry.
- **DS-003** ipc-contract is a workspace crate plus TypeScript mirror, with
  one event channel per direction and a closed, externally tagged direction
  enum — D6 manifest-checkable, message set fixed at architecture's **four**
  (`render`, `refresh`, `block_error`, `write_clipboard` — the wire spellings
  C4 pins; three before O8's copy round).
- **DS-004** FR-006's visible error rides `RenderPayload::Unreadable`
  rather than a message of its own — O8 added `write-clipboard` as the
  fourth crossing message and the error is deliberately not part of it: one
  `present` entry, D5's edge list stays literal.
- **DS-005** the shell is a three-state machine (`ViewerState`); watcher
  arming and refresh eligibility fall out of the states instead of ad-hoc
  flags.
- **DS-006** the open dialog is triggered by the native File→Open menu, not
  a webview control: the dialog stays in C3 (architecture), opening a file
  adds no crossing message (the boundary holds at architecture's four — a
  webview Open button would have been a fifth), and the capability floor
  makes a webview-side dialog impossible anyway.
- **DS-007** the block-error reverse path runs over a DOM CustomEvent:
  render-surface imports nothing new (D4), bridge's module edges stay
  exactly what D5 lists, and the shell's record is the headless seam for
  FR-007's crossing. Reused verbatim for copy (`mv:write-clipboard`).
- **DS-008** physical layout: four workspace crates plus a static frontend
  tree — organization only; crate-per-component makes the D2/D3/D6 manifests
  checkable by the build (architecture delegated layout to this stage).
- **DS-009** the fourth crossing message `WriteClipboard(ClipboardWrite)` —
  `Text(String) | ImagePng(Vec<u8>)`, snake_case wire spelling, bytes as a
  number array (base64 CRATE rejected under D1/D6 default-deny); bridge
  forwards it from a DOM CustomEvent, the plugin's JS package is never
  imported, and copy needs no capability entry (`core:default`, O8's floor;
  the array's only growth is DS-002's). Cost: one variant pair,
  one listener arm, one round-trip row — no fifth message.
- **DS-010** copy controls live in render-surface with this stage's
  placement (diagram-figure corner on the fixed canvas, display-math corner,
  inline-math chip; hover-revealed, focus-persistent); rasterization stays
  webview-side (no dependency); the shell reaches the plugin through
  `ClipboardPort`, making the write-only mapping a command-4 unit. Cost: one
  trait and its fake.
- **DS-011** search is `FindState` + a lazily built, single-copy,
  node-reference `FindIndex` with an overlay indication — the presented DOM
  is never mutated; system.md's three-part index mandate is carried as data
  structure invariants. Cost: an index, an overlay, no message.
- **DS-012** skins are a session-only `SkinState` over CSS custom properties
  with `prefers-color-scheme`, launch = system, nothing persisted (SW-007) —
  and **watch item (a) decided: the diagram figure keeps a fixed
  light-neutral canvas outside the skin set**, honoring FR-014's content
  fence while guaranteeing contrast in all three skins.
- **DS-013** **watch item (b) decided: native OS title-bar theming is
  deferred, out of scope** — the capability floor grants neither
  `allow-set-theme` nor the chrome controls (`allow-start-dragging`,
  `allow-minimize`, `allow-close`) [measured: scaffold ACL manifest], the
  session skin cannot reach the shell without a fifth message, and a
  webview-drawn bar would redesign window chrome (three capability grants,
  macOS traffic lights redrawn) for a requirement that asks for skins. The
  escalation path to requirements is recorded with the decision.
