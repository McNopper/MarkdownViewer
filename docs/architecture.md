# Architecture: MarkdownViewer

## About this document

This is the **architecture-stage definition** for MarkdownViewer: it decomposes
the chosen Tauri 2 application (SW-001) into named components with explicit
responsibilities, interfaces and dependency rules, decides the questions
deferred to this stage (Q-005 — closed by O32: no installer is built, so no
installer-format decision stands (the pre-O32 NSIS examination is kept below
as its record); the single-instance
launch policy behind FR-011, the FR-015 drag-and-drop mechanism behind O10,
and — in the O8/O9 post-verdict round — the
FR-013 copy mechanism, the FR-012/FR-014 component boundaries and the C-005
licensing surface — and, in the O11/O12 post-verdict round, the FR-016
fullscreen mechanism and C-006's mermaid+C4 diagram set), and states how the
boundary rules themselves are verified.

- **Kind:** architecture definition (V-pipeline stage 3), artifact of ticket
  **T-003** (basis: T-002, system DONE).
- **Read by:** the **design** and **implementation** stages (they place code
  inside these boundaries, they do not redraw them), the **test** stages (they
  verify the dependency rules and the envelope against this document), and the
  **owner** (the owner-visible decisions live here: what a second Open does, and — since O8 — the copy
  mechanism behind FR-013 and, since O11, the fullscreen mechanism behind
  FR-016 and, since O10's stale round, the drag-drop mechanism behind
  FR-015).
- **Input:** `docs/system.md` (stack verdict SW-001…SW-012, six parts P1…P6,
  the confirmed envelope, the six-command gate) and `docs/requirements.md`
  (21 ACs / 16 FRs — AC-001…AC-021 mapping 1:1 onto FR-001…FR-016, per
  requirements' own preamble — in its post-amendment state including O7 /
  FR-010 / FR-011, O8 / FR-012 / FR-013 / FR-014, O9 / C-005, O10 / FR-015
  and O11 + O12 / FR-016 + C-006). Neither is restated here as its
  own; requirement ids (`FR-…`,
  `NFR-…`, `AC-…`, `SW-…`, `Q-…`) are citations back to those files, which
  remain authoritative for *what* and *why*.
- **Related:** `docs/system.md` (upstream), software-design stage (downstream),
  `test-software-architecture` (verification of this stage's boundaries).

Evidence labels used below, same legend as `system.md`: **[measured]** = read
from this dev machine during this stage; **[known]** = established fact from
vendor documentation or long-standing public sources (the Tauri bundler facts
below were checked against Tauri's documentation and the tauri-bundler
sources during this stage); **[estimate]** = the author's projection for this
workload, explicitly not a citation.

## Overview — chosen pattern

**Layered, with a headless core and a thin shell** — three runtime layers plus
a build/packaging plane:

The layered overview as a proper diagram: the build plane (configuration and gate tooling) sits above the runtime pipeline — OS shell hands argv to the shell, the shell renders over IPC into the render-surface, the bridge carries messages back, mdcore/watcher/ipc-contract underneath:

```mermaid
C4Component
    title MarkdownViewer - the chosen pattern: layered, headless core + thin shell
    Container_Boundary(buildPlane, "build plane (configures & verifies, never imported at runtime)") {
        Component(bundleConfig, "bundle-config (tauri.conf.json + registration files)")
        Component(gateTooling, "gate-tooling (tools/verify.mjs, tools/gen-fixtures.mjs, lint)")
    }
    Container_Boundary(runtime, "runtime") {
        System_Ext(osShell, "OS shell")
        Component(shell, "shell (Rust, Tauri runtime)")
        Component(renderSurface, "render-surface (webview)")
        Component(mdcore, "mdcore (pure parse)")
        Component(watcher, "watcher (debounced)")
        Component(ipcContract, "ipc-contract (message types, shared by both sides)")
    }
    Rel(osShell, shell, "argv")
    Rel(shell, renderSurface, "IPC")
    Rel_Down(shell, mdcore, "")
    Rel_Up(mdcore, shell, "")
    Rel(renderSurface, shell, "bridge")
    Rel_Up(ipcContract, renderSurface, "")
```

Why this pattern: the product is a one-way pipeline (path in → parse → paint)
with a single UI surface, so a layered pipeline fits without ceremony; MVC and
its relatives would only rename layers the Tauri runtime already separates
(native shell vs. system webview). Distributed patterns (event-driven meshes,
services) are irrelevant to a local, offline, single-window viewer. The one
structural idea worth defending: **the core that does the work knows nothing
about the shell that hosts it** — that is what keeps the parse logic headless
testable inside the six-command gate and keeps the Tauri surface replaceable.

## Components

Components are responsibilities with interfaces — not folders. The physical
layout (one Cargo workspace plus a static `frontend/` tree) belongs to the
design/implementation stages, per the system stage's note that package layout
is not the decomposition.

| # | Component | Responsibility | Part | Depends on |
|---|---|---|---|---|
| C1 | **mdcore** (Rust library crate) | Parse a document: GFM + footnotes + `$…$`/`$$…$$` math via pulldown-cmark into a self-contained HTML payload with mermaid/math placeholders; contain malformed fragments (FR-007) so the rest still renders. Pure functions over `&str` — no files, no windows, no Tauri. | P2 | pulldown-cmark, std only |
| C2 | **watcher** (Rust library/module) | Watch the *open tabs'* paths — one watch per open tab since O41/FR-038(a) — each with a 100 ms debounce (SW-004), change events routed to that tab, watches released on tab close; handle replace/rename. Knows paths, never opens files. | P4 | notify-class crate, std |
| C3 | **shell** (Rust binary crate, Tauri app) | Window + lifecycle, argv/path intake at cold start and on instance-forward, native open-file dialog, the FR-015 drag-drop intake (native drop events, handled Rust-side — drop section), read-only file read, orchestration: path → mdcore → IPC; since O41/FR-038: ownership of the TAB SET (paths, watches, order, active index, session history — `ShellState`'s extension) and the `tab_action` dispatch (AR-4, one close implementation for all three routes); the clipboard writes of FR-013 through the Tauri clipboard plugin (the only component that touches the system clipboard); process exit. No logic beyond orchestration. The only component allowed to import Tauri APIs. | P1 | C1, C2, C4, Tauri, `tauri-plugin-clipboard-manager` |
| C4 | **ipc-contract** (Rust module + TypeScript mirror) | The message types crossing the shell ⇄ webview boundary: render payload, refresh trigger, per-block error signals (FR-007), the write-clipboard payload (FR-013 — O8's **fourth** crossing message, see the copy section), the field-less `open_dialog` request (FR-001's keyboard route — AR-1's grant at T-039, the **fifth** crossing message), and — since AR-3's grant at T-079 — the two field-less chord requests `back` and `close_document` (FR-031's / FR-032's keyboard routes, the **sixth and seventh** crossing messages, chord section below), and — since AR-4's grant at T-095 — the payloaded `tab_action` (O41's tab-strip activate/close: `{ action, tab-ordinal }`, never a path — the **eighth** crossing message, tab-contract section below). Types only — no behavior. | P1/P3 edge | serde (Rust side) |
| C5 | **render-surface** (webview frontend) | Display the HTML/CSS; run bundled offline mermaid.js on diagram fences and KaTeX on math placeholders (SW-003); per-block error badges (FR-007); hold the presented document per TAB and the tab strip itself since O41 (FR-038: strip DOM, labels from `render`'s tab list, instant activation swap page-local, strip actions emit `tab_action` per AR-4); host the in-document find bar (FR-012), the three skins (FR-014) and the per-block copy controls including the canvas rasterization of a diagram to PNG (FR-013). | P3 | C4 mirror, bundled assets |
| C6 | **bridge** (webview frontend) | The **only** module in the frontend that may import Tauri APIs (`@tauri-apps/api`); delivers payloads from IPC into render-surface and sends error signals — and the FR-013 write-clipboard message — back. | P3 edge | Tauri frontend API, C4, C5 |
| C7 | **bundle-config** (build plane) | The `tauri.conf.json` app/window config plus the bundle section reduced to what feeds the exe's icon (O32: no installer is built — T-067's landed shape `active: false`, `targets: []`, `icon` kept; `bundle.fileAssociations` and the NSIS target left the config with the cut) — plus the repo-owned registration files, the *only* association material (see the association section). Produces, per platform, the deliverable of FR-009 (portable artifact — no association emission). | P5 | nothing at runtime |
| C8 | **gate-tooling** (build plane) | The gate driver `tools/verify.mjs` (six steps, counted zero/zero, SW-008), deterministic fixtures via `tools/gen-fixtures.mjs`, and the lint configurations the six commands read. **Exists in the tree since implementation part 1** (T-005's scaffold: both files present, lint configs present, the driver run green) — the "TO BE CREATED / documentation-only" marker this row carried is retired; what part 1 did not deliver is runtime code, see the repository-state note below. | P6 | nothing at runtime |

**Repository state (snapshot at this DOC-STATUS pass, 2026-11-27): implementation
part 1 has landed — this repository is no longer documentation-only.** The claim
this document used to carry ("the repository is documentation-only today", in
the C8 row and the two notes below) was written before T-005's scaffold landed
and is false now. Checked on disk this pass:

- **Exists today** — implementation part 1 (T-005, done: scaffold + configs +
  live gate): `mdcore/`, the C1 crate with a real `render_document` over
  pulldown-cmark and **5 unit tests** at part 1 (**16** since part 2a's full
  pipeline, `mdcore/src/lib.rs`); `src-tauri/`, the
  C3 shell as a compilable Tauri 2 skeleton that opens the window
  (`src/main.rs`, carrying 2 DS-002 config-pin tests), plus C7's
  `tauri.conf.json` (with the `bundle.fileAssociations` declaration),
  `capabilities/default.json` (exactly `core:default` when this check ran;
  since O11's application exactly `["core:default",
  "core:window:allow-set-fullscreen"]`) and the icons;
  `frontend/` (the C5/C6 tree: `index.html` was a placeholder at part 1,
  wired since part 2b); `registration/`, C7's
  `register.ps1` / `unregister.ps1` pair; `tools/verify.mjs` +
  `tools/gen-fixtures.mjs` (C8) with the generated `fixtures/` set (basic,
  mermaid, math, malformed, 100 KB, 1 MB, 10 MB); the build-plane configs
  (`Cargo.toml` workspace over `mdcore` + `src-tauri` at part 1, four
  members since parts 2a/2b as the note below lists, `package.json`,
  `eslint.config.js`, `deny.toml`, `.gitignore`); and this repo's `AGENTS.md`.
  The gate itself runs: the last `gate-logs/summary.json` on disk reads
  `"ok": true`, `errors: 0`, `warnings: 0` over the six steps.
- **Landed since (implementation parts 2a/2b/2c - verified on disk this
  pass):** the full render pipeline - mdcore's mermaid/math placeholders and
  contained diagnostics (`mdcore/src/lib.rs`, 16 tests including
  `mermaid_fence_becomes_placeholder_carrying_its_source` and the
  contained-diagnostic units); the `watcher` (C2) and `ipc-contract` (C4)
  crates - the root `Cargo.toml` now reads
  `members = ["mdcore", "ipc-contract", "watcher", "src-tauri"]`
  (`ipc-contract` added by 9e5d049, `watcher` by 2f7aaa5); the
  render-surface/bridge code (`frontend/render-surface/render-surface.ts`,
  `frontend/bridge/bridge.ts`, `frontend/contract/messages.ts`, behind the now
  wired `frontend/index.html`); and path-launch behavior
  (`src-tauri/src/launch.rs`: the single-instance forward and argv intake of
  the path-launch section).
- **Still implementation part 2's** (the core-feature division T-005's scope
  line describes; verified this pass): only the performance / association
  end-to-end runs - no perf/e2e file exists in the tree (`git ls-files` this
  pass) and the six-command gate runs no such step.

Sections below describe boundaries and interfaces — that is this stage's job —
and wherever a file named in them has since landed, its marker now reads
"exists" instead of "TO BE CREATED"; anything still marked pending names a
part-2 item and says so.

## Interfaces

The contracts each component exposes. Detailed signatures are the design
stage's to write; what is fixed here is the shape and the direction.

- **mdcore → callers:** `render_document(source: &str) -> RenderPayload`,
  where the payload is self-contained HTML plus placeholder markers for
  mermaid fences and math spans, and any fragment-level diagnostics (FR-007
  material). Malformed input yields a payload with contained error markers —
  never a panic, never a whole-document failure.
- **shell open path:** `open_path(path) -> Result<RenderPayload, ReadError>`.
  Read-only file access; `ReadError` maps to FR-006's visible, non-fatal error
  message. This path is used by *all three* entry points (dialog pick, argv and
  the FR-015 drop) — there is exactly one open pipeline.
- **shell argv intake:** `argv -> LaunchDecision` (the pure intake decision in
  `src-tauri/src/launch.rs`, read this pass) — **the first switch-shaped token
  decides, wherever it appears in the command line**: the help signatures
  (`--help`, `-h`, `-?`, `/?`, `/help` and bare `?`, matched
  case-insensitively) write the usage text to **standard output and exit 0**,
  the version signatures (`--version`, `-v`) write one version line to
  **standard output and exit 0**, any other switch-shaped argument names
  itself on **standard error and exits 2**, and in all three cases **no window
  opens** (a text command ends at the command line and is never forwarded to a
  running instance) — FR-037's command-line signature in that requirement's own
  terms, from T-077's shipped parser (O39). With **no switch** the positional
  rules stand unchanged: the first positional argument is the file path
  (FR-011's open, FR-002's first-file-wins), zero arguments means the empty
  viewer (PERF-003's oracle), and association launches never route through the
  dialog (FR-011). *(Superseded wording, kept as the record: **"No flags are
  consumed in v1"** — true until T-077's O39 parser shipped; the switch grammar
  is FR-037's now.)*
- **shell drag-drop intake:** `DragDropEvent::Drop { paths }` (Rust-side,
  FR-015) — the shell filters the dropped paths against the dialog's accepted
  set (`.md`, one rule for both routes) and re-enters `open_path`; a rejected
  drop surfaces as the existing `RenderPayload::Unreadable` state (FR-006).
  **No crossing message** — see the drag-drop section.
- **watcher → shell:** `watch(path) -> WatchHandle`, emitting a debounced
  `Changed` event for that path only; the explicit re-open path stays
  available (SW-004 / Q-002).
- **ipc-contract messages — EIGHT, the count since AR-4's grant (T-095, tab contract below):** shell →
  webview `render(payload)` (initial paint and every replacement + the
  view-state carry/apply (FR-024) — AR-2's wording sync); webview →
  shell `refresh` (explicit re-open), `block-error(kind, position)` (FR-007's
  badge reporting), — the O8 copy decision's addition —
  `write-clipboard(payload)` with a tagged payload `text (string) |
  image-png (bytes)` (FR-013(iii) and FR-013(ii); FR-013(i) crosses nothing,
  its native selection copy stays in the webview) — and, granted by AR-1 at
  T-039 for FR-001's keyboard route, the field-less fifth variant
  `OpenDialog` (wire `open_dialog`): the bridge's Ctrl+O keydown arm emits
  it and the shell calls the existing `open_file_dialog` (DS-006 unchanged:
  the dialog, the filter and the path all stay shell-side — no path
  crosses, no capability entry — the two-entry floor stands — no
  dependency) — and, **granted by AR-3 at T-079** for FR-031's and FR-032's
  keyboard routes, the two field-less variants sixth `Back` (wire `back`)
  and seventh `CloseDocument` (wire `close_document`): the bridge's Alt+←
  and Ctrl+W keydown arms emit them and the shell re-runs **the same
  state-derived arm each menu route already runs** (the FR-031 history step
  and the FR-032 close step — both shell-side, see the chord section):
  field-less, so no path, no history entry and no window flag crosses, no
  capability entry — the two-entry floor stands — no dependency. Count
  history: **three** messages before O8's copy round, **four** since it,
  **five** since AR-1's grant (T-039), **seven** since AR-3's grant (AR-3,
  T-079 — both O36 chord asks ruled in one round: the sixth is item 13's
  back chord, the seventh is item 21's close chord, which FR-032 disclosed
  as this round's second ask), **eight** since AR-4's grant (T-095 — the
  tab contract's `tab_action`, O41); design's amendment round
  amends its enums to exactly these eight (the precise type and serde
  spelling is design's). No other round adds a message: the O10 drag-drop
  round's shell-side intake adds none (drag-drop section) and O11's
  fullscreen took its capability entry, not a message (fullscreen section).
  *Superseded by AR-4, quoted old → new:* "The set stays closed at these
  seven — no eighth message (AR-3's granted-amendment form of the
  contract's closed-set pin; the crate doc line moves with the
  implementation ticket)." *New (from here on):* the set is closed at
  these **EIGHT** — the eighth is `tab_action` (wire `tab_action`,
  `{ action: "activate" | "close", tab: <ordinal> }`, AR-4's full ruling
  below) — and no ninth message is asked or granted (AR-4's
  granted-amendment form of the closed-set pin; the crate doc line moves
  with the implementation ticket).
  Both sides serialize through the same type definitions; the Rust side is
  the source of truth, the TypeScript mirror is checked against it by a
  round-trip test (see Conformance).
- **render-surface:** `present(payload)` — replaces the current document's
  DOM (FR-002 semantics: replace, never merge). Its only shell-bound
  emission is the FR-013 `write-clipboard` message, sent through the bridge;
  everything else it needs arrives over IPC. Search (FR-012) and skins
  (FR-014) are internal to it and emit nothing across the boundary (see the
  search/skins section).
- **shell → system clipboard:** `write_text` / image write through
  `tauri-plugin-clipboard-manager`'s Rust API (`ClipboardExt`), triggered
  only by the `write-clipboard` message — **write-only, never read**.
  system.md's external-interface table carries this row since its own O8/O9
  round (*System clipboard*, out — mechanism deliberately deferred here);
  this document fixes that mechanism: the plugin, invoked from the shell,
  on user action only.
- **bundle-config:** post-O32 there is no declarative association
  declaration in `tauri.conf.json` at all — `bundle.fileAssociations` was a
  bundler input and left the config with the installer cut (O32/T-067); the
  single association material is the landed `registration/` pair
  (SW-006/FR-010, association section below). No second source of that
  association exists anywhere in the repository.
- **gate-tooling:** `node tools/verify.mjs` runs the six steps of system.md's
  gate table in order and exits 0 iff every step exited 0 and the counted
  errors and warnings are both zero; `node tools/gen-fixtures.mjs` produces
  the deterministic fixture set (basic, mermaid, math, malformed, 100 KB,
  1 MB, 10 MB), seeded and size-asserted. Both files **exist in the tree since
  implementation part 1 (T-005)** — read on disk this pass: the driver carries
  exactly the six steps and the counted-zero policy above, and the generated
  set sits under `fixtures/` at its asserted sizes. The "TO BE CREATED /
  documentation-only" marker this bullet carried is retired.

## Dependency rules

**Default-deny: any dependency edge not listed below is forbidden.** The
allowed edges, with direction:

- **D1 — shell may depend on** mdcore, watcher, ipc-contract, serde_json (the
  webview→shell event-payload listener deserializes the contract message out
  of Tauri's event payload — declared in the shell's manifest for exactly this
  edge, the edge T-008's review follow-up 1 confirmed declared and justified),
  Tauri APIs, and the three Tauri plugin crates the shell manifest declares:
  `tauri-plugin-dialog` (the native open dialog, Rust-side per the copy
  section's pattern), `tauri-plugin-single-instance` (FR-011's
  instance-forward, AD-003), and `tauri-plugin-clipboard-manager` (FR-013's
  copy mechanism, called **Rust-side only**, see the copy section).
  **Nothing may depend on shell** (it is a binary crate; it is not
  importable by construction **[known: Rust crate kinds]**).
- **D2 — mdcore depends on** pulldown-cmark and the standard library, and
  **knows nothing of Tauri**: no window, no dialog, no filesystem, no IPC
  types, no network. Core render logic walled off from the OS integration
  layer — this is the load-bearing default-deny edge of the architecture.
- **D3 — watcher depends on** its notify-class crate and std only; it does
  not call mdcore and does not import Tauri.
- **D4 — render-surface depends on** the ipc-contract mirror and the bundled
  static assets; it **may not import Tauri APIs** (no `@tauri-apps/*`) and
  may not reach into the bridge's internals.
- **D5 — bridge may depend on** the Tauri frontend API, ipc-contract and
  render-surface's public `present` entry. The bridge is the **sole**
  legal Tauri importer in the frontend.
- **D6 — ipc-contract depends on** serde only; it contains no business
  logic and neither side may add behavior to it.
- **D7 — bundle-config and gate-tooling live on the build plane**: they
  configure or verify the runtime components and are never imported by
  runtime code; runtime code never edits them.

In short, dependency flows **inward toward mdcore** (shell and the webview
serve it, it serves neither) and **away from Tauri** at the edges: the render
pipeline, the watcher and the contract carry no knowledge of the framework
that hosts them.

## Architecture diagrams (O12 / C-006) - mermaid source, C4 notation

C-006 fixes the deliverable (this document carries diagrams) and the
convention (mermaid source, C4 dialect); which diagrams and which levels fit is
this stage's call. Four figures, each level drawn exactly once over what this
document already describes: **Context** for the whole system, **Container** for
the runtime containers plus the build plane, and one **Component** view per
runtime container (shell first, webview second) - so no component, message or
edge is drawn twice at the same depth. Element names are this document's own:
C1...C8 with their component names (mdcore, watcher, shell, ipc-contract,
render-surface, bridge, bundle-config, gate-tooling) and the eight crossing
message names (`render(payload)`, `refresh`, `block-error(kind, position)`,
`write-clipboard(payload)`, `open_dialog`, `back`, `close_document`) - the
diagrams cannot drift from
the tables above.
Mermaid source lives in this file per C-006: it renders in this product and in
any mermaid renderer.

**C4 support in the bundled renderer - verified, not assumed [measured: the
scaffold's pinned mermaid, read this pass].** The product ships
`node_modules/mermaid/dist/mermaid.min.js` as `assets/mermaid.min.js`
(`tools/build-frontend.mjs` copies exactly that file; `frontend/index.html`
loads `./assets/mermaid.min.js` before the module entry), from the package
`mermaid` declared `^11.12.0` with the installed/locked version
**11.17.2** (package.json + node_modules read this pass). In that exact
bundle: the C4 detector `src/diagrams/c4/c4Detector.ts` - `var id = "c4"` with
`/^\s*C4Context|C4Container|C4Component|C4Dynamic|C4Deployment/` - the full C4
tokenizer (`/^(?:C4Context\b)/` through `/^(?:C4Deployment\b)/`, plus
`System_Boundary`, `Container_Boundary`, `Component`, `Rel`...), and **zero
dynamic `import(` calls in the whole 3,572,661-byte file** - the UMD bundle
inlines every diagram module, so the offline render (SW-003) fetches no chunk
at diagram time. Precisely attributed [measured: both builds, read this
pass]: the package's ESM core build (`mermaid.core.mjs`) registers the C4
plugin as `{ id, detector, loader }` whose loader `await import()`s
`./chunks/mermaid.core/c4Diagram-7LVT6UL2.mjs` from its own
`dist/chunks/mermaid.core/`, while the shipped UMD inlines that same plugin
as the literal `{id:"c4", detector, loader}` — its loader resolving an
inlined module through `Promise.resolve()` rather than any chunk fetch —
i.e. **C4 is part
of the core bundle of the pinned package, not a separate plugin package**;
every fence below parsed with that package's own C4 parser during this round
[measured]. That is C-006's Oracle dogfood half standing on a measurement:
opening this file in MarkdownViewer exercises exactly the renderer verified
here.

### System context (C4 Level 1)

```mermaid
C4Context
    title MarkdownViewer - system context (C4 level 1: Context)
    Person(reader, "Reader", "Reads a rendered document (US-001); opens one via the OS association or the in-app dialog; toggles fullscreen with the platform chord (US-009, FR-016)")
    System(mv, "MarkdownViewer", "Desktop viewer on Tauri 2 (SW-001): open a .md, render it, display it - read-only, offline (C-003)")
    System_Ext(os, "Operating system", "Launches the app with argv / the file association (FR-011) and owns the window frame - fullscreen enter and exit (FR-016)")
    System_Ext(files, "Local file system", "The document source: one path read at a time, never written (SW-010, C-003)")
    System_Ext(clipboard, "System clipboard", "Write-only output: text/plain and image/png (FR-013)")
    Rel(reader, mv, "Reads, searches (FR-012), copies (FR-013); the fullscreen chord is F11 / Ctrl+Cmd+F (FR-016)")
    Rel(os, mv, "argv path / association launch (FR-011); applies the fullscreen state change and restores the windowed frame (FR-016)")
    Rel(mv, files, "open_path: read-only file read (one open pipeline)")
    Rel(mv, clipboard, "write_text / write_image through the clipboard plugin, Rust-side (FR-013, AD-006)")
```

### Containers (C4 Level 2)

```mermaid
C4Container
    title MarkdownViewer - container view (C4 level 2: Container)
    Person(reader, "Reader", "Sees the rendered view; keystrokes reach the webview, the fullscreen chord included (FR-016)")
    System_Ext(os, "Operating system", "argv / single-instance launch (FR-011); window frame ownership (FR-016)")
    System_Ext(files, "Local file system", "Read-only document source (C-003)")
    System_Ext(clipboard, "System clipboard", "Write-only output (FR-013)")
    System_Boundary(mv, "MarkdownViewer") {
        Container(shell, "shell (C3)", "Rust binary crate, Tauri 2 runtime", "Window and lifecycle, argv/dialog intake, read-only file read, orchestration path to mdcore to IPC; the only component importing Tauri APIs on the Rust side (D1)")
        Container(webview, "webview (C5 render-surface + C6 bridge)", "System webview with bundled offline assets (SW-003)", "Presents the payload: C5 owns the DOM, find and skins; C6 is the sole frontend Tauri importer (D5)")
        Container(bundle, "bundle-config (C7)", "tauri.conf.json + registration/", "Build plane: window and exe-icon config + registration/ (SW-006, O32: no fileAssociations); never imported at runtime (D7)")
        Container(gate, "gate-tooling (C8)", "tools/verify.mjs + tools/gen-fixtures.mjs + lint configs", "Build plane: the six-command gate (SW-008); never imported at runtime (D7)")
    }
    Rel(reader, webview, "The rendered view; the fullscreen chord (FR-016)")
    Rel(os, shell, "argv / single-instance forward (FR-011); window frame applied (FR-016)")
    Rel(shell, files, "open_path: read-only file read")
    Rel(shell, webview, "ipc-contract: render(payload)")
    Rel(webview, shell, "ipc-contract: refresh; block-error(kind, position); write-clipboard(payload); open_dialog; back; close_document; tab_action(action, tab) - EIGHT messages in total (C4, AR-4 at T-095)")
    Rel(webview, shell, "core window command set_fullscreen (FR-016) - capability core:window:allow-set-fullscreen, not an ipc-contract message")
    Rel(shell, clipboard, "clipboard plugin write_text / write_image, Rust-side (AD-006)")
    Rel(bundle, shell, "configures on the build plane (D7): window, exe icon (O32: no association emission)")
    Rel(gate, shell, "verifies the runtime lanes (six-command gate, SW-008; build plane, D7)")
```

### Shell components (C4 Level 3)

```mermaid
C4Component
    title MarkdownViewer - the shell container's components (C4 level 3: Component)
    Container_Boundary(shellC, "shell (C3) - Rust binary crate, Tauri 2 runtime") {
        Component(shell, "shell (C3)", "Tauri app orchestration", "Window and lifecycle, argv/dialog intake, the single open pipeline, clipboard writes through the plugin (AD-006); the only component importing Tauri APIs (D1)")
        Component(mdcore, "mdcore (C1)", "Pure Rust library", "render_document(source: &str) -> RenderPayload: GFM, footnotes, math placeholders, contained diagnostics (FR-007); no files, no windows, no Tauri (D2)")
        Component(watcher, "watcher (C2)", "Rust library", "Watches the open path only, 100 ms debounced Changed event (SW-004); never opens files (D3)")
        Component(contract, "ipc-contract (C4)", "Rust module + TypeScript mirror", "The EIGHT crossing message types - render, refresh, block-error, write-clipboard, open_dialog, back, close_document, tab_action (AR-4); serde only, types only (D6); the webview half of the mirror is drawn in the container view above")
    }
    System_Ext(clipplugin, "tauri-plugin-clipboard-manager", "Rust-side clipboard write, write-only (FR-013, AD-006)")
    Rel(shell, mdcore, "open_path: render_document(source) -> RenderPayload (the single parse, PERF-001)")
    Rel(mdcore, shell, "RenderPayload, or contained error markers on malformed input (FR-006/FR-007)")
    Rel(shell, watcher, "watch(path) -> WatchHandle; re-arm on replace")
    Rel(watcher, shell, "debounced Changed for the open path only (inside PERF-002, SW-004)")
    Rel(shell, contract, "serializes the eight messages onto the event channel and dispatches the inbound seven (round-trip test, command 4)")
    Rel(shell, clipplugin, "write_text / write_image on write-clipboard (FR-013), Rust-side only")
```

### Webview components (C4 Level 3)

```mermaid
C4Component
    title MarkdownViewer - the webview container's components (C4 level 3: Component)
    Container_Boundary(webviewC, "webview - system webview, bundled offline assets (SW-003)") {
        Component(renderSurface, "render-surface (C5)", "Frontend module", "present(payload) replaces the single DOM copy (FR-002); bundled mermaid.js and KaTeX on the placeholders; per-block badges (FR-007); find (FR-012), skins (FR-014), copy controls with PNG rasterization (FR-013)")
        Component(bridge, "bridge (C6)", "Frontend module", "The sole legal @tauri-apps importer (D5): delivers render(payload) into present() and carries the webview-to-shell messages back; owns the fullscreen chord and its set_fullscreen call (FR-016)")
        Component(assets, "bundled offline assets", "mermaid.min.js + katex, copied from the pinned npm dist", "No network at render time (SW-003, Q-003)")
    }
    Container(shellX, "shell (C3)", "Rust, Tauri 2 runtime", "Hosts the event channel, the eight ipc-contract messages and the core window command (container view above)")
    Rel(shellX, bridge, "render(payload) delivered over the event channel")
    Rel(bridge, shellX, "refresh; block-error(kind, position); write-clipboard(payload); open_dialog; back; close_document; tab_action(action, tab) - the webview side, seven of the EIGHT (AR-4); plus set_fullscreen (capability core:window:allow-set-fullscreen, not a contract message)")
    Rel(bridge, renderSurface, "present(payload) - the replace, never merge entry (FR-002)")
    Rel(renderSurface, bridge, "block-error and write-clipboard emissions, sent through the bridge only")
    Rel(assets, renderSurface, "mermaid.run / KaTeX rendering of the payload placeholders")
```

## Key quality attributes

Only the qualities the owner's requirements actually demand (system.md
confirmed the envelope; nothing here adds a number).

**QA-001 — the confirmed speed and memory envelope is met by structure, not
by hope.** Each threshold has named owners among the components:

| Threshold (SW-009) | Owning components | Structural support |
|---|---|---|
| **1.5 s** cold start, window interactive (NFR-PERF-003) | shell, render-surface, bridge | The shell does no document work before the window shows; the webview loads only bundled offline assets (SW-003, no network capability, Q-003); argv intake is a string parse, not a scan. Applies unchanged to FR-011 cold launches. |
| **2.0 s** first full render of 1 MB (NFR-PERF-001) | mdcore, render-surface | mdcore parses in one pass [estimate: tens of ms for 1 MB]; the webview does one layout pass over one payload with mermaid/KaTeX runs on their blocks only; single DOM copy of the document; no JS syntax-highlighting engine in v1 (system.md's carried trade-off 1 — CSS styles the code blocks). Association launches reuse this exact pipeline (no dialog, no second code path). |
| **300 ms** re-render of 100 KB (NFR-PERF-002) | watcher, mdcore, bridge/render-surface | The 100 ms debounce is counted inside the budget (SW-004 decision); re-parse + payload swap + repaint follow; all triggers (file-watch, manual re-open, and the FR-015
drop) run the same pipeline. |
| **1,600 MiB** peak RSS over the **process tree** on the composition-pinned 10 MB fixture (NFR-MEM-001; whole-run peak with the ~352 MiB idle baseline included — bound re-scoped from the former 512 MB at T-018) | render-surface, (non-)window policy | One DOM copy, `content-visibility` (or equivalent) for off-screen subtrees, no highlighter (system.md trade-off 1); the single-instance launch policy below is what keeps a stray second Open from doubling the webview's process-tree baseline. The gate/test stages measure the tree sum honestly; a breach escalates to requirements, never to a structural fudge. |

**QA-002 — counted zero-diagnostics gate (NFR-QA-001, SW-008).** Every
component carries its lint configuration; the six commands below count, never
suppress (path scopes for vendored assets are declared up front in the
configs, per system.md's no-suppression rule).

**QA-003 — headless testability.** The logic that must be tested fast and
often lives in Rust (mdcore, watcher, shell's intake), because command 4 of
the gate runs it headlessly; the webview stays a thin presentation layer. This
is both a test property and a startup property — the same reason Electron lost
the stack comparison.

### The six gate commands mapped to components

| # | Command (system.md's gate table) | Components it governs |
|---|---|---|
| 1 | `cargo fmt --all -- --check` | mdcore, watcher, shell, ipc-contract (all Rust lanes) |
| 2 | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | same Rust lanes; flags framework misuse (e.g. blocking calls on the shell's async paths) at the component that owns it |
| 3 | `cargo build --release --workspace` | the workspace as a whole — the integration point where the D1/D2 edges either compile or do not |
| 4 | `cargo test --workspace` | mdcore's parse/containment units, watcher debounce units, shell argv/open-path units, ipc-contract round-trip units (see Conformance for the split) |
| 5 | `npx eslint . --max-warnings=0` | render-surface, bridge - and the D4/D5 import rules live in this flat config (Conformance below). The O8 frontend code (find, skins, copy controls) rides this same command **with no new command, but not with no config change**: the config extension + `typescript-eslint` parser landed with T-005's gate-gap round - the flat config now matches `**/*.js`, `**/*.mjs`, `**/*.cjs` plus the `.ts`/`.tsx` set with the TS parser bound, so those files are linted, not skipped (system.md's O8 gate-coverage section, re-read at its landed state); CSS itself is review-scoped - system.md's recorded residual, not a new gap here |
| 6 | `cargo deny check licenses bans sources` | the supply chain of every Rust lane (pulldown-cmark, notify, Tauri crates, the clipboard plugin and its transitives) - component deps as a set, not per component; this is also the command that enforces O9's Cargo-side license list, and whose driver step carries the npm license inventory over `package-lock.json` - same step, no seventh command, landed in T-005's gate-gap round (Licensing below) |

The separate **packaging gate** (per platform, not part of the fast loop):
`npx tauri build` produces the FR-009 portable artifact (no installer — O32);
the association material is the repo-owned script pair, not a bundle-config
emission (FR-010). Verification asserts the artifact name, launches
it, and checks the OS handler listing — the handler-listing assert is stated
in the association section below as AC-015's owner-run leg. `tools/verify.mjs` and
`tools/gen-fixtures.mjs`, wherever named, **both exist since implementation
part 1 (T-005)**; this document describes them and still writes no code of its
own.

## No installer (O32) — Q-005 closed; the pre-O32 format decision kept as its record

**Decision (O32): no installer is built.** The portable executables of FR-009
are the deliverable and are sufficient as they are (owner verbatim: "the
executables are sufficient, so remove the installer part"); the `.md`
association is carried by the standalone owner-run scripts
`registration/register.ps1` / `unregister.ps1` (FR-010) — no install-time
registration exists, and Q-005 is closed NOT NEEDED (requirements: nothing of
that kind is deferred). Tauri's bundler *can* still emit NSIS/WiX installers
and their association verbs — a framework capability this project does not
use; the bundle section keeps only what feeds the exe's icon (O32/T-067's
landed shape: `bundle: { active: false, targets: [], icon: [...] }` —
`active:false` closes `tauri build`, `targets:[]` closes the `tauri bundle`
subcommand, `bundle.icon` stays because tauri-build reads it for the exe's
icon resource; `fileAssociations` and `windows.nsis` are gone).

*(Superseded record — the pre-O32 decision and its examination, kept verbatim
as the decision history; this record runs through the "Trade-off accepted"
bullet and ends at the "End of the pre-O32 record" marker — nothing in it is
current; the handler-listing assert after the marker is current text.)*

**Decision: Windows ships exactly one installer format — the NSIS
`MarkdownViewer-setup.exe` from `npx tauri build`. MSI is not built.**

FR-010 is the hard requirement: the installed deliverable must *emit* Windows
file-association registry verbs so the user can make MarkdownViewer the
default `.md` handler. Examined against that requirement:

- **Both Tauri formats can emit the verbs** **[known: checked against the
  tauri-bundler sources and Tauri's Windows-installer documentation during
  this stage]** — the NSIS template iterates `bundle.fileAssociations` and
  runs `APP_ASSOCIATE` per extension (writing the `.md` verb, the ProgId and
  the `shell\open\command` line), and its uninstall section runs the matching
  `APP_UNASSOCIATE`; the WiX/MSI template likewise emits ProgId, Extension
  and Verb components. So emission alone does not pick the winner — the
  tie-breakers below do.
- **Registration scope matches the rest of the story.** NSIS's default
  install mode is `currentUser` — no admin rights, files under
  `%LOCALAPPDATA%`, registry writes under HKCU **[known]**. That is the *same
  user-scope model* as the bare-executable HKCU fallback (next section): one
  registration story, installed or not. The MSI template is
  `InstallScope="perMachine"` — admin elevation and HKLM writes **[known]**,
  a worse fit for a personal viewer.
- **Build prerequisites are lighter.** MSI builds require Windows plus the
  VBScript optional Windows feature **[known]**; NSIS has neither constraint
  and cross-builds **[known]**.
- **Uninstall cleanup is built in** — the bundler's `APP_UNASSOCIATE` plus
  the repo-owned uninstall hook (below, T-019) remove everything the install
  wrote; see the ownership statement below.
- **One format, one upgrade path.** Each format's uninstall/upgrade history
  stays on its own root — the NSIS installer's ARP (Add/Remove Programs)
  entry is written through `SHCTX` to
  `Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCTNAME}`,
  HKCU in Tauri's default `currentUser` mode **[known: tauri-bundler
  `installer.nsi`]**, while perMachine MSI's ARP entry sits under HKLM
  **[known: tauri-bundler `main.wxs`]** — with **no coordinated upgrade
  story** between them **[known: `installer.nsi` + `main.wxs`]**.
  Cross-format detection runs *both* ways: `installer.nsi` finds a prior
  WiX/MSI install (`Var WixUninstallKey`, `FindWixInstall`, the reinstall
  page and its downgrade check) and `main.wxs` searches the NSIS default key
  first (`RegistrySearch Root="HKCU"`, commented *this is how the nsis
  installer stores the path*; the `INSTALLDIR` NOTE: *NSIS default-key
  search first*) **[known: both templates re-fetched in this pass]** — but
  neither template runs the other's upgrade; each only takes the other's
  prior install into account (NSIS to migrate away from it, MSI to reuse its
  directory). What each format keeps to its own root is that uninstall/upgrade
  *record*, not every key: perMachine MSI also writes HKCU — the
  `InstallDir` value and the shortcut keypaths under the same
  `Software\Manufacturer\ProductName` key NSIS writes **[known: `main.wxs` +
  `installer.nsi`]**. Shipping one format (NSIS, the decision above) leaves
  exactly one registration history and one upgrade path — the
  dual-registration concern is why both are never built.

**Trade-off accepted:** MSI suits enterprise/Group-Policy deployment, which
the owner never asked for — Q-005's deferral list (distribution channels,
package-manager packaging, auto-update) stands untouched (SW-010).
*End of the pre-O32 record — the assert below is current text, rewritten to O32.*

**Packaging gate — the handler-listing assert (system.md's backstop),
rewritten to AC-015's owner-run legs (O32).** No installer is installed and
no install-time verb emission exists to query: after the **owner** runs
`registration/register.ps1` on the target platform (agents never execute
registration — the standing rule), the packaging verification queries *the
OS's own handler registration state* for `.md` and asserts MarkdownViewer is
listed as a handler:

- **Windows:** the registry state contains the MarkdownViewer ProgId for
  `.md` (extension `OpenWithProgids` / default value), and its
  `shell\open\command` resolves to `MarkdownViewer.exe "%1"`. This is the
  FR-010 / AC-015 backstop: if `register.ps1` stops writing the material,
  the assert fails even if the artifact still builds.
- **Windows, cleanup half:** after the **owner** runs
  `registration/unregister.ps1`, the same query must find **no**
  MarkdownViewer ProgId or verb keys left behind, any pre-existing handlers
  untouched (AC-015's owner-run cleanup leg).
- **Linux and macOS:** registration mechanics beyond the shipped Windows pair
  are **UNDECIDED** at system/architecture (FR-010 keeps the three-platform
  guarantee and names the mechanism classes — `.desktop`/`xdg-mime`,
  `Info.plist`/Launch Services; only the Windows script pair ships today), so
  the handler-listing assert on those platforms is written when those
  mechanics are decided; the *default*-designation leg stays the user's
  (`xdg-mime` action / Finder → Change All) and is checked after the user
  performs it — AC-015's own sequence.

Size figures for the artifacts, if quoted anywhere downstream: the Tauri
portable deliverable sits in the ~5–20 MB class **[estimate]** (the same
projection class as system.md's comparison cell; the pre-O32 figure carried a
~3–10 MB installer class — gone with the installer, O32) —
always labeled `[estimate]`, never promoted to a citation.

## Per-OS association architecture (FR-010) — who provides what (O32)

Post-O32 the association has exactly one shipped source — the two
repo-owned registration files (FR-010, owner-run) — and the bundler's former
`bundle.fileAssociations` emitter is out of the config with the installer cut
(O32/T-067; SW-006 rewritten on system's side). The Linux/macOS mechanism
classes are named by FR-010, their mechanics undecided (honest residual —
only the Windows pair ships today):

| Platform / path | Registration material | Emitted by (owner) | How the user makes it *default* (FR-010) | Cleanup ownership |
|---|---|---|---|---|
| **Windows, installed** — *superseded pre-O32 record: no such path exists (O32: no installer); the cells below are kept verbatim as the record of what T-019 wired* | Registry shell verbs + ProgId for `.md`, user scope (HKCU) | **Bundler config**: Tauri's NSIS installer generated from `fileAssociations` **[known]** | OS-owned UI: "Open with → Always" / Default apps (never self-appointed by the app) | **The installer's uninstall step** (bundler-generated `APP_UNASSOCIATE` plus the repo-owned `NSIS_HOOK_POSTUNINSTALL` hook — wired via `bundle.windows.nsis.installerHooks` to `src-tauri/nsis-hooks.nsh`, landed at T-019 — deleting the association's side keys in its own uninstall macro: the `<ProgId>_backup` value, the empty `.md` default the restore writes when nothing was backed up, and the shell's `Explorer\FileExts\.md\OpenWithProgids` entry; command-4 pinned) |
| **Windows** (FR-009's portable `MarkdownViewer.exe` — the shipped path since O32; no install) | HKCU-user-scope registration under `HKCU\Software\Classes` — no admin rights needed (system.md's stated fallback) | **Repo-owned registration files** (the install/uninstall script pair under `registration/`: `register.ps1` + `unregister.ps1`, landed with implementation part 1 — exists on disk, read this pass) | same OS-owned UI | **Its own unregister counterpart**, run explicitly by the user who ran the registration; the runtime app never writes the registry (runtime write-scope stays as system.md states it) |
| **Linux** | `.desktop` entry carrying `MimeType=text/markdown;text/x-markdown;` (FR-010's named mechanism class) | **UNDECIDED** at system/architecture — only the shipped Windows pair exists; the bundler's `fileAssociations` emitter left the config with the installer cut (O32/T-067), so how the entry is produced is open (FR-010 keeps the guarantee) | **User action:** `xdg-mime default MarkdownViewer.desktop text/markdown` — Linux grants no application the right to self-appoint, which is exactly FR-010's "the user SHALL be able to make it the default" | Decided with the mechanics above (a file-shaped registration needs no uninstaller); the OS resyncs its desktop database |
| **macOS** | `CFBundleDocumentTypes` inside `MarkdownViewer.app`'s `Info.plist` (FR-010's named mechanism class) | **UNDECIDED** at system/architecture — same residual as Linux (only the shipped Windows pair ships); FR-008's citation kept as committed: platform differences stay in packaging config, not forked sources | Finder → Get Info → Open with → Change All (Launch Services registers the bundle on first launch) | Removing the `.app` unregisters it with Launch Services (OS-owned rescan) |

**Cleanup ownership (O32-rewritten) — the implication the amendment review
named, stated flat: on the shipped Windows path cleanup lands in
`registration/unregister.ps1`**, the repo-owned mirror of the script that
wrote the material — run by the owner (FR-010); the packaging gate's
owner-run cleanup assert (above) proves it. *(Pre-O32 record follows: the
installed path — then the only registered one — and the T-016/T-019 history,
kept as the record; that path and its hook no longer exist, cut with the
installer by T-067.)* On that installed Windows path it landed in the installer's
uninstall step, because that was the same generator that wrote the verbs —
the entity that registers, unregisters. The packaging gate's cleanup assert
(above) proves it. T-016's packaging e2e (finding F4) showed the bundler's
half stops at its own ProgId and leaves the association's side keys behind —
the `<ProgId>_backup` value, the empty `.md` default the restore writes when
no prior association existed, and the shell's `FileExts\.md\OpenWithProgids`
entry — so the repo-owned hook the table above anticipates landed at T-019
(`bundle.windows.nsis.installerHooks` → `src-tauri/nsis-hooks.nsh`,
command-4 pinned) and removes exactly those three: the rerun's PostUninstall
reports `fully-clean = True`, and a second PostUninstall snapshot 46 s
later also shows no `OpenWithProgids` entry — consistent with a
non-resurrecting uninstall (the direct re-resolve probe was run in-session
but not logged: session-attested) — only the user's own Open-with MRU
history, which pre-dates the install, remains. *End of the pre-O32 record.*
The shipped path (post-O32: the only Windows path) carries its own
repo-owned unregister counterpart — `unregister.ps1`, run by the owner;
Linux and macOS registration mechanics are undecided, and a registration
that *is* a file needs no uninstaller either.

**Runtime boundary:** registration is a build-plane tooling action (the
owner-run scripts); the running application performs no registration, no self-association
and no registry writes — consistent with system.md's external interfaces:
read-only file access, no network, and no writes to documents — the shell's
only file write is the config-dir view-settings record (FR-025, inventoried
under system.md's *Data storage*). This adds no new external
interface.

## Path launch (FR-011): launch policy and argv flow

**Decision: single instance; a second Open forwards its path to the running
window, which replaces the current view.** System.md confirmed feasibility
and left the policy here.

**What a second right-click → Open does:** the new process never fully comes
up — `tauri-plugin-single-instance` **[known]** hands its command line to the
already-running instance, which runs the normal open pipeline with the new
path: the second document replaces the first in the same window, with no
dialog, exactly as an in-app open does (FR-002). No second window, no queue,
no modal.

Reasoning:

1. **Consistency with the product.** FR-011 says the association launch
   "lands in the same rendered state the in-app open produces" and FR-002
   already defines open-as-replace. Two policies (replace in-app, spawn
   window from the OS) would be two behaviors for the same operation.
2. **The memory budget prefers it.** Idle process-tree RSS is already in the
   ~150–300 MB class **[estimate]** (webview children); a fresh instance per
   Open doubles that baseline per document and spends NFR-MEM-001's 1,600 MiB
   budget on windows nobody requested. One instance, one DOM copy
   (system.md's trade-off 1) is the structural enabler of the confirmed
   envelope.
3. **The watcher model assumes it.** P4 watches *the current path*; a
   multi-window policy would need per-window paths, per-window watchers and
   window state — none of which exists in the system definition (Q-006
   discipline: no invented scope).
4. **Cost is near zero.** The plugin's feasibility was confirmed upstream
   **[known]**; the forward path adds no new timing number — FR-011
   explicitly measures only cold launches against PERF-003/PERF-001, and a
   warm forward is neither.

**Trade-off accepted:** reading two documents at once side by side means
switching between them by re-opening (the viewer has no recent-files list —
Q-006). If parallel windows are ever wanted, that is a new requirement, not a
hidden behavior.

**argv flow, shell → arg → webview:**

1. **Cold launch:** the OS runs `MarkdownViewer.exe "C:\path\doc.md"` — the
   association verb's command line is `"…\MarkdownViewer.exe" "%1"`
   **[known: `register.ps1`'s `shell\open\command` writes exactly this line; the pre-O32 NSIS template's verb was its twin]**.
2. **shell** reads `std::env::args`; a **switch-shaped token is decided
   first** (FR-037 / T-077's parser: help / version / usage-error answer at
   the command line with no window — the *shell argv intake* interface above),
   and with none present the first positional argument is the
   path (zero arguments ⇒ empty viewer, PERF-003's oracle). No dialog on this
   path (FR-011); the dialog belongs only to the in-app open.
3. **shell** reads the file read-only. Unreadable ⇒ FR-006's visible error,
   window stays open and responsive.
4. **mdcore** turns the text into the render payload (single parse, single
   layout downstream — the PERF-001 path).
5. **shell** sends `render(payload)` through the **ipc-contract**; the
   **bridge** delivers it to **render-surface**, which presents it. Window
   shown and interactive within PERF-003; first fully rendered frame within
   PERF-001.
6. **Warm launch:** steps 1's process start is intercepted by the
   single-instance forward; the path arrives at the running instance's argv
   intake, which re-enters at step 3 — same pipeline, replacement semantics.
   From here the **watcher** may attach to the new path (SW-004), and the
   refresh loop covers it like any other opened document.

## Drag-and-drop mechanism (FR-015) — decided here (O10's deferral)

**Decision: option (a) — Tauri's native drag-drop, handled shell-side (C3).
`dragDropEnabled` stays at its default `true` (the scaffold's `tauri.conf.json`
carries no such key — config untouched), the shell listens for the runtime's
drag-drop events Rust-side, and a dropped path re-enters the existing open
pipeline. The HTML5 `dataTransfer` route (b) and the hybrid (c) are rejected;
the reasoning follows. No crossing message is added: the contract stays FOUR.**

What FR-015 demands (requirements' final text, read this pass): the drop is
"a second *route* into FR-001's rendered state, not a second open pipeline";
the accepted set is exactly File → Open's (`.md` — one rule for both routes);
the drop switches under FR-002 and **the watch follows the dropped path**
(Q-002); AC-020 adds a visible FR-006 error for a `.png` or folder drop and
checksums unchanged (a drop opens, never writes). The datum all of this needs
is the **absolute path** — the shell's `open_path` and the watcher both work
on paths, never on file contents.

**Why the native route, judged from Tauri's own source and docs:**

- **The flag is a window config, default true, and it consumes the gesture on
  Windows.** `drag_drop_enabled` is a `WindowConfig` field —
  `#[serde(default = "default_true", ...)] pub drag_drop_enabled: bool` — with
  the doc comment: *"Whether the drag and drop handlers used internally to
  generate `DragDropEvent`s are enabled on the webview. By default it is
  enabled. Disabling it is required to use HTML5 drag and drop on the frontend
  on Windows since we replace the drag drop handler of WebView2."* **[known:
  tauri-utils `config.rs`, fetched this pass; the field maps to
  `WebviewBuilder::disable_drag_drop_handler`]**
- **Enabled (the default), the runtime installs the native handler and
  delivers paths Rust-side.** `tauri-runtime-wry` gates the wry handler on
  `webview_attributes.drag_drop_handler_enabled` and maps wry's drag-drop
  events onto `tauri::DragDropEvent` **[measured: local cargo registry,
  `tauri-runtime-wry-2.12.5/src/lib.rs:4786-4808`]**, whose `Drop` variant
  carries `paths: Vec<PathBuf>` (plus `Enter { paths, position }`, `Over`,
  `Leave`) **[measured: docs.rs tauri 2.12.7 `DragDropEvent`]**. Which builder
  callback receives it is decided by the runtime's kind switch, not by the doc
  example: this app has exactly one webview, built without the `unstable`
  feature, so it is `WebviewKind::WindowContent` **[measured:
  `tauri-runtime-wry-2.12.5/src/lib.rs:4604-4609`]** — and that kind posts the
  drop as a SYNTHESIZED WINDOW event: `WindowContent` →
  `SynthesizedWindowEvent::DragDrop` (`lib.rs:4812-4816`) →
  `WindowEvent::DragDrop` (`lib.rs:1411-1415`, dispatched to the window
  listeners at `lib.rs:4186-4212`) → `window_event_listeners`, i.e. the shell
  consumes it under **`Builder::on_window_event`**. Tauri keeps that set
  disjoint from `Builder::on_webview_event`'s `webview_event_listeners` (tauri
  `app.rs:2197-2202` vs `app.rs:2218-2223`, registration at
  `manager/window.rs:97-111`; `WebviewEvent` carries nothing but `DragDrop`,
  `app.rs:202-205`), so there is no bridge between the two **[measured:
  T-032's source trace over tauri 2.12.7 / tauri-runtime-wry 2.12.5 in the
  local cargo registry, 2026-11-28]**. `Builder::on_webview_event` — whose own
  doc example does match this shape verbatim,
  `tauri::WebviewEvent::DragDrop(event) => …` **[measured:
  `tauri-2.12.7/src/app.rs`, example verbatim]** — is the consumer for a CHILD
  webview (a second webview on the same window, or the `unstable` feature:
  `lib.rs:4160-4184`); for the normal stable window it never fires, so the
  example alone does not describe where this app's drop lands (the
  docs-example trap T-032's review named). The shell registers BOTH
  callbacks — `on_window_event` is the one that runs the chain here,
  `on_webview_event` stays the consumer for that child case — filters the
  dropped paths against the dialog's accepted set, and re-enters `open_path`
  — the same intake owner as argv and the dialog.

**Option (b) — HTML5 `dataTransfer` + a bridge path — rejected on two facts:**

- **No path datum exists on any of the three engines.** `dataTransfer.files`
  yields `File` objects; the standard File API exposes `name`, `size`, `type`
  and `lastModified` — **no absolute path** on WebView2, WebKitGTK or WKWebView
  **[known: HTML File API; the industry witness is Electron, which ships
  `webUtils.getPathForFile` because its own `File.path` augmentation had to be
  superseded — "This method superseded the previous augmentation to the `File`
  object with the `path` property" (Electron web-utils docs, fetched this
  pass)]**. Without a path the shell's watcher cannot follow the dropped file
  (FR-015's own clause) and `open_path` has nothing to open; reading the file
  in the webview instead would be exactly the **second open pipeline FR-015
  forbids**, and shipping contents to the shell would be a **further crossing
  message** — a fifth before AR-1's grant, a sixth after it — rejected by the
  count discipline the contract pins: the set was closed at five since that
  grant (T-039) and is closed at seven since AR-3's (T-079), each amendment
  moving the crate doc's closed-set line with its implementation ticket.
- **On Windows it does not even reach the webview without a config flip.**
  With the default `dragDropEnabled: true`, Tauri *replaces WebView2's
  drag-drop handler* (doc quote above), so HTML5 drop events never arrive on
  the platform this product ships on first; option (b) therefore requires
  flipping the config away from its default — a change made for a mechanism
  that still lacks the path datum. **[known: same config doc]**

**Option (c) — hybrid — rejected:** the flag is one boolean, so the two
routes cannot both be live on one build (FR-008): enabled consumes the
gesture on Windows, disabled surrenders the native `paths` event everywhere.
A hybrid that keeps native paths and adds webview-side reading inherits (b)'s
two failures (no path for the watch; content reading = second pipeline). One
mechanism, exactly as the copy decision argued.

**Crossing-message impact — measured, none; the set stays FOUR at that pass —
five since AR-1's grant (T-039, Interfaces bullet), seven since AR-3's
(T-079), which the drop does not
touch.** The contract
on disk was exactly `ShellToWebview::Render` plus
`WebviewToShell::{Refresh, BlockError, WriteClipboard}` with the crate-level
doc *"The message set is closed at FOUR … no fifth message"* — that pass's
pin, superseded by AR-1's grant (T-039): the closed set, and that doc line,
are five with `OpenDialog` added, and seven with `back` and
`close_document` (AR-3, T-079). Grep for
`drag`/`drop` over `ipc-contract/` returned zero hits (both read this pass).
The drop itself never crosses: it is shell-side intake, like argv. FR-006's
rejection surface already crosses — `RenderPayload::Unreadable(ReadError)`
rides the existing `render` message (*"FR-006's visible, non-fatal read
failure — a contract type (it crosses inside `RenderPayload`; D2 keeps it out
of mdcore, DS-004 keeps it out of the message set)"* — `ipc-contract/src/lib.rs`,
read this pass), which is what AC-020's visible error uses. Design amends no
enum for the drop.

**Capability/ACL impact — measured, none: the drag-drop decision needs no
capability entry; the file's current value, since O11's application, is
exactly `["core:default", "core:window:allow-set-fullscreen"]` (it read
exactly `["core:default"]` before that - the repository-state note and the
fullscreen section record the same two-era truth).** `dragDropEnabled` is a
window config field, not a
permission (above); the generated catalog's only `drag` tokens are
`core:window:allow-start-dragging` / `allow-start-resize-dragging` — window
move/resize commands, unrelated to file drag-drop — in
`gen/schemas/acl-manifests.json` and both schema files (grep, read this
pass); **no drag-drop permission exists to add**, and the Rust-side builder
callback is not ACL-gated (the same fact the fullscreen section used for
Rust-side calls). `src-tauri/capabilities/default.json` therefore needs no
change and the `capability_is_core_default_only` pin test keeps passing
untouched — contrast AD-008, which grew one entry. For the record: if design
ever wants drag-over polish, frontend listening to Tauri's core
`tauri://drag-enter/over/drop/leave` events (emitted to the webview by the
runtime — `tauri-2.12.7/src/manager/window.rs:36-39`, read this pass) is
already covered by `core:default` → `core:event:default` (`allow-listen`,
`allow-unlisten`, `allow-emit`, `allow-emit-to` — measured in the same
catalog) and adds **no ipc-contract type**: core events are Tauri's surface,
not C4's. Named here for completeness - the JS-side facility behind those
events is Tauri v2's `getCurrentWebview().onDragDropEvent()` (built on exactly
the `tauri://drag-enter/over/drop/leave` subscriptions above), and it delivers
the **paths payload**: `DragDropEvent`'s `enter` and `drop` variants carry
`paths: string[]` (`over`/`leave` carry none) **[measured:
`node_modules/@tauri-apps/api/webview.d.ts` - `type DragDropEvent` at :47-69,
`onDragDropEvent` at :538 - and `event.d.ts`'s `TauriEvent` (`DRAG_DROP =
"tauri://drag-drop"` at :124), read this pass]** - so the webview does receive
the dropped paths even though the File API gives none. Relaying them
webview → shell is still rejected **on the count**: a path is app data outside
the typed message set — a fifth crossing before AR-1's grant, a sixth after
it — which the contract closes (five since AR-1's grant, T-039; seven since
AR-3's, T-079 — the crate doc's
closed-set line moves with each grant); and the fs/content
route (the webview reading the file itself) hits DS-002's no-frontend-`fs:*`
floor ("no frontend `fs:*` (file access is shell-owned, C3/D1)") plus FR-015's
second-pipeline ban. Completeness of the (b)-rejection above, not a change of
decision: option (a) stays as minimal as stated.

**Which component owns the drop target: C3, the shell — reasoned from the
D-rules.** The gesture lands on the native window/webview and is consumed by
the runtime handler (D1: the shell is the only component allowed to touch
Tauri; the listener is a Rust-side builder callback where `open_path` already
lives). D4 forbids render-surface from importing Tauri at all — so C5 owns no
drop handler (there is no HTML5 `drop` listener to own on Windows anyway);
D5 makes the bridge the sole frontend Tauri importer, and the bridge route
needs the rejected path/content relay (fifth crossing).
C5's role stays downstream: it presents the `render` payload that already
crosses, error state included. FR-015 demands no mid-drag visual feedback
(AC-020 observes only the drop's outcome; the OS supplies the standard drag
cursor); a drag-over highlight, if wanted, is a **design-stage polish item**
reading the core events above — stated, not invented here.

**Envelope: no new numbers.** The drop re-enters `open_path` and rides the
same parse → paint pipeline as every other route (system's O10 row already
records this), so the confirmed envelope and the QA table stand unchanged —
the 300 ms row's trigger list above now names all three triggers.

**Handoffs.** **Design** writes the W-workflow for the drop after this
decision. FR-015 decides the outcome (multi-item → FR-006 visible error); the
workflow detail (count check + error kind) is design's - along with the
gesture sequence and whether to spend the polish item: workflows are design's,
per this document's interface rule. **System** — its external-interfaces row still
reads "the *mechanism* — shell-side drag-drop events vs a webview
`dataTransfer` + path bridge, i.e. whether this adds an IPC message — is
architecture's decision, as with the clipboard row"; this section is that
decision (shell-side native events, no crossing message — five since AR-1's
grant, T-039, seven since AR-3's, T-079), and the row's deferral
clause retires whenever system's lane next touches the row — the exact
clipboard pattern, no other system change owed.

## Copy mechanism (FR-013) — decided here (O8's amendment)

**Decision: one mechanism for every clipboard write the application performs —
the Tauri clipboard plugin `tauri-plugin-clipboard-manager`, invoked from the
shell (C3). FR-013(i)'s selection copy stays the webview engine's own native
copy, deliberately not intercepted. The pure-webview option and the hybrid are
rejected; the reasoning follows.**

What FR-013's three payloads need — all three, from one build (FR-008):

- **(i) selected document text → `text/plain`:** the engine's native
  selection copy (Ctrl/Cmd+C and the context-menu Copy). No API call of ours,
  no secure context, no capability, **no crossing message**. Interception is
  not even available: the context-menu Copy path is the webview's own native
  UI on all three platforms, so routing it through any API would break the
  affordance the requirement names.
- **(ii) rendered diagram → `image/png`:** render-surface rasterizes the
  rendered mermaid SVG through an ordinary canvas (`toBlob('image/png')` —
  free inside the engine, no new dependency, frontend code command 5 already
  lints), sends the bytes as the `write-clipboard` message's `image-png`
  variant; the shell hands them to the plugin's `write_image`. Rasterizing
  in the webview is the only place the diagram exists; doing it in Rust
  would mean a new SVG-rasterizer dependency — rejected.
- **(iii) math markup → `text/plain`:** the exact `$…$` / `$$…$$` string,
  delimiters included, rides the `write-clipboard` message's `text` variant;
  the shell calls the plugin's `write_text`.

**Why not the webview Clipboard API — the cross-platform reality, judged for
image/png and secure context:**

- **Windows/WebView2** is the platform where the API exists most reliably:
  v2 serves production from `http://tauri.localhost` (migrated from v1's
  `https://tauri.localhost`) **[known: Tauri v1→v2 migration docs, read this
  pass]** — a loopback-class origin Chromium treats as a secure context, and
  the form Tauri's maintainers deliberately kept to preserve secure-context
  APIs **[known: tauri issue #3007 discussion (witnessed in the O8 round)
  plus the fixing PR 7645, `feat(core): Allow http origin on Windows,
  fixes: #3007` (merged) - PR fetched this pass]**.
- **Linux/WebKitGTK:** `navigator.clipboard` was *undefined* in Tauri windows
  **even when `window.isSecureContext` was true**, and the async Clipboard
  API reached WebKitGTK only with upstream WebKit 2.40 (fix merged March
  2023) **[known: wry issue #719 + WebKit bug 211979, read this pass]** —
  Q-001's floors (Ubuntu 20.04+, Debian 11+ class) include releases predating
  that line, and image/png `ClipboardItem` support in WebKitGTK is not
  established at all.
- **macOS/WKWebView:** even where the API exists, `navigator.clipboard.write`
  with an `image/png` `ClipboardItem` fails once anything is awaited before
  the call (transient activation), while canvas rasterization is inherently
  async **[known: WebKit bug 222262, read this pass]** — exactly the shape
  of FR-013(ii).
- Therefore webview-only **cannot be certified for FR-013(ii) (and not even
  for a plain `writeText` on the Linux floor) on all three OSes from one
  build (FR-008)** — that is the deciding fact, not dependency-count
  preference.
- **The hybrid (text via webview, image via plugin) is rejected** for the
  same reason on its text half: `writeText` carries the identical
  secure-context/version gates above, and the `document.execCommand('copy')`
  fallback is itself permission-flagged on WebKitGTK **[known: wry #719
  discussion — `enable_clipboard_access` only unlocks `execCommand`]** — and
  since the image path needs the plugin on every platform regardless, routing
  the markup string through that same plugin costs nothing. One mechanism.

**Why the plugin clears the bar:** it is a Rust-side path onto the OS
clipboard (arboard underneath: `clipboard-win` on Windows, `objc2-app-kit` /
NSPasteboard on macOS, `x11rb` with an optional `wl-clipboard-rs` on Linux
**[known: docs.rs arboard 3.7 dependency list, read this pass]**) — no secure
context, no webview permission, uniform behavior. Every per-OS branch lives
inside the crate, none in this repository's sources, so **one source tree
still builds all three platforms (FR-008) unchanged**. The costs are stated
in full: one new Rust dependency (D1's manifest + command 6's supply-chain
set) and the contract's fourth message (below).

**Contract impact — the count must never be ambiguous: the crossing messages
are now FOUR, not three.** The set before this round was three —
`render`, `refresh`, `block-error` (C4 + design's enums). Copy involves the
shell, so the contract grows by exactly one: **the fourth message is
`write-clipboard` (webview → shell), payload tagged `text (string) |
image-png (bytes)`**. FR-013(i) adds none. No other O8/O9 item adds a
message; design's amendment round amends its enums to these four (exact
type/serde spelling is design's to write, per this document's interface
rule).

**Capability surface: `core:default` stays exactly as design pinned it
(DS-002) — no new capability.** The fourth message rides the same event
surface the existing three use, and the plugin is called **Rust-side only**:
its JS package (`@tauri-apps/plugin-clipboard-manager`) is never imported by
any frontend module, and its `clipboard-manager:*` permission entries are
deliberately absent from the capability file **[known: Tauri v2 capabilities
docs, read this pass — plugin commands need a capability grant; commands the
app registers itself are allowed by default]**. The rejected wiring — bridge
importing the plugin's JS API — would have grown both the capability file and
the D4/D5 import surface; neither changes here.

**Conformance impact of the decision** (this is *not* the webview-only case,
so there is no "no conformance change" to claim): the truthful updates land
in the table below — the D1 manifest-review row now names the plugin, the
six-command map's command 6 enumerates it (cargo-deny covers its licenses
under O9), and C4's round-trip covers all four messages. **No seventh
command, no new capability entry, no frontend import rule change.**

## Search and skins (FR-012 / FR-014) — boundaries confirmed (O8)

- **Search stays inside render-surface — confirmed.** Per system.md's fixed
  mechanism: plain TypeScript find over the presented DOM (query input,
  indication, count, next/previous), owned by C5. **No search library, no
  Rust, no contract message, no capability, no new component**; C6 is not
  involved. It runs on demand against the DOM that already exists (a rendered
  mermaid diagram is an image and contributes no searchable text — FR-012's
  own reading). System.md's O8 amendment round hands this stage a
  **three-part structural mandate for FR-012** (its *Amendment impact*
  section, carried as trade-off 6), accepted here as C5's structural
  obligations: (1) no find work on the first-frame critical path — the match
  index over the displayed text is built lazily on first invocation (or
  cheaply enough to keep PERF-001); (2) a refresh never re-walks the whole
  1 MB text synchronously inside the 300 ms window — the index is invalidated
  and rebuilt on demand (or incrementally with the swapped DOM); (3) **one
  single-copy index**, a small structure over already-counted text that never
  duplicates the document (the single-DOM mandate behind MEM-001). Command 5
  lints the code **with no new command, but not with no config change** -
  the `.ts` tree is covered by the tracked config extension + `typescript-eslint`
  parser (landed with T-005's gate-gap round; system.md's
  post-rework O8 gate-coverage section); if a statement fails at test time,
  the threshold goes back to requirements — never a looser local number.
- **Theme is CSS-surface-only — confirmed.** Skins are the CSS
  custom-property set plus a `prefers-color-scheme` listener for **system**
  (system.md's fixed mechanism), owned by C5: document surface, text,
  controls, find bar, viewer chrome. **No new dependency, no capability
  change (`core:default` unchanged), no contract message.** The one honest
  boundary: the *native* OS title bar is platform chrome CSS cannot reach —
  `core:window:default` carries only the `theme` **getter**, so a
  webview-invoked `set_theme` would require `core:window:allow-set-theme`,
  i.e. capability growth this stage does not authorize **[known: core
  permissions reference, read this pass]**. AC-019's observable is the
  document surface's computed colors, which the CSS mechanism owns; where
  the native title bar follows the OS preference is platform behavior. If
  design wants the native title bar to track the *session* skin, its two
  routes are a webview-drawn title bar (`decorations: false`, pure CSS, no
  capability or contract cost — placement/UX is design's call) or a
  shell-side theme set (which would re-open the message count above). **Both
  are recorded as design-stage watch items; capability and contract stay as
  stated in this document.**
- **Diagram legibility over the dark surface (T-001's O8 review follow-up 4)
  — recorded as a DESIGN-STAGE WATCH ITEM, which is where T-001's review
  already routed it.** FR-014's pixels-fence says diagram/formula pixels are
  document content and are not re-themed by the skins, so whether mermaid's
  own colors stay legible on the dark document surface is a presentation
  question design answers when it places the skins — escalating to
  requirements only if the fence itself would have to change.

## Fullscreen mechanism (FR-016) - decided here (O11)

**Decision: the chord is caught in the webview by the bridge (C6), which
issues Tauri's core window command `set_fullscreen(true|false)` - the same
chord enters and exits. The command is capability-gated, so the capability file
grows by exactly ONE entry, `core:window:allow-set-fullscreen`, and FR-016
itself authorizes it: the requirement demands the mechanism, the same argument
that authorized FR-013's clipboard plugin. No ipc-contract message is added:
the crossing set stays FOUR.**

**The ACL measurement - does `core:window:default` cover the fullscreen set and
exit?** [measured: the scaffold's `src-tauri/gen/schemas/acl-manifests.json`,
read this pass - the DS-013 round read the same file the same way]:

- **The read is covered.** The `core:window` default set (28 entries) carries
  `allow-is-fullscreen` - `"commands":{"allow":["is_fullscreen"]}`.
- **The write is not - and enter and exit are ONE command.** Both directions
  are `set_fullscreen` (`true` enters, `false` exits), and while the manifest
  carries the entry
  (`"identifier":"allow-set-fullscreen", ... "commands":{"allow":["set_fullscreen"], "deny":[]}`),
  it is **absent from the default set** - precisely where `allow-set-theme`
  sat in the O8 round (`allow-theme` in, `allow-set-theme` out; measured there,
  re-measured here).
- **Deliberately not taken:** `allow-set-fullscreen-on-monitor` and
  `allow-set-simple-fullscreen` exist in the manifest and stay out - FR-016 is
  one window and one chord (no monitor selection, no second macOS variant; the
  same no-invented-scope discipline as everywhere else).

So there is no no-capability path for the required mechanism: **one permission
entry is required - `core:window:allow-set-fullscreen`** - as the second entry
of `src-tauri/capabilities/default.json`'s permissions array (at this round's
decision time the array was exactly `["core:default"]`, and **since APPLIED by
implementation's O11 round**: the array on disk now reads exactly
`["core:default", "core:window:allow-set-fullscreen"]`, the floor-describing
`description` line was rewritten with it, the fullscreen path now exists in
the tree (the bridge's chord + the capability-gated core command), and
`capability_is_core_default_only` asserts the two-entry set - config and
expected set applied in ONE motion).

**Authorization - within FR-016, argued the way O8 argued the clipboard
plugin.** The requirement *demands* the mechanism (the SHALL-enter / SHALL-exit
text above, with AC-021's chord-alone exit and no title-bar button), so the
minimal surface that can carry it sits inside the requirement's authorization:
one named entry, and nothing else grows. The contrast with the declined
`core:window:allow-set-theme` entry (O8 round) is exactly the requirement's
boundary, stated without compressing FR-014: this document does not re-scope
the requirement — FR-014's own text applies the skin *to the whole window:
title bar/chrome, document background, text, and controls*, and where that
scope lands (the native title bar CSS cannot reach) is design's **DS-013** to
decide; the capability question itself is unchanged — FR-014 never demanded a
capability, so `allow-set-theme` stays declined — while FR-016 asks for
the *window state change itself*. The
chord arrives as webview keyboard input (F11 / Ctrl+Cmd+F), so without the
entry the webview has nothing legal to invoke.

**The two capability-free routes, rejected on the record:**

- **A fifth crossing message** - the webview `emit`s a toggle event and the
  shell calls `set_fullscreen` Rust-side (Rust-side calls are never
  ACL-gated). Capability-free, but it adds a fifth message: the four-count
  this document fixed, the same rule DS-013 applied to `set_theme`'s signal.
- **A shell-side chord grab** - a global-shortcut plugin or a menu
  accelerator. Capability-free too, but a *global* grab consumes the chord
  outside our window as well (other applications' F11 would stop working while
  MarkdownViewer runs), and a menu accelerator needs menu chrome that first
  exists - both against FR-016's "the chord browsers and media viewers already
  use" floor. (Reasoning recorded as the rejection basis, not a fetched
  source.)

**Crossing-message impact - measured, none.** The contract on disk is exactly
`ShellToWebview::Render` plus `WebviewToShell::{Refresh, BlockError,
WriteClipboard}` (`ipc-contract/src/lib.rs`, read this pass) and carries no
fullscreen type anywhere (grep over the contract crate and its TS mirror: zero
hits) - the set stays FOUR. The four messages ride the event channel the
capability file itself describes as "the shell-to-webview / webview-to-shell
event channel"; `set_fullscreen` joins neither that contract nor any new type -
it is Tauri's own core window command, invoked over IPC exactly like the
`is_fullscreen` getter `core:default` already grants. So the C4 round-trip row
("all four messages") is untouched, and design's O11 round amends no enum.

**D-rules and conformance - nothing changes, with reasons.** No new Rust
dependency (the call is frontend-side through Tauri's own API, so D1's edge
list gains no entry from this round), the invocation is issued from the bridge,
which is already the sole legal frontend Tauri importer (D4/D5 cover
`@tauri-apps/api/window` exactly as they cover today's imports - their rows
read true unchanged), and no conformance row enumerates capabilities, so no row
changes. The one implementation touchpoint is `src-tauri/src/main.rs`'s
config-pin test `capability_is_core_default_only`, which at this round's
authoring asserted the single-entry array `["core:default"]` (read this
pass); the handoff has since been **fulfilled in one round** - design's O11
round amended DS-002's floor first, and implementation applied the
capability-file entry *and* that test's new two-entry expected set together
(a review-visible policy change, like any capability diff, never a
silent flip). FR-016's own guarantees hold structurally: the mechanism is pure
window state - no pipeline, no document, no reload (the listener is
unconditional, so the chord behaves the same in the empty view, per FR-016's
named-case note), and restoring the pre-fullscreen size and position on exit is
the platform's own un-fullscreen behavior - not measured in this stage (no
window was run here); AC-021's oracle observes it on all three OSes, and a
platform that fails to restore sends the answer back to requirements/design,
never to silent geometry bookkeeping in the shell.

## Chord routes (FR-031 / FR-032) — decided here (AR-3, T-079)

**Decision: BOTH of O36's pending chord asks are GRANTED, each as a
field-less `WebviewToShell` variant — the sixth `Back` (wire `back`) and the
seventh `CloseDocument` (wire `close_document`). The contract moves FIVE →
SEVEN in this one round: the sixth answers item 13 (Alt+←, FR-031's chord
half), the seventh answers item 21 (Ctrl+W, FR-032's chord half) — the
second ask requirements itself disclosed when it ruled FR-032: *"the pick's
close chord makes TWO architecture asks in this round (items 13 and 21), not
one — both pending, neither assumed."* Both menu routes are untouched by the
ruling: they were already fenceless and ship regardless (FR-031's and
FR-032's own words — *"The menu route above ships regardless — it is
fenceless and complete on its own"* / *"What ships fenceless first is the
menu route"*).

*Numbering for the record: AR-1 = T-039's fifth-variant grant; AR-2 =
design's wording-note request, closed inside T-039's round; the next contract
amendment is **AR-3**, this one. Both asks were written upstream as PENDING —
their home is the requirements text (FR-031's chord paragraph, FR-032's chord
paragraph) — so, exactly as with AR-1, the request lives upstream and the
grant is this stage's, recorded on the record. FR-031 states the demand this
round answers: *"the grant must be REAL — an architecture round that grants
it, recorded on the record — and until that grant no chord ships by slip."*
This section is that record.*

**Authorization — the owner's O36 word, quoted (requirements' trail entry,
read this pass):** **O36** (owner amendment 25, 2026-11-29) — *"Implement ✅
HAVE-TO — habit breaks today (fix these) and also 💡 COULD — value-adds
(pick any)"* — referencing the rubberduck T-071 report's numbered pick list;
and requirements' own gloss of what that word covers: *"The owner's blanket
word IS the authorization the review demanded for every 'owner round' fence —
the Q-006 lifts for 10/11, the FR-025 widening for 11/15, the FR-013(ii)
flip for 26, the Scope-fence lift for 14/25, the FR-017 set widening for
5/22, and the five→six contract for 13 via a proper architecture round —
each still gets its written requirement/amendment in this specification
(T-036 discipline: the word registers, the requirement states). Item 13's
chord is recorded PENDING that architecture grant, never granted here."*
Items 13 (back chord) and 21 (Ctrl+W close) are both numbered picks of that
word (COULD class), and T-075's round dispositioned the whole class as
*"implement ALL NINE HAVE-TOs + THE COULD CLASS"* — this grant is the
"proper architecture round" the word names for 13, and the round requirements
deliberately routed the second ask to for 21.

### The four tests, applied to each ask (AC1)

**(a) Is there really no existing carrier? — read on disk this pass.**
`ipc-contract/src/lib.rs` (crate doc + enum) carries exactly five messages:

```text
channel "shell-to-webview":  ShellToWebview::Render(RenderView)
channel "webview-to-shell":  WebviewToShell::{Refresh, BlockError, WriteClipboard, OpenDialog}
```

wire spellings `render`, `refresh`, `block_error`, `write_clipboard`,
`open_dialog` (the crate doc's canonical samples, read this pass); the
TypeScript mirror is the same union —
`type WebviewToShell = "refresh" | { block_error: BlockError } | { write_clipboard: ClipboardWrite } | "open_dialog"`
(`frontend/contract/messages.ts`, read this pass). Judged one by one:
`refresh` re-opens the *current* document (F5/Ctrl+R or the bridge's startup
request) — the semantic opposite of both asks, which step *away* from the
current document; `block_error` is FR-007's report; `write_clipboard` is
FR-013's payload; `open_dialog` is FR-001's dialog request — each names its
own action, none is a generic key-intent carrier; `render` runs the other
direction. So **no existing message carries frontend→shell key intent** —
the review reading this ticket relays (*"NO existing message carries
frontend→shell key intent except the render/check pair"*) checked against
both files this pass: neither member of the pair that phrasing excepts can
serve either ask. `render` is the shell→webview direction and is not a
frontend→shell carrier at all; and `refresh` — the *one* webview→shell
message a chord already emits (F5 / Ctrl+R) — cannot stand in for either ask,
for the reason just given. Reusing `refresh` for
either chord would be exactly what FR-031 forbids by
name — *"no message is added here, none is silently reused, no hack stands
in"* — and would lie about what the shell does. The claim stands: a new
request is needed for each chord.

**(b) AR-1's criteria — the precedent's grant text, quoted (AD-010, this
document):** *"FR-001's keyboard route is a fifth, field-less
`WebviewToShell` variant `OpenDialog` (wire `open_dialog`) — the bridge's
Ctrl+O keydown arm emits it, the shell calls the existing `open_file_dialog`
— granted by AR-1 at T-039: no path datum (C4's no-path rule untouched), no
capability entry (the two-entry floor stands), no dependency in either tree,
no command (six-command gate untouched); cost: one contract variant plus its
doc line, TypeScript mirror and round-trip counts, applied by the
implementation ticket."* Every criterion of that form is met here: **(i)** the
action lives shell-side (the session history and the open document + watch
live where the paths live — requirements' own ruling for both menu routes),
so the request must cross, exactly as the dialog had to; **(ii)** field-less
→ C4's no-path rule untouched, no capability, no dependency; **(iii)** the
shell re-runs **the arm the menu entry already runs** — the pattern AR-1
used (*"the shell runs the SAME dialog flow File→Open runs"*); **(iv)** the
cost is one variant each, plus doc line, mirror and round-trip counts;
**(v)** the gate's counts move *inside* command 4 — no seventh command.

**(c) The cost accounting — grep over the tree this pass.** *Mirror files:*
the two that always move together — `ipc-contract/src/lib.rs` (two unit
variants, the crate doc's closed-set line, the channel listing, the canonical
sample list, the accept samples) and `frontend/contract/messages.ts` (union
arms, the bare-string parse branch, the header count) — plus **the round-trip
test** in command 4 (`ACCEPT_SAMPLES` 10 → 12, the Rust test
`all_five_messages_round_trip_on_the_rust_side` → seven messages, the Node
driver's `accepted` assert 10 → 12; rejects unchanged, since the new bare
strings were already refused by the closed set). *Capability floor:
untouched — a message is not a capability:* both variants ride the very
event channel the existing five ride — main.rs's own pin comment read this
pass, *"core:default (the event channel the five messages use)"* — so
`src-tauri/capabilities/default.json` stays exactly
`["core:default", "core:window:allow-set-fullscreen"]` and the config pin
`capability_is_core_default_only` (main.rs) **does NOT flip** — stated
plainly because the pin counts *capabilities*, and this grant adds none.
*Two honest corrections to the obvious guesses, both grep-verified this
pass:* `src-tauri/src/state.rs` carries **no message-count pin at all** (its
only `*_contract_pin` module is `anchor_contract_pin`, DS-026's
pagination-anchor contract — a different contract entirely), and the
`config_pin` module counts *capabilities* and config keys, not messages — no
config pin holds the message count (it lives in
ipc-contract's own tests). *Doctrines unaffected:* DS-021 (no timer, no
poll, no mark, no record, no new number) and DS-022 (no scale crosses) are
untouched — these variants carry **requests**, never results or state, which
is also why they differ from O11's rejected chord-*result* report (fullscreen
section: a report is a different ask, still refused).

**(d) The convention value on T-071's axis — both weighed together, one
story.** The rubberduck's report (the source O36 adopted) puts the axis on
the record: row C4 — *"Back/forward navigation history (browsers: Alt+←/Back;
Acrobat: Back button in the toolbar) … Follow a local link, then go back —
universal … md's local links (FR-022 opens `./other.md` in-view) make
back-navigation a real reading loop; without it a link click is one-way"*,
verdict *"COULD (strong) … ship the menu route first (fenceless), chord only
with the owner's architecture round"*; row A14 — *"Ctrl+W close
document/window | Browsers close a tab; Acrobat Ctrl+W closes the document …
close-the-thing reflex"*, verdict COULD with its chord cost spelled
*"chord route needs a frontend→shell request = would be a sixth message —
keep the menu route"*. The report's fence ledger counted *"exactly one
sixth-message candidate (C4's Alt+← chord — flagged, requires architecture
round, menu route offered fenceless instead)"*. Weighed together, the two
reflexes are **one mechanism class**, and this round gives them **one
ruling**: a chord whose action lives shell-side rides one field-less variant
that re-runs the menu's own arm — `back` for the browser-back reflex (the
higher-frequency one: the link-reading loop above), `close_document` for the
close-document reflex. Ruling them differently would make the contract's
shape follow the report's ledger rather than the mechanism: the record prices
item 13's increment explicitly (*"the five→six contract for 13"*) and prices
item 21's nowhere (*"both pending, neither assumed"*) — but the cost of each
increment is the same class of benign variant, both chords are owner-picked
SHALLs of the same round, and FR-032 routes its ask to this stage for this
round's decision. One class, one story, two variants — the count
reconciliation is stated below rather than hidden. Requirements'
window-close refusal constrains the payload and is honored exactly:
`CloseDocument` carries **close-document intent only** (spec below).

### The message spec (AC2)

**`Back` — the sixth crossing message.**
- **Type:** unit variant `WebviewToShell::Back` (`ipc-contract`), spelled by
  the enum's existing `#[serde(rename_all = "snake_case")]` as **wire
  `"back"`** — a bare string on the line, exactly like `refresh` and
  `open_dialog`. Mirror: `| "back"` in `messages.ts`'s `WebviewToShell` union
  plus the bare-string branch of `parseWebviewToShell`.
- **Emission:** the bridge's (C6) window `keydown` arm for **Alt+←** — the
  proven class (FR-031's own words: *"That chord is a frontend keydown that
  must reach the shell with a request the closed set of five messages does not
  carry"*; the same class as the existing Ctrl+O / F5 / F11 arms). The
  exact modifier exclusivity, the `preventDefault`-on-match-only rule and any
  platform spelling are **design's**, per this document's interface rule
  (architecture fixes the message, design fixes the arm).
- **Semantics — what the shell does:** the new `pipeline` arm re-runs **the
  state-derived arm File → Back runs**: pop one entry off the session history
  (shell-side, FR-031), re-enter the single open pipeline (`open_path` →
  mdcore → `render` → the watcher re-arms on the stepped path), and do
  nothing at all when the history is empty (FR-031's inert rule — no error,
  no blank view, nothing moves). One arm, two routes: menu click and chord
  are the same shell code, the AR-1 dialog pattern applied a second time.
- **Payload judgment: unit variant — not an empty struct, not a tagged
  payload.** (i) The message carries *intent* and nothing else: there is no
  datum for it to carry (no path — C4's no-path rule; no history entry or
  position — AC-039's *"no history field in any message payload"* pin; no
  window flag). (ii) Field-less makes those pins **true by construction** —
  a variant with no fields cannot leak what it does not have. (iii) It is the
  set's own idiom (`Refresh`, `OpenDialog` are unit variants whose name *is*
  the intent). (iv) An empty struct (`{"back":{}}`) would add wire shape with
  zero information and a second mirror branch whose only job is to reject
  everything.

**`CloseDocument` — the seventh crossing message.**
- **Type:** unit variant `WebviewToShell::CloseDocument` → **wire
  `"close_document"`**; mirror `| "close_document"` + the parse branch.
- **Emission:** the bridge's window `keydown` arm for **Ctrl+W** (the macOS
  twin's spelling is design's; requirements' ruling names Ctrl+W).
- **Semantics — what the shell does:** the new arm re-runs **the state-derived
  arm File → Close runs**: clear the document state, **release the file
  watch** (AC-040's strongest observable — a disk edit of the closed file must
  NOT resurrect it into the view), re-present the empty view **through the
  existing shell → webview `render` message class** (nothing new crosses that
  direction; how the empty payload is spelled is design's shape question
  inside the contract, FR-032's own deferral), reset the title to the
  application name (FR-027), keep the window open, and leave the history
  intact (FR-031: Back from the empty view re-opens the last entry). With no
  document open the arm is inert (FR-032's oracle — nothing happens, no
  error).
- **Payload judgment: close-DOCUMENT intent only, unit-shaped.** Requirements
  refused window-close on the record (*"Close = the document closes, the
  window stays"*; the window-close reading *"refused ON THE RECORD"*), and
  FR-032 warns that routing the chord through the window's own close API
  *"changes the SEMANTICS ruled above and comes back to requirements first"*.
  The granted variant honors the ruling **by construction**: it is field-less,
  so there is no window flag to carry and no payload to misread — the chord
  means "close the document", never "quit"; quitting stays OS chrome (title-bar
  X / Alt+F4), exactly as FR-032 ruled - *the OS-chrome half amended by O43
  (quoted old -> new): "quitting stays OS chrome (title-bar X / Alt+F4),
  exactly as FR-032 ruled" - the chrome REMAINS AND an explicit File → Exit
  joins the menu (FR-040, the arm shell-side like every File route); this
  message's own bound stands: it still means "close the document", never
  "quit"*.

### What changes, what does NOT (AR-1's amends/stays form)

**Amends (this grant's full surface):**
1. `ipc-contract/src/lib.rs`: the two unit variants with their doc lines; the
   crate doc's closed-set line and channel listing (five → seven, "no eighth
   message exists"); the canonical sample list gains `"back"` and
   `"close_document"`; `ACCEPT_SAMPLES` 10 → 12; the test names/comments that
   state the count.
2. `frontend/contract/messages.ts`: the two union arms, the bare-string parse
   branch, the header/doc counts — the same wire, mirrored.
3. The round-trip test (command 4): two new accepts on each side (the Node
   driver's `accepted` 10 → 12); the reject list keeps refusing object forms —
   and may gain the object-form twins of the two new bare strings (design's
   call; AR-1's `UNKNOWN_FIFTH_MESSAGE` is the precedent).
4. `src-tauri/src/pipeline.rs`: the two dispatch arms (re-running the menu
   arms above), beside the existing `WebviewToShell::OpenDialog =>` arm.
5. `frontend/bridge/bridge.ts`: the two keydown arms.
6. The menu labels when the Back/Close entries land: their chords as **label
   TEXT** (`Back\tAlt+←`, `Close\tCtrl+W`) with the accelerator argument
   staying `None::<&str>` — main.rs's measured record stands: the old
   `Some("CmdOrCtrl+O")` *"did not dispatch while the page held focus"* and
   *"chords belong to the frontend lanes …, not to this menu"* — so **no menu
   accelerator object is added, ever**, and T-023's doctrine is what makes the
   frontend route the ONLY route (there is no shell-side chord path to prefer
   instead of this grant).
7. The count texts across the tree — the pin list below.

**Does NOT change (the stays list):**
- **The capability floor stays exactly two** —
  `["core:default", "core:window:allow-set-fullscreen"]`; no capability
  entry, no ACL question, no change to `capability_is_core_default_only`. A
  message is not a capability: both variants ride the event channel the
  existing five already ride.
- **No new capability-shaped behavior:** no plugin, no core command, no
  frontend Tauri import beyond what D5 already allows (the event API the
  bridge already uses).
- **No dependency and no D-rule change:** D1–D7 stand as written; ipc-contract
  stays serde-only (D6); mdcore and watcher are untouched (D2/D3); nothing
  imports shell (D1).
- **Nothing crosses but the intent:** no path (C4), no history field
  (AC-039), no window flag (FR-032's refusal), no document content (C-003).
- **No mark, no timer, no record, no new number:** DS-021/DS-022 untouched;
  the six-command gate is unchanged (counts move inside command 4 — no
  seventh command).
- **Requirements' semantics are satisfied, not re-opened:** FR-031's history
  rules, FR-032's document-close ruling and its window-close refusal, FR-017's
  label rule, FR-034's truth floor — this grant writes no requirement text
  (the pinned negatives that must follow are flagged, not edited, below).
- **The menu routes:** unchanged and fenceless — they ship with or without
  this grant.

### The count reconciliation (disclosed, not smuggled)

O36's trail entry prices *"the five→six contract for 13"* — that is item
13's increment alone; in the same requirements round, FR-032 disclosed that
the round carries a **second** ask (*"TWO architecture asks … not one — both
pending, neither assumed"*). This round rules both asks, so the honest
endpoint of the grant is **seven**: sixth = item 13's, seventh = item 21's.
Two shapes could have reported six, and both are rejected on doctrine: one
bundled `key_intent`-style payload carrying both intents would hide the
second increment inside a field — and requirements' own rule says an intent
carried in a payload is *"the same count problem in a different shape — not a
way around it"* (FR-022(c), quoted in design); and granting only the priced
half while refusing the other would split one mechanism class by ledger
rather than by architecture (test (d)). Every count text in this document and
in the code moves **five → seven in one motion**, exactly as AR-1 moved four
→ five — the pin list below is that motion's work order for the other lanes.

### Design-row activation (T-078) and handoff

- **Row 13 is ACTIVATED.** T-078's AC1 carries it as *"the PENDING chord -
  mechanism ONLY conditional on T-079's grant"* — this grant is that
  condition satisfied: design may now write the mechanism (the bridge Alt+←
  arm emitting `"back"`, the shell dispatch arm re-running FR-031's history
  step, the `Back` label text), with the modifier spelling and the inert-state
  handling as its calls.
- **Row (21+23) gains its chord half — flagged to the design lane.** T-078's
  row list marked *only* 13 conditional (*"(21+23) close-to-empty mechanics
  (the re-present path)"*), because requirements' second ask was disclosed in
  the same round this ticket rules; with item 21 GRANTED, the Ctrl+W arm
  emitting `"close_document"` joins that row. `docs/design.md` is untouched by
  this ticket (disjoint lanes) — this paragraph is the flag, and design's
  own count texts (the ~35 sites reading *"five since AR-1's grant"* / *"the
  crate's 'no sixth message exists' claim"*), its Verifiability round-trip row
  and its W-rows follow at design's next touch, in AR-1's precedent.
- **Implementation picks the code half** from the amends list above (the crate
  doc line moves with it, as AR-1's did).

### Pin-flip list for the implementation lanes (grep over the tree this pass)

Code pins that state the count and flip **five → seven**:

| Site | What it pins today |
|---|---|
| `ipc-contract/src/lib.rs:1` , `:11-18` , `:26` | crate doc header *"the five messages crossing"*; *"The message set is closed at FIVE … the count is FIVE"* + the channel listing |
| `ipc-contract/src/lib.rs:234-235` | enum doc *"Closed set: five messages, no sixth message exists"* |
| `ipc-contract/src/lib.rs:345` , `:401-403` , `:415` , `:421` , `:531-532` | `ACCEPT_SAMPLES` (10), the Rust round-trip test name/loop/comments, the Node driver's `accepted: 10` assert |
| `ipc-contract/src/lib.rs:433-435` | the closed-set test's comment *"a sixth message would be a new variant"* (its ordinal follows the count: an eighth) |
| `src-tauri/src/pipeline.rs:180` , `:266` , `:455` , `:483` | *"five messages since AR-1's grant"* comments + the dispatch match that gains the two arms |
| `src-tauri/src/launch.rs:15` | *"five-message contract is untouched by construction"* (launch adds no message — the count word is stale) |
| `src-tauri/src/links.rs:28` | *"ipc-contract stays its five messages"* |
| `src-tauri/src/main.rs:149` , `:222` , `:800` , `:1058` , `:1879` , `:2246` / `:2267` | five-message count comments + `drop_arms_add_no_new_crossing_route`'s assertion message *"(contract stays FIVE)"* |
| `frontend/contract/messages.ts:1` , `:90-97` , `:266-274` | header *"the five crossing messages"*, the union + doc, the bare-string parse branch |
| `frontend/bridge/bridge.ts:88` | *"five messages since …"* |
| `frontend/render-surface/highlight.ts:13` | *"the five-message set …"* |

Pins that **do NOT flip** (stated so the impl lane does not "fix" them):
`capability_is_core_default_only` (main.rs config pin — capability floor,
still two); `src-tauri/src/state.rs` — no message-count pin exists there
(grep this pass: only `anchor_contract_pin`, DS-026's pagination contract);
`drop_arms_add_no_new_crossing_route`'s *assertion* (the drop arms still add
no route — only its message text names the count); the D1–D7 conformance
rows' mechanisms; every capability/drag-drop/fullscreen pin that counts
entries rather than messages.

**Requirements-side pins that flip — FLAG, not edited here.**
requirements.md is a closed stage *and* the concurrent T-080 lane's file
(git status this pass: `M docs/requirements.md` — not mine), so these are
named by id/content for the requirements lane, never touched: AC-039's
negatives (*"no frontend key arm claims Alt+←, the contract still carries
exactly five messages"* + the *NO chord text* label leg) and FR-031's PENDING
paragraph + oracle pin; AC-040's negatives (*"Ctrl+W's chord arm is ABSENT
until its architecture grant"* + *"no sixth message — the five-message pin
still holds"*) and FR-032's *"RECORDED HERE, NOT GRANTED … both pending,
neither assumed"* paragraph; O36's trail line (*"the five→six contract for
13 … Item 13's chord is recorded PENDING that architecture grant"*);
**AC-044**'s headless leg (*"the contract still at exactly five messages"*
— another five-count statement, this one in FR-036's round); the
six `five`-count statements in the **FR-016 / FR-019 / FR-020 / FR-021 /
FR-022 / FR-026** texts (fullscreen, layout, print, reload, links, About —
mapped in one pass this round: requirements.md grew during it, so ids, not
line numbers); and FR-034 / AC-042's
Keyboard-Shortcuts listing, which now includes both granted chords
(FR-034's truth floor: the dialog lists routes that ARE).

**Other-lane doc pins (flagged, not edited — disjoint lanes):** design.md's
~35 count sites + the conditional rows (T-078's lane, above);
system.md has **no** count doctrine to flip (grep this pass: its
*Shell ⇄ webview IPC* row lists message contents, no count — T-039's
none-found stands); this repository's `AGENTS.md` has no count claim (grep
this pass: 0 hits).

## Tab contract (O41 / FR-038) — AR-4 at T-095: the EIGHTH message, granted narrowly

FR-038 prices its strip-command ask for this document (*"PRICED here;
architecture grants … never granted in requirements"*) and system.md's rows
repeat the pointers. This round rules it in the AR-1/AR-3 form.

**The four tests, applied (tree read 2026-12-01):**

**(a) Existing carrier?** `ipc-contract/src/lib.rs` carries the SEVEN
AR-3 granted (render, refresh, block_error, write_clipboard, open_dialog,
back, close_document); `ShellState` holds ONE document + ONE `WatchHandle`
+ the session `history: Vec<PathBuf>` (state.rs read this pass). The asks
are a strip ACTIVATE and a strip CLOSE of an arbitrary tab. Neither
`refresh` (re-opens the current document — semantically opposite), nor
`back` / `close_document` (field-less: they act on the ACTIVE document by
construction — a background-tab close cannot name its tab without lying
about what it does), nor any shell→webview message (wrong direction) can
carry them; silently reusing `close_document` for a background close is
exactly the no-slip rule FR-031/FR-032 forbids by name. **No existing
carrier.**

**(b) AR-1's criteria:** (i) the truth lives shell-side - the tab set's
paths, watches, order and active index are the SHELL's state (C4's
no-path rule: the page never OWNS the set - true because it holds no path
of its own; since O42/AR-5 it DISPLAYS the tab paths as tooltip text
without owning or keying any of them); the
request must cross. (ii) Payloaded this time — the ask must name a tab;
C4's no-path rule survives by the ruling below (an opaque shell-assigned
ordinal, never a path, never content). No capability entry (the two-entry
floor stands), NO dependency in either tree (D1-D7 unchanged: no new edge
— `notify` already supplies per-path handles, D3 untouched), no gate
command (six-command gate untouched). (iii) the shell re-runs THE SAME
STATE the menu/chord routes already run (one implementation, every
route). (iv) cost: one contract variant + the crate doc's closed-set line
+ the TypeScript mirror + command 4's round-trip counts, applied by the
implementation ticket.

**(c) Cost accounting:** the two mirrors that always move together
(`ipc-contract/src/lib.rs`: the eighth variant, doc line, channel
listing, canonical samples; `frontend/contract/messages.ts`: union arm,
parse branch, header count) plus command 4's accept samples — and the
RENDER payload grows **inside its own message** (no count effect): the
tab list rides `render`, the way AR-2's view-state carry/apply already
did — the payload is the state-sync channel.

**(d) Convention value (T-071's axis):** every tabbed viewer acts on a
strip click immediately; refusing the crossing would either drop the
strip's close button (habit break — HAVE-TO class) or fake it page-side
while the shell keeps watching a closed file, failing FR-038(a)'s release
observable directly. Granted.

**VERDICT (AR-4, T-095): GRANT exactly one new frontend→shell message —
`TabAction`, wire `tab_action`** — tagged payload `{ action:
"activate" | "close", tab: <ordinal> }` (the wire string and the two
action names are contract, pinned here; the precise serde spelling is
design's). The count moves **SEVEN → EIGHT** in this round; no ninth is
asked, and none is granted. Three rulings travel with the grant:

1. **Render-payload growth (same message, not a new one):** `render`
   carries the TAB LIST — per entry: ordinal, display label, active flag,
   display state — beside the content it already carries; content crosses
   for the active tab and for any tab whose file changed (the page holds
   presented content per tab for the instant activation swap).
2. **The label ruling (no-path rule, precisely bounded):** the strip
   shows FILE NAMES, so display labels cross inside `render` - granted as
   names ONLY (no directory component, no full path, never a
   path-shaped string), and `tab_action` names tabs by ORDINAL only.
   The no-path rule's letter is untouched; its bound is stated here so
   no later round widens it silently. A path in a `tab_action` payload =
   contract violation, caught by the field/round-trip pins.
   *Amended by AR-5 (O42) - quoted old -> new:* "Granted as names ONLY
   (no directory component, no full path, never a path-shaped string)" -
   the RENDER tab list now also carries each tab's full path as ONE
   display string (the tooltip field granted in the Tab-path section
   below); every OTHER clause of this ruling keeps its exact force:
   `tab_action` stays ORDINAL-only, no second payload grows a path, and
   the page never stores or keys one - a path in `tab_action`, in
   history, or in any storage record remains a contract violation, caught
   by the field/round-trip pins.
3. **Ownership split:** the SHELL owns the tab set (paths, watches,
   order, active index, session history — `ShellState`'s extension); the
   WEBVIEW owns presentation (strip DOM, per-tab content holding, the
   instant swap); activation INFORMS the shell (FR-027's title, close
   semantics — and a tab CLICK pushes no history: only opens and
   link-follows do, per FR-031/FR-038(a)); a strip close re-runs THE SAME
   close step `close_document` and File → Close run (one implementation,
   three routes), scoped by the named ordinal.

**Unchanged by this round (amends/stays ledger):** D1-D7 unchanged —
nothing new to list; mdcore untouched (C1 renders one document and never
knew); the capability set stays exactly `["core:default",
"core:window:allow-set-fullscreen"]`; the six-command gate unchanged
(counts move INSIDE command 4 — no seventh command); Q-003/C-003
unchanged; the parallel-windows line stands (answered at requirements by
FR-038 — one window). The crate-doc pin quoted above as *"no eighth
message exists"* is superseded by this grant — quoted old → new here so
the implementation ticket flips it in one motion, exactly as AR-3's
*"no eighth"* flip was this document's to write. Every CURRENT-state
"seven" pin in this document moves to EIGHT in this pass; the dated
five→seven records above stay as records. Other-lane pins: design.md's
count sites become the DESIGN round's own work (its ticket, basis this
one); `AGENTS.md`'s dated seven-message pointer needs its dated update at
the milestone — flagged, NOT edited here (this round touches
docs/architecture.md only).

## Tab-path grant (O42 / FR-039) - AR-5 at T-105: the tooltip display field, bounded

FR-039 prices its crossing question for this document ("WHICH payload field
carries the path... are ARCHITECTURE's grant"), requirements has scoped the
exception (its FR-033 boundary and AC-041 pin now read bounded, cited to
FR-039), and system's IPC row awaits this ruling. The ask: carry each tab's
FULL PATH to the page so the strip's hover tooltip can show it.

**The four tests, applied (tree read 2026-12-01):**

**(a) Existing carrier?** The tab list already crosses inside `render`
(AR-4 ruling 1: `TabInfo { tab, label, active }`), the strip is page DOM
(a shell-owned tooltip surface is impossible without inventing native
hover machinery the framework does not offer - ruled out, not dodged),
and a NEW MESSAGE would answer a display question with a protocol event.
**Carrier: EXTEND `TabInfo` with ONE path display field** - inside the
granted payload growth, no ninth message, `tab_action` untouched.

**(b) AR-1's criteria:** (i) the truth lives shell-side - the field is
DERIVED from `TabEntry.path` at the presentation seam (shell-owned,
written once per delivery, never read back); (ii) requirements FR-033 /
AC-041 grant the SCOPE ("the tab-tooltip display field is the ONE payload
exception"), this grant fixes the SHAPE: an optional string field on
`TabInfo`, present on state deliveries with the list, a non-string fails
closed on the mirror; no capability entry (two-entry floor stands), NO
dependency (D1-D7 unchanged), gate counts move inside command 4 (sample
deltas only); (iii) the shell re-derives display from its own state -
no new runtime read; (iv) cost: one field + doc/sample/mirror/test-text
moves.

**(c) Cost accounting:** `ipc-contract` (TabInfo field + the canonical
tabs sample + the shape reject's expectations), `frontend/contract/
messages.ts` (string check, fails closed), `state.rs::tab_infos` (fills
the field), `render-surface` (the `title` attribute on the strip entry),
round-trip counts (+1 amended/added accept; rejects unchanged in kind -
BAD_TABS still fails on missing fields).

**(d) Convention value (T-071's axis):** every tabbed viewer tooltips the
tab's origin on hover (browsers show the full path for local files); the
habit is a HAVE-TO, and refusing it means shipping a strip that hides
where a document lives.

**VERDICT (AR-5, T-105): GRANT - `TabInfo` gains a path display field
(wire name `path`), a plain string carrying `TabEntry.path` as the OS
presents it.** The message count does NOT move (still EIGHT - this is
field growth on the granted `render`, exactly AR-4 ruling 1's channel).
**THE GUARDS, contract-grade:** (1) DISPLAY-ONLY - the page never stores,
never keys, never posts the value (FR-025's reading-position rule and the
path-keyed-store refusal stand byte-for-byte; a storage record containing
it = contract violation); (2) it rides ONLY the render tab list -
`tab_action`, history, the settings record, the window title's rule and
every other payload stay pathless (AR-4 ruling 2's force, restated
above); (3) the field is optional on the wire (absent = no tooltip text,
never an error); (4) the shell derives it from its own tab state and
never consumes it back. Conformance: the round-trip sample carries it,
the mirror rejects a non-string, and the requirements-side greps
(AC-047's headless leg) pin the bounded boundary text.

**Unchanged by this round:** D1-D7 edges, the capability set, the
six-command gate (counts move INSIDE command 4 - no seventh command),
mdcore, Q-003/C-003. Current-state "no path" claims in this document are
dispositioned by the two amendments above (ruling 2 and test (b)'s
ownership clause); the grant-era records for the field-less asks
(`open_dialog`, `back`, `close_document`, the drag-drop intake) are
untouched - those messages genuinely stay pathless. Other-lane pins:
design.md's mechanism row and its census line move with the design child
minted below; requirements' bounded pair (FR-033/AC-041) already names
this grant as its shape home.

## O43 disposition (FR-040's File → Exit) - no grant needed, affirmed (T-115)

FR-040 (requirements, T-112) adds **File → Exit** — and this document has
NOTHING to grant: the entry is a shell-side menu arm (the C3 pattern every
File route already follows — About/Properties/Print/Reload are shell arms
without crossings), its trigger is process exit (P1's named responsibility
since the first architecture pass), and it crosses NOTHING. Dispositions,
each stated: (1) the message set: AFFIRMED **EIGHT, zero movement** (an
exit asks no crossing — grep this pass: no ninth anywhere, and the
closed-set pins hold); (2) capability floor: AFFIRMED two entries (a menu
item and an exit call are not capabilities); (3) dependencies/D1-D7:
AFFIRMED unchanged (`app.exit` is framework surface inside the shell's own
edge); (4) the gate: AFFIRMED six commands (the arm rides command 2/4's
coverage like every menu arm); (5) mdcore: untouched. The AR-3-era
OS-chrome sentence (quoted and bounded above) is this round's only
amendment; requirements' bounded pair (FR-032 rationale / FR-040) already
names the two-affordance split. Design's child picks the exact call and
the menu placement; the implementation child adds the leaf, the arm and
the pin updates.

## Images + security grant (O44 / FR-041 + FR-042) - AR-6 at T-127, G2
amended by AR-6a (T-133): the document-scoped asset route and the
user-gated remote-image carrier

FR-041/FR-042 (requirements, T-123) price TWO crossings for this document:
the document-scoped read-only asset route (local images), and the
remote-image carrier behind the security setting (granted as a
shell-mediated fetcher; AMENDED BY AR-6a to the OS webview's own network
stack - no crate). System's
dispositions (T-125/T-124, quoted in its ledger) name the Network row as
CONDITIONAL and hand the dependency decision here. Ruled in the
AR-1/AR-4/AR-5 pattern.

**G1 - THE LOCAL ASSET ROUTE (FR-041). GRANTED: a shell-owned read-only
protocol route** serving files resolved against the OPEN document's
directory only. The four tests: (a) carrier - the page cannot read the
document's directory itself (its origin is the app's; the no-path rule
keeps it that way), so the bytes must come from the shell; a contract
message per image is a protocol event for a display question - the
framework's custom-protocol surface is the designed carrier (no new
message: EIGHT stands); (b) AR-1 criteria - the bytes live shell-side
(the shell holds the document), the page requests by NAME relative to the
open document and never learns where that is (the no-path rule, AR-5's
bound, holds byte-for-byte); traversal outside the document tree fails
closed; no capability entry (the route is framework protocol surface, not
a `dialog:*`-class permission); NO dependency (the framework provides the
protocol API - D1 unchanged); no gate command; (iii) one implementation,
serving local images (remote bytes never touch it - AR-6a); (iv) cost: the protocol handler + the payload src rewrite +
tests. Guards: READ-ONLY (nothing is written, C-003), size-capped,
document-tree-scoped, fail-closed on traversal, and the route serves only
while its document is open.

**G2 - THE REMOTE CARRIER (FR-042, when the security setting is
DISABLED) - AMENDED BY AR-6a (T-133). GRANTED: remote image content
loads through the OS webview's own network stack when the user allows
it** - never a page-side fetch API, never a shell HTTP crate.
The four tests: (a) no existing carrier (the runtime declares no network;
the page's origin is offline; a page-side fetch would put raw network in
the least auditable place); (b) criteria - the enforcement is page-side
(the trusted page strips remote srcs BEFORE they can load - the delivery
default, secure by default), user-gated by the persisted setting
(FR-042: disabling it lets the OS WEBVIEW's own network stack fetch the
image - images are data, no script can run), no capability, **NO new
dependency: the ureq-class crate is REFUSED on the gate's own ground
(the rustls stack drags ring/OpenSSL-class licenses off the approved
mirror; the native-tls alternative breaks the portable Linux/macOS
story) - the carrier is the OS webview's own network stack, and the
manifest grows by NO edge**; no gate command;
(iii) one enforcement path for both classes (strip-while-blocked,
native-when-allowed);
(iv) cost: the route + the src rewrite + the setting's storage/UX +
tests. *(This (b) IS the amended text - AR-6a (T-133, ruled at the
design round's request) rewrote it in place; AR-6's original
shell-fetcher wording survives as quoted records in design.md's DS-034
(b) and in the GUARDS block below.)*
*GUARDS - superseded with the fetcher by AR-6a (quoted record of the
original operationalization):* **images only** (the response's
content-type must be `image/*` - anything else is dropped and logged);
**SIZE-CAPPED** (a hard byte cap; larger responses are dropped and
logged); **redirects constrained to http(s)** (a redirect to `file:` or
any non-http scheme fails closed); **no credentials, cookies or headers
of ours sent; fetched on demand, held in MEMORY for the session, never
disk-cached; blocked-by-default means the fetcher is never invoked while
the setting is enabled.** *The AR-6a guards: while blocked, NO request
exists to cap or redirect - the strip IS the enforcement; when allowed,
the fetch is the OS webview's own (its TLS, its sandbox - images are
data), and the app adds no fetcher, no cache and no headers of its own.*

**(3) The sixth kind + (4) the origin posture (amended by AR-6a).** The
settings record gains the remote-content choice (persisted, default
BLOCKED - the storage note is system's, the key is design's). The page's
origin stays strict: it issues no fetch API call ever - while BLOCKED
(the delivery default) the trusted page strips the remote src BEFORE any
request can exist; when the user allows, a remote img keeps its NATIVE
https src and the OS webview fetches it (script can never run - images
are data, never code).

**Unchanged:** the message count (EIGHT - the route and the setting are
not messages; no ninth anywhere), the capability floor (two), D1-D7
(AR-6a named NO dependency edge - the manifest grows by nothing), mdcore,
the six-command gate (counts moved INSIDE command 4 as the route/rewrite
tests landed), Q-003 re-disposed at requirements (rendering itself stays
offline).

## The Mermaid file formats (O49 / FR-046) - AR-9: NO GRANT NEEDED, AFFIRMED

`.mmd`/`.mermaid` open directly (the ecosystem convention: "File
extensions: .mmd or .mermaid; MIME type: text/vnd.mermaid"). Nothing
crosses: the accepted set (the drop gate + the dialog filter) is
internal shell surface, the association stays build-plane material (the
runtime boundary holds - the app registers nothing), and mdcore gains
ONE pure entry (`render_mermaid_document`: the file's content IS one
diagram - a str->str wrap over the existing pipeline, D2 unchanged:
pulldown + std only). The message count, the capability floor, the gate
commands and every D-rule stand; the no-path rule is untouched (a
diagram file carries no path semantics beyond the open). D1's manifest
edge set unchanged.

## Link affordances + the anchor-routing fix (O45 / O46 / the FR-022 defect) - AR-7 at T-136: the marker channel widens; no new crossing

FR-043/FR-044 + the defect disposition price their crossings here; ruled
in the AR-1/AR-4/AR-5 pattern.

**O45 - THE LINK TOOLTIP (FR-043). NO GRANT NEEDED, AFFIRMED.** The
popup is page-local display of text the page already holds: the payload
carries the author's link target verbatim (mdcore emits the `href`; for
marked links the raw target is recoverable from the marker itself), the
page sets the native `title` affordance at present. No message, no
capability, no shell involvement, nothing stored (C-003). The no-path
bound (AR-5's) holds byte-for-byte: the popup shows the target AS
WRITTEN - never an absolute path, because the page never learns one.
Author-title precedence is design's pick (FR-043).

**O46 - THE LINK CONTEXT MENU + THE NEW-TAB CROSSING (FR-044). GRANTED:
the marker channel (DS-015/W13) gains a second form** - the menu itself
is no crossing at all, the ask is. The four tests: (a) carrier - the
context-menu activation is a page event the shell cannot see (no
navigation is attempted), so the page must ASK; the established
shell-navigation carrier IS the marker channel (W13 step 3's
`on_navigation` decision table), and a second marker form
`/__mv_open_tab/?h=<encoded>` reuses it whole - no message, no
capability, **the count stands at EIGHT** (protocol surface, the
mv-asset class); (b) criteria - the form carries only the raw href
(document text the page already holds; the no-path bound holds - the
shell resolves against the held document's directory exactly as the
in-tab form does), the shell enters `run_open` (FR-002's dedupe clause:
an already-open target activates its tab - never a duplicate), and the
page-side menu replaces the webview engine's menu over the rendered
document (the engine's link items act outside the viewer model - the
owner reported them dead - and its page items are removed by the owner's
word); no gate command; (iii) one interception branch; (iv) cost: the
menu + the marker form + the branch + tests.

**THE FR-022 DEFECT FIX (AC-053). GRANTED: the marker's `h` value may
carry a fragment.** The route splits the decoded href at the first `#` -
the path part resolves exactly as before; the fragment half crosses to
the page as **an optional `anchor` field on `DocumentPayload`**
(`serde(default)` + absent-skip: the O42 `path`-sibling pattern) - an
ENVELOPE WIDENING, not a message: **the count stands at EIGHT**, and the
round-trip census stands at **24/12/14** (the anchor rides an existing
document-payload accept sample; absent = no jump, never an error). The
page lands on the heading id with its own paginator-aware jump (the
TOC's scroll machinery - no new UI); a missing id is one log line.
Same-page `#fragment` links need nothing (the webview scrolls them
internally; no event is delivered - re-verified live, 2026-12-13); the
shell's Cancel row for fragments stays as the belt.

**Unchanged:** D1-D7 (no manifest edge), the capability floor (two),
mdcore (the marker form and the split live in the shell's links module
and the page - the payload html is untouched), the six-command gate
(counts move INSIDE commands 2/4 as the units and pins land), Q-003
(rendering stays offline - a tooltip fetches nothing, a context menu
fetches nothing, an anchor jump fetches nothing).

## Navigation history (O47 / FR-045) - AR-8: the NINTH message (Forward), the per-tab state widening, the TabInfo depth fields

FR-045 prices its crossings here; ruled in the AR-1/AR-3/AR-4 pattern.

**GRANTED: `WebviewToShell::Forward` joins as the NINTH message.** The
four tests: (a) carrier - the bridge's chord route exists (Back's,
AR-3's `Alt+ArrowLeft` precedent) and the page-side button route rides
DS-007's CustomEvent family; (b) criteria - field-less, the Back sibling
verbatim (`"forward"`, a bare string on the wire); no path and no
history entry crosses (the stacks are shell memory per tab; the no-path
rule holds by construction); no capability entry; **the count stands at
NINE since AR-8 (O47)** - the dated chain runs five (AR-1, T-039) /
seven (AR-3, T-079) / eight (AR-4, T-095) / **nine (AR-8, O47)**; the
round-trip census moves to **25/12/14** (the Forward accept sample
joins); no gate command; (iii) one dispatch arm, one chord, one menu
entry, two buttons - one primitive, the close_document family's route
count; (iv) cost: the variant + the chord + the menu row + the buttons +
the state stacks + units.

**The TabInfo widening:** `back`/`forward` depths join as REQUIRED u32
fields (fields, not messages - the visible buttons' enablement is the
PAGE's data; the native menu's enablement stays shell-side exactly as
today). **The state widening:** the history leaves the shell singleton -
each `TabEntry` carries its own back/forward stacks (session-only
memory, never persisted, never crossing; the storage posture is
untouched). **Unchanged:** D1-D7 (no manifest edge), the capability
floor (two), mdcore, the six-command gate (counts move INSIDE commands
2/4), Q-003 (navigation history is bookkeeping - nothing is fetched).

## Modularity as purpose (O50 / C-007) - the give-back map

The owner's directive (2026-12-20): "our architecture should be modular.
that we can give things back to the community." The D-rules already
enforce the separations that make this possible - **C-007 records them
as a product goal, not hygiene**. The give-back map (which module is
publishable as what):

| Module (component) | Publishable as | What makes it extractable |
|---|---|---|
| **mdcore** (C1, the render core) | a crates.io crate: markdown + math + mermaid-marking in, self-contained HTML out | D2: pulldown-cmark + std ONLY - no Tauri, no filesystem, no path knowledge |
| **ipc-contract** (C4, the wire types) | a tiny serde-types crate | D6: types only, serde only, no behavior |
| **watcher** (C2) | a debounced file-watch crate | its own crate already; one dependency class (notify) |
| **the offline asset bundler** (`tools/build-frontend.mjs`) | an npm package: ship mermaid + KaTeX + highlight.js fully OFFLINE in any app | standalone Node script; no project coupling |
| **the verification gate** (`tools/verify.mjs`) | an npm package: the six-command counted-zero gate | standalone driver + config files |
| **the fixtures/corpus** (`tools/gen-fixtures.mjs`, `mv-corpus`) | shared test corpora | plain generators + markdown files |

**The guardrail (C-008's companion):** future work SHALL NOT blur these
boundaries - no framework imports into mdcore, no path knowledge in
ipc-contract, no behavior in the contract crate. The community-give-back
research round's ADD list is judged against this map: a feature that
lands INSIDE an extractable module strengthens the give-back; a feature
that couples them weakens it.

## Conformance: how the boundary rules are checked (AC4)

The dependency rules above are worth only what verifies them. Per rule, the
mechanism — and honestly, which part stays review-enforced:

| Rule | Mechanism | Where it runs |
|---|---|---|
| **D2 — mdcore has no Tauri (or filesystem/dialog) dependency** | **Two halves, two mechanisms.** *Tauri half — Cargo-enforced:* mdcore's `Cargo.toml` declares only pulldown-cmark and std; an undeclared `use tauri…` or dialog API (the `tauri`/`rfd` crate APIs) fails to compile **[known: Rust resolution]**, while a *declared* crate of that class passes compile and is caught by the manifest read. The declared-dependency list itself is small and read during review — a manifest-lint *step* beyond the six commands would be new scope, so the manifest check is review-enforced on purpose. *Filesystem half — review/test-enforced:* `std::fs` needs no manifest entry, so **no command ever fails** on filesystem use in mdcore — that absolute is scoped to std alone; what covers this half is the review source read of mdcore (the boundary the test stages verify against this document), backed by command 4 exercising mdcore purely through `&str` inputs. Dialog APIs are **not** part of that exception: they are `tauri`/`rfd` crate APIs and fold into the Tauri half (declared → manifest review; undeclared → compile failure on commands 3/4). | commands 3 and 4 (Tauri half, dialog APIs included); review + test stages (filesystem half, std only) |
| **D1 - nothing imports shell; shell is the only Tauri importer (Rust side)** | Cargo-enforced: shell is a binary crate, not importable; Tauri APIs, **serde_json** (the shell's event-payload listener - D1's declared edge, named here per T-008's review follow-up) **and all three declared plugins** (`tauri-plugin-dialog`, `tauri-plugin-single-instance`, `tauri-plugin-clipboard-manager` - O8's copy decision) appear only in its manifest - same manifest-review as above: a declared entry is read at review, an undeclared `use` (tauri, serde_json, or any of the three plugin crates) fails resolution on commands 3/4 **[known: Rust resolution]** (rfd is named nowhere in this row: it is not a shell dependency at all - the dialog rides `tauri-plugin-dialog`). Command 6 separately checks this manifest's supply chain (licenses/bans/sources) as part of the Rust set - see the six-command map and the Licensing section. | commands 3, 4; review (manifest); command 6 (supply chain as a set) |
| **D3 — watcher depends on notify-class + std only; no mdcore, no Tauri** | **Split, like D2.** *Tauri half — Cargo-enforced:* an undeclared `use tauri…` in the watcher crate fails to compile **[known: Rust resolution]**. *The rest — no `mdcore` entry, no other crate — review-enforced:* an added manifest entry compiles, so **no command enforces this per-component list** — command 6 could still fail *incidentally* on such an added dep (a git source, a non-allow-listed license or a duplicate version trips cargo-deny's sources/licenses/bans checks), but it never checks "notify + std only"; std needs no entry at all, and the watcher's manifest and source are read at review. | commands 3, 4 (Tauri half); review (manifest/source; command 6 incidental only, never this list) |
| **D4/D5 — frontend: no Tauri import outside bridge; bridge is sole importer** | **ESLint-enforced:** the flat config carries `no-restricted-imports` rules blocking `@tauri-apps/*` for every path except `bridge/` (and the bridge's own surface rules). This is configuration *of gate command 5*, exactly like the existing declared path scopes — not a seventh command. Unchanged by O8: the clipboard plugin's JS package is never imported anywhere (the plugin is reached Rust-side through the `write-clipboard` message), so the rule still covers every frontend Tauri import. | command 5 |
| **D6 — ipc-contract depends on serde only; no behavior on either side** | **Review-enforced.** Adding a dependency to the contract crate compiles, so **no command checks the serde-only claim** — command 6 may fail *incidentally* on such an added dep (git source, non-allow-listed license, duplicate version), but it never enforces a per-component crate list; "no business logic" is a design property that no lint in the six commands asserts. The nearest command check is the C4 round-trip below — it fails on *type drift*, not on added behavior. The contract crate's manifest and source are read at review. | review (command 4 covers drift only, not this rule; command 6 incidental only) |
| **D7 — bundle-config and gate-tooling live on the build plane, never imported by runtime code** | **Review-enforced.** These are configuration and scripts, not linkable modules; nothing in the six commands watches who reads or writes them (ESLint restricts only `@tauri-apps/*`, per D4/D5), so no command fails on a violation. The separation is a design property — held by review, and structurally supported by keeping runtime code out of the build plane's directories. | review |
| **C4 — ipc-contract stays one contract** | Round-trip unit test: the same sample payloads deserialize on the Rust side and parse against the TypeScript mirror; drift fails the test. The set it pins is **all eight messages** (render, refresh, block-error, write-clipboard, open_dialog, back, close_document, tab_action) since AR-4's grant (T-095); **all seven** (render, refresh, block-error, write-clipboard, open_dialog, back, close_document) since AR-3's grant (T-079); **all five** (render, refresh, block-error, write-clipboard, open_dialog) from AR-1's grant (T-039) until it; **all four** (render, refresh, block-error, write-clipboard) from O8 until AR-1's grant. | command 4 |
| **C1/C2/C3 behavior (parse containment, debounce, argv intake, open pipeline)** | Component test split: mdcore owns the bulk (fixture-level units for FR-001…FR-007 at the parse level), watcher owns debounce-timing units, shell owns argv/open-path/drop-intake units (the FR-015 filter rule rides the same headless lane) — all headless Rust inside command 4. | command 4 |
| **C5/C6 webview behavior (badges, replacement, presentation — and since O8: find, skins, copy controls)** | Honest limit: the six-command gate has no JavaScript unit-test runner — the frontend fast lane is lint (command 5) plus this architecture's *thin-webview* rule; behavior over real fixtures (mermaid/math badges, replacement, and the FR-012/FR-013/FR-014 behaviors behind AC-017…AC-019) is exercised by the fixture-driven packaging and performance gates and the test stages. Keeping logic in Rust (QA-003) is what keeps this gap small. | commands 5, packaging gate, test stages |

**Storage and external interfaces:** persistence is exactly FR-025's view
settings and nothing else — skin and layout in the view-settings record (JSON
written by `settings.rs` `write_record` into the app config dir's
`view-settings.json`) plus the webview's own `zoom` key, consistent with
system.md's narrowed SW-007; read-only file access to documents, no network
capability — both unchanged from system.md. Two O8
facts this document pins, on top of system.md's own round (which added the
*System clipboard* row and left its mechanism to this stage): the clipboard
output is **write-only, plugin-mediated, and never read**, and the
shell ⇄ webview IPC row's crossing set becomes **seven** messages (render,
refresh, block-error, write-clipboard, open_dialog, back, close_document —
four until AR-1's grant
at T-039, five until AR-3's at T-079) — design's amendment round follows.
And system's *Drag-and-drop onto the view* row (added by its
stale-verification round) has its answer here: **shell-side native drag-drop
events, no crossing message** (drag-drop section above — the set is seven
with AR-3's grant, T-079) — the same
deferred-to-here pattern as the clipboard row, its deferral clause retiring
on system's next touch of the row. The rest of system.md's table stands as
written (argv in, dialog in, file read, OS registration out); the
registration scripts named above are build-plane tooling for mechanisms
system.md already declared (the HKCU fallback), not runtime features.

## Licensing surface (C-005 / O9) — how this round lands on the gate

1. **The copy decision's Rust dependency sits on the approved free/open list,
   and command 6 enforces it by construction.** `tauri-plugin-clipboard-manager`
   is `Apache-2.0 OR MIT`, and its clipboard backend `arboard` is
   `MIT OR Apache-2.0` **[known: docs.rs crate pages for both, read during
   this pass]** - both alternatives sit on system.md's recorded sixteen-id
   approved list (the scaffolded `deny.toml` in the working tree carried the
   original eleven until T-005's gate-gap sync - bringing it to the fourteen
   was that scaffold file's own change, routed to T-005's post-verdict AC and
   landed there; the deny.toml in the tree now carries the same sixteen
   (BSL-1.0 admitted by T-011, BlueOak-1.0.0 by T-006's advisory round),
   mirroring the list the gate section still owns; that same sixteen is
   what the gate section's `deny.toml` `[licenses] allow` and the driver's
   npm inventory now hold - inventory code from the same T-005 round, id set
   grown in lockstep, all three mirrors read at this pass). Enforcement is **gate command 6,
   `cargo deny check licenses bans sources`**: the plugin and its transitives
   enter `Cargo.lock` like every other Rust dependency, and command 6 checks
   them as part of the tree it checks as a set — no new command. System.md's
   own inventory anticipated exactly this row (*"tauri-plugin-clipboard-manager-
   class plugin if architecture picks one … the gate checks the complete
   trees as sets … gate command 6"*), so nothing there changes either.
   **Conformance rows that change, truthfully:** the **D1 manifest-review
   row** (now names the plugin: declared → review, undeclared → commands 3/4)
   and **command 6's cell in the six-command map** (enumeration now includes
   the plugin and its transitives, and names O9's license list as its
   policy). No new row, no seventh command.
2. **The npm/JS license surface is system's decision, cited not guessed -
   decision-shape at authoring time, when the inventory was still not code
   (system.md re-read at its completed rework this pass):** command 6
   **includes an npm license inventory inside that same driver step -
   explicitly "no seventh command", counted the same way as any tool
   diagnostic (a tree entry with a missing, unparseable or off-list license =
   one counted error)**, holding the **same sixteen SPDX ids** as the
   approved list over the resolved `package-lock.json` tree (system.md,
   gate section + SW-008/SW-012). **Implementation status: landed in T-005's
   gate-gap round** - it now sits in the scaffold's gate driver
   (`tools/verify.mjs`) as step 6's built-in half, so the driver runs the
   cargo-deny check and this inventory together. Architecture adds nothing
   to it: O8's frontend code (find, skins, copy controls) introduces **no npm
   dependency**, so the inventory's scope is unchanged by this round.
3. **No other component enters the build under O9.** The repo-owned
   association/packaging files — the `registration/register.ps1` /
   `unregister.ps1` PowerShell pair carrying the bare-executable path (read
   on disk for this check; they landed with implementation part 1's scaffold
   ticket T-005, now done, which stays their owner — so the TO-BE-CREATED
   markers that named them above now read "exists", per the repository-state
   note; only part-2 items would keep a pending marker, and none of the four
   markers was part-2 scope) — are **plain scripts authored in this
   repository: no vendored third-party code, no bundled binaries, no
   downloads**. They are shell scripts; nothing O9 governs enters through
   them, so they add zero license rows. *(Superseded record — the pre-O32 O9/NSIS history below, kept verbatim: post-O32 the NSIS toolchain is never invoked and the pin it discusses is removed with the installer (T-067) — the current status follows at this record's end.)* The NSIS toolchain `tauri build`
   invokes on Windows (AD-002) is build-time infrastructure like cargo/npm,
   outside both inventoried trees; for the record it is open source, and its
   compression modules are licensed per module **[known: nsis-dev/NSIS
   `COPYING`, read this pass]**: the zlib module is zlib/libpng-licensed
   (SPDX `Zlib`, on the approved sixteen), while *"The LZMA compression
   module for NSIS is licensed under the Common Public License version 1.0"*
   (CPL-1.0, **off** that list - the same `COPYING` grants a linking
   exception, but that keeps *our* code out of CPL without re-licensing the
   module files that ship). **The shipped default is LZMA, not zlib:**
   `NsisCompression` derives `Default` with `#[default]` on `Lzma` - the
   attribute decides, not variant order **[known: tauri-utils `config.rs`,
   read this pass]** - and the bundler template says it outright: the
   comment *"Set the compression algorithm. We default to LZMA."* sitting
   over `SetCompressor /SOLID "{{compression}}"`
   **[known: tauri-bundler `installer.nsi`, both read this pass]**; the
   scaffold's `tauri.conf.json` carried no `nsis.compression` key when this
   decision was taken; implementation part 2b has since **applied the pin**
   (`bundle.windows.nsis.compression: "zlib"`, 2f7aaa5), so the installer
   delivered today embeds the zlib module, not the CPL-1.0 LZMA one.
   **Compliance decision (O9): pin `bundle.windows.nsis.compression` to
   `zlib`.** *Handoff:* architecture decided here; the config change itself
   was the IMPLEMENTATION stage's to apply in `tauri.conf.json` (the pin
   appears in no T-005 AC; T-005's gate-gap round leaves `tauri.conf.json`
   alone) - **fulfilled by implementation part 2b (2f7aaa5)**.
   **Status this pass: the pin has LANDED** —
   checked on disk this pass: `tauri.conf.json` reads
   `"compression": "zlib"` under `bundle.windows.nsis` - the key added by
   2f7aaa5 together with the fail-on-flip command-4 config-pin test
   `nsis_compression_is_pinned_to_zlib_and_associations_stay_intact` - so the
   handoff above is fulfilled and no implementation ticket still owes it.
   Under the pin the shipped compression module is the zlib one,
   `Zlib` - already one of the approved sixteen: **zero new licenses, the
   approved list unchanged**. The rejected alternative - keep the LZMA
   default and add CPL-1.0 as an approved-license policy row - would edit
   the list system owns while its rework is landing the sixteen-id list
   now, and put a copyleft license into the deliverable, all to buy
   compression ratio; CPL-1.0 *is* OSI-approved **[known: opensource.org
   `licenses/CPL-1.0`, read this pass]** and sits in the weak-copyleft
   class system's MPL-2.0 row already admits - still rejected for those two
   costs. Cost of the accepted pin: deflate compresses less well than
   LZMA/SOLID, so the installer is slightly larger **[estimate]**. FR-010
   is untouched under either choice - **trivially true**: the association
   emission (`{{#each file_associations}}` inserting `APP_ASSOCIATE`) sits
   in a different part of the template than the
   `!if "{{compression}}"` / `SetCompressor` branch **[known:
   tauri-bundler `installer.nsi`, read this pass]** - the compressor only
   decides how payload bytes are stored, so `fileAssociations` emit
   regardless. Never a silent config flip: this pin is the recorded O9
   decision, and a config diff either way is a review-visible policy
   change.
   **O32 status (current):** no installer is built, so the NSIS toolchain is
   never invoked and every live claim the record above carried is gone —
   T-067 removes the `bundle.windows.nsis.compression` pin together with
   `nsis-hooks.nsh` and command-4's
   `nsis_compression_is_pinned_to_zlib_and_associations_stay_intact` (the
   pin's subject keys die with the bundler — T-064's trail note), O9's
   concern (the CPL-1.0 LZMA module in the shipped set) evaporates with the
   installer, and O9's gate itself is unchanged — it still guards both
   trees.

4. **Consistency with the table and the six-command map:** the map still has
   exactly six commands (system.md says the same from its side — *no seventh
   command*), the conformance table's rows were updated rather than
   supplemented, and O8/O9 introduce no lint target, capability entry or
   interface beyond what the map and table now name.

## Architecture decisions (AD index)

- **AD-001** Layered structure with mdcore as a headless core — keeps the
  load-bearing logic testable inside the gate and Tauri at the edges — cost:
  a little ceremony (contract mirror) at the IPC boundary.
- **AD-002 — superseded by O32 (no installer):** Windows ships the portable
  `MarkdownViewer.exe` only; the FR-010 association is the standalone
  owner-run script pair (`registration/register.ps1` / `unregister.ps1`);
  cost: none of the installer machinery exists — and none was asked for
  (O32: the executables are sufficient; Q-005 closed NOT NEEDED).
  *(Pre-O32 decision, kept as the record: "Windows ships the **NSIS**
  installer only — emits the FR-010 registry verbs with user-scope
  registration and built-in uninstall cleanup (the bundler's
  `APP_UNASSOCIATE` plus T-019's repo-owned uninstall hook for the
  association's side keys), no admin/VBScript prerequisites; MSI not built —
  cost: no enterprise/GP deployment story (never requested; Q-005's deferral
  list stands)." — the hook and config keys behind it leave with T-067's
  cut.)*
- **AD-003** Single-instance launch; a second Open replaces the current view —
  one documented open pipeline, bounded process-tree memory; cost: no
  side-by-side documents (new requirement if ever wanted).
- **AD-004** All decision logic in Rust; webview thin — headless testing and
  startup both improve; cost: webview behavior leans on fixture-stage
  verification rather than a JS unit suite.
- **AD-005** The FR-008 build matrix's pinned Linux distribution (system.md's
  carried item: "architecture decides which") is **Ubuntu 24.04 LTS x86_64**
  — current LTS, ships WebKitGTK 4.1 within Q-001's floors, representative
  of the target class; other distros within the floors are supported but not
  gate-pinned.
- **AD-006** Copy (FR-013) goes through `tauri-plugin-clipboard-manager`,
  shell-side, with selection copy left to the engine's native copy — one
  uniform mechanism that holds on all three OSes from one build (webview
  Clipboard API rejected on cross-platform grounds: secure-context and
  image/png reality on WebKitGTK/WKWebView); cost: one Rust dependency
  (D1 manifest + command 6) and the contract's fourth message
  (`write-clipboard`).
- **AD-007** Search (FR-012) and skins (FR-014) stay inside render-surface —
  DOM find with system.md's three-part index mandate; CSS custom properties
  + `prefers-color-scheme` — no contract message, no capability growth
  (`core:default` at decision time; AD-008's entry is the only growth
  since); cost: the native OS title bar only follows the
  platform preference unless design chooses a webview-drawn chrome (its
  watch item, together with diagram legibility over the dark surface).
- **AD-008** Fullscreen (FR-016) is one core window command from the bridge -
  `set_fullscreen`, entered and exited by the same chord - with exactly one
  capability entry (`core:window:allow-set-fullscreen`, authorized by FR-016
  itself): no crossing message (the contract stayed FOUR at this round — five
  since AR-1's grant, T-039, seven since AR-3's, T-079), no new component, no
  new Rust dependency; cost:
  the capability floor grows by that one entry and the capability config-pin
  test's expected set grows with it (design + implementation handoff,
  fullscreen section above).
- **AD-009** Drag-and-drop (FR-015) uses Tauri's native drag-drop events,
  handled shell-side (`dragDropEnabled` at its default `true`, config
  untouched) — the only route that delivers the absolute path the single open
  pipeline and the watcher need, on all three OSes from one build (the
  webview `dataTransfer` route rejected: no path datum on WebView2/WebKitGTK/
  WKWebView, and Windows consumes the gesture while the native handler is on);
  cost: none measurable — no crossing message (contract count unchanged at
  FOUR then; five since AR-1's grant, T-039, seven since AR-3's, T-079), no
  capability entry, no config
  change; the optional drag-over highlight is
  design's polish call on Tauri's core drag events (drop section).
- **AD-010** FR-001's keyboard route is a fifth, field-less `WebviewToShell`
  variant `OpenDialog` (wire `open_dialog`) — the bridge's Ctrl+O keydown arm
  emits it, the shell calls the existing `open_file_dialog` — granted by AR-1
  at T-039: no path datum (C4's no-path rule untouched), no capability entry
  (the two-entry floor stands), no dependency in either tree, no command
  (six-command gate untouched); cost: one contract variant plus its doc line,
  TypeScript mirror and round-trip counts, applied by the implementation
  ticket.
- **AD-011** FR-031's and FR-032's keyboard routes are two field-less
  `WebviewToShell` variants — `Back` (wire `back`) and `CloseDocument` (wire
  `close_document`) — the bridge's Alt+← and Ctrl+W keydown arms emit them
  and the shell re-runs the state-derived arm each menu route already runs
  (history step / close step; chord section) — granted by AR-3 at T-079
  (O36's blanket owner word + FR-031's and FR-032's SHALLs, both asks routed
  here by requirements): no path, no history field, no window flag crosses
  (C4's no-path rule and AC-039's shell-side pin hold by construction),
  no capability entry (the two-entry floor stands — a message is not a
  capability), no dependency in either tree, no command (six-command gate
  untouched), no mark, no timer, no record (DS-021's no-new-number ruling
  untouched), and no menu accelerator object (T-023's measured doctrine —
  the chord lives in the frontend lane); cost: two contract variants plus
  their doc lines, TypeScript mirror and round-trip counts — the set moves
  five → **seven**, applied by the implementation ticket.

## Open questions

None blocking this stage. **Closed by O32 (previously: deliberately still
deferred per system.md, SW-010 / Q-005):** distribution channels,
package-manager packaging, auto-update — with no installer and no packaging
story (requirements' Q-005: NOT NEEDED) there is nothing of that kind to
build, verify or ship FR-009's portable artifacts or FR-010's scripts, and
none of them is an owner ask — closed, not parked.
