# Architecture: MarkdownViewer

## About this document

This is the **architecture-stage definition** for MarkdownViewer: it decomposes
the chosen Tauri 2 application (SW-001) into named components with explicit
responsibilities, interfaces and dependency rules, decides the two questions
the system stage deferred to this stage (the installer format behind Q-005 and
the single-instance launch policy behind FR-011), and states how the boundary
rules themselves are verified.

- **Kind:** architecture definition (V-pipeline stage 3), artifact of ticket
  **T-003** (basis: T-002, system DONE).
- **Read by:** the **design** and **implementation** stages (they place code
  inside these boundaries, they do not redraw them), the **test** stages (they
  verify the dependency rules and the envelope against this document), and the
  **owner** (two owner-visible decisions live here: which installer format
  Windows ships and what a second Open does).
- **Input:** `docs/system.md` (stack verdict SW-001…SW-010, six parts P1…P6,
  the confirmed envelope, the six-command gate) and `docs/requirements.md`
  (16 ACs / 11 FRs, in its post-amendment state including O7 / FR-010 /
  FR-011). Neither is restated here as its own; requirement ids (`FR-…`,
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

```text
            build plane (configures & verifies, never imported at runtime)
   ┌─────────────────────────────────────────────────────────────────┐
   │  bundle-config (tauri.conf.json + registration files)           │
   │  gate-tooling (tools/verify.mjs, tools/gen-fixtures.mjs, lint)   │
   └─────────────────────────────────────────────────────────────────┘
 runtime:
   OS shell ──argv──▶  shell (Rust, Tauri runtime)  ──IPC──▶  render-surface (webview)
                           │        ▲                            │      ▲
                           ▼        │ bridge ◀────────────────────┘      │
                        mdcore (pure parse)   watcher (debounced)        │
                        ipc-contract (message types, shared by both sides)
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
| C2 | **watcher** (Rust library/module) | Watch the *currently open* path with a 100 ms debounce (SW-004), emit change events; handle replace/rename. Knows one path, never opens files. | P4 | notify-class crate, std |
| C3 | **shell** (Rust binary crate, Tauri app) | Window + lifecycle, argv/path intake at cold start and on instance-forward, native open-file dialog, read-only file read, orchestration: path → mdcore → IPC; process exit. No logic beyond orchestration. The only component allowed to import Tauri APIs. | P1 | C1, C2, C4, Tauri |
| C4 | **ipc-contract** (Rust module + TypeScript mirror) | The message types crossing the shell ⇄ webview boundary: render payload, refresh trigger, per-block error signals (FR-007). Types only — no behavior. | P1/P3 edge | serde (Rust side) |
| C5 | **render-surface** (webview frontend) | Display the HTML/CSS; run bundled offline mermaid.js on diagram fences and KaTeX on math placeholders (SW-003); per-block error badges (FR-007); hold the single DOM copy of the document. | P3 | C4 mirror, bundled assets |
| C6 | **bridge** (webview frontend) | The **only** module in the frontend that may import Tauri APIs (`@tauri-apps/api`); delivers payloads from IPC into render-surface and sends error signals back. | P3 edge | Tauri frontend API, C4, C5 |
| C7 | **bundle-config** (build plane) | One declarative `tauri.conf.json` — `bundle.fileAssociations` and per-OS bundle settings (SW-006) — plus the repo-owned registration files for the bare-executable paths (see the association section). Emits, per platform, the deliverable of FR-009 *and* its association material. | P5 | nothing at runtime |
| C8 | **gate-tooling** (build plane) | The gate driver `tools/verify.mjs` (six steps, counted zero/zero, SW-008), deterministic fixtures via `tools/gen-fixtures.mjs`, and the lint configurations the six commands read. **TO BE CREATED BY THE IMPLEMENTATION STAGE** — the repository is documentation-only today. | P6 | nothing at runtime |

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
  message. This path is used by *both* entry points (dialog pick and argv) —
  there is exactly one open pipeline.
- **shell argv intake:** `argv -> Option<PathBuf>` — first positional argument
  is the file path; zero arguments means the empty viewer (PERF-003's oracle).
  No flags are consumed in v1; association launches never route through the
  dialog (FR-011).
- **watcher → shell:** `watch(path) -> WatchHandle`, emitting a debounced
  `Changed` event for that path only; the explicit re-open path stays
  available (SW-004 / Q-002).
- **ipc-contract messages:** shell → webview `render(payload)` (initial paint
  and every replacement), webview → shell `block-error(kind, position)` for
  per-block badge reporting (FR-007), per system.md's external-interface
  table. Both sides serialize through the same type definitions; the Rust
  side is the source of truth, the TypeScript mirror is checked against it by
  a round-trip test (see Conformance).
- **render-surface:** `present(payload)` — replaces the current document's
  DOM (FR-002 semantics: replace, never merge). It emits no shell calls of its
  own; everything it needs arrives over IPC through the bridge.
- **bundle-config:** the single `bundle.fileAssociations` declaration
  (`.md`, name, description, role) consumed by all three per-OS emitters
  (SW-006). No second association source exists anywhere in the repository.
- **gate-tooling:** `node tools/verify.mjs` runs the six steps of system.md's
  gate table in order and exits 0 iff every step exited 0 and the counted
  errors and warnings are both zero; `node tools/gen-fixtures.mjs` produces
  the deterministic fixture set (basic, mermaid, math, malformed, 100 KB,
  1 MB, 10 MB), seeded and size-asserted. Both files **TO BE CREATED BY THE
  IMPLEMENTATION STAGE** (the repository is documentation-only today).

## Dependency rules

**Default-deny: any dependency edge not listed below is forbidden.** The
allowed edges, with direction:

- **D1 — shell may depend on** mdcore, watcher, ipc-contract, and Tauri
  APIs. **Nothing may depend on shell** (it is a binary crate; it is not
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

## Key quality attributes

Only the qualities the owner's requirements actually demand (system.md
confirmed the envelope; nothing here adds a number).

**QA-001 — the confirmed speed and memory envelope is met by structure, not
by hope.** Each threshold has named owners among the components:

| Threshold (SW-009) | Owning components | Structural support |
|---|---|---|
| **1.5 s** cold start, window interactive (NFR-PERF-003) | shell, render-surface, bridge | The shell does no document work before the window shows; the webview loads only bundled offline assets (SW-003, no network capability, Q-003); argv intake is a string parse, not a scan. Applies unchanged to FR-011 cold launches. |
| **2.0 s** first full render of 1 MB (NFR-PERF-001) | mdcore, render-surface | mdcore parses in one pass [estimate: tens of ms for 1 MB]; the webview does one layout pass over one payload with mermaid/KaTeX runs on their blocks only; single DOM copy of the document; no JS syntax-highlighting engine in v1 (system.md's carried trade-off 1 — CSS styles the code blocks). Association launches reuse this exact pipeline (no dialog, no second code path). |
| **300 ms** re-render of 100 KB (NFR-PERF-002) | watcher, mdcore, bridge/render-surface | The 100 ms debounce is counted inside the budget (SW-004 decision); re-parse + payload swap + repaint follow; both triggers (file-watch and manual re-open) run the same pipeline. |
| **512 MB** peak RSS over the **process tree** on a 10 MB document (NFR-MEM-001) | render-surface, (non-)window policy | One DOM copy, `content-visibility` (or equivalent) for off-screen subtrees, no highlighter (system.md trade-off 1); the single-instance launch policy below is what keeps a stray second Open from doubling the webview's process-tree baseline. The gate/test stages measure the tree sum honestly; a breach escalates to requirements, never to a structural fudge. |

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
| 5 | `npx eslint . --max-warnings=0` | render-surface, bridge — and the D4/D5 import rules live in this flat config (Conformance below) |
| 6 | `cargo deny check licenses bans sources` | the supply chain of every Rust lane (pulldown-cmark, notify, Tauri crates) — component deps as a set, not per component |

The separate **packaging gate** (per platform, not part of the fast loop):
`npx tauri build` produces the FR-009 artifact **and** its association
material from bundle-config; verification asserts the artifact name, launches
it, and checks the OS handler listing — the handler-listing assert is stated
in the installer section below. `tools/verify.mjs` and
`tools/gen-fixtures.mjs`, wherever named, are **TO BE CREATED BY THE
IMPLEMENTATION STAGE**; this document creates no code.

## Installer format decision (Q-005's deferral landed here)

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
- **Uninstall cleanup is built in** — see the ownership statement below.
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

**Packaging gate — the handler-listing assert (system.md's backstop).**
After installing the built installer on the target platform, the packaging
verification must query *the OS's own handler registration state* for `.md`
and assert MarkdownViewer is listed as a handler:

- **Windows:** the registry state contains the MarkdownViewer ProgId for
  `.md` (extension `OpenWithProgids` / default value), and its
  `shell\open\command` resolves to the installed `MarkdownViewer.exe "%1"`.
  This is the FR-010 / AC-015 backstop: if the installer stops emitting
  verbs, the assert fails even if the artifact still builds.
- **Windows, cleanup half:** after running `uninstall.exe`, the same query
  must find **no** MarkdownViewer ProgId or verb keys left behind (the
  uninstall-cleanup assert below).
- **Linux:** the installed (or shipped-beside-the-binary) `.desktop` entry is listed for
  `text/markdown` in the desktop database (handler listing; setting the
  *default* remains the user's `xdg-mime` action and is checked separately,
  after the user performs it — AC-015's own sequence).
- **macOS:** Launch Services lists `MarkdownViewer.app` as a handler for
  `.md` (the platform's own handler query), which is AC-009/AC-015's
  observable state.

Size figures for the artifacts, if quoted anywhere downstream: the Tauri
deliverable sits in the ~5–20 MB app / ~3–10 MB installer class
**[estimate]** (the same projection class as system.md's comparison cell) —
always labeled `[estimate]`, never promoted to a citation.

## Per-OS association architecture (FR-010) — who emits what

One declarative source (SW-006: `bundle.fileAssociations` in
`tauri.conf.json`), three emitters, and exactly two repo-owned files for the
paths no bundler covers:

| Platform / path | Registration material | Emitted by (owner) | How the user makes it *default* (FR-010) | Cleanup ownership |
|---|---|---|---|---|
| **Windows, installed** | Registry shell verbs + ProgId for `.md`, user scope (HKCU) | **Bundler config**: Tauri's NSIS installer generated from `fileAssociations` **[known]** | OS-owned UI: "Open with → Always" / Default apps (never self-appointed by the app) | **The installer's uninstall step** (bundler-generated `APP_UNASSOCIATE`; a repo-owned NSIS hook, if extra keys like the `Applications\…` Open-with entries are added, removes them in its own uninstall macro) |
| **Windows, bare executable** (FR-009's `MarkdownViewer.exe`, no install) | HKCU-user-scope registration under `HKCU\Software\Classes` — no admin rights needed (system.md's stated fallback) | **Repo-owned registration files** (an install/uninstall script pair under `registration/`) — **TO BE CREATED BY THE IMPLEMENTATION STAGE** | same OS-owned UI | **Its own unregister counterpart**, run explicitly by the user who ran the registration; the runtime app never writes the registry (runtime write-scope stays as system.md states it) |
| **Linux** | `.desktop` entry carrying `MimeType=text/markdown;text/x-markdown;`, shipped beside the binary for the bare executable and bundled for package targets | **Bundler config** (the desktop entry derives from the same `fileAssociations` declaration **[known]**); the repo owns no second copy | **User action:** `xdg-mime default MarkdownViewer.desktop text/markdown` — Linux grants no application the right to self-appoint, which is exactly FR-010's "the user SHALL be able to make it the default" | Removing the `.desktop` file (and the binary) removes the registration; the OS resyncs its desktop database |
| **macOS** | `CFBundleDocumentTypes` inside `MarkdownViewer.app`'s `Info.plist` | **Bundler config**, from the same declaration **[known]**; no hand-edited plist (FR-008: platform differences stay in packaging config) | Finder → Get Info → Open with → Change All (Launch Services registers the bundle on first launch) | Removing the `.app` unregisters it with Launch Services (OS-owned rescan) |

**Uninstall cleanup ownership — the implication the amendment review named,
stated flat: on the installed Windows path it lands in the installer's
uninstall step**, because that is the same generator that wrote the verbs —
the entity that registers, unregisters. The packaging gate's cleanup assert
(above) proves it. The bare-executable path has no uninstaller, so its
registration carries its own repo-owned unregister counterpart; Linux and
macOS need none because their registration *is* a file.

**Runtime boundary:** registration is a packaging/tooling action on the build
plane; the running application performs no registration, no self-association
and no registry writes — consistent with system.md's external interfaces
(read-only file access, no writes, no network). This adds no new external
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
   Open doubles that baseline per document and spends NFR-MEM-001's 512 MB
   headroom on windows nobody requested. One instance, one DOM copy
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
   **[known: NSIS template's emitted verb]**.
2. **shell** reads `std::env::args`; the first positional argument is the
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

## Conformance: how the boundary rules are checked (AC4)

The dependency rules above are worth only what verifies them. Per rule, the
mechanism — and honestly, which part stays review-enforced:

| Rule | Mechanism | Where it runs |
|---|---|---|
| **D2 — mdcore has no Tauri (or filesystem/dialog) dependency** | **Two halves, two mechanisms.** *Tauri half — Cargo-enforced:* mdcore's `Cargo.toml` declares only pulldown-cmark and std; an undeclared `use tauri…` or dialog API (the `tauri`/`rfd` crate APIs) fails to compile **[known: Rust resolution]**, while a *declared* crate of that class passes compile and is caught by the manifest read. The declared-dependency list itself is small and read during review — a manifest-lint *step* beyond the six commands would be new scope, so the manifest check is review-enforced on purpose. *Filesystem half — review/test-enforced:* `std::fs` needs no manifest entry, so **no command ever fails** on filesystem use in mdcore — that absolute is scoped to std alone; what covers this half is the review source read of mdcore (the boundary the test stages verify against this document), backed by command 4 exercising mdcore purely through `&str` inputs. Dialog APIs are **not** part of that exception: they are `tauri`/`rfd` crate APIs and fold into the Tauri half (declared → manifest review; undeclared → compile failure on commands 3/4). | commands 3 and 4 (Tauri half, dialog APIs included); review + test stages (filesystem half, std only) |
| **D1 — nothing imports shell; shell is the only Tauri importer (Rust side)** | Cargo-enforced: shell is a binary crate, not importable; Tauri appears only in its manifest — same manifest-review as above. | commands 3, 4 |
| **D3 — watcher depends on notify-class + std only; no mdcore, no Tauri** | **Split, like D2.** *Tauri half — Cargo-enforced:* an undeclared `use tauri…` in the watcher crate fails to compile **[known: Rust resolution]**. *The rest — no `mdcore` entry, no other crate — review-enforced:* an added manifest entry compiles, so **no command enforces this per-component list** — command 6 could still fail *incidentally* on such an added dep (a git source, a non-allow-listed license or a duplicate version trips cargo-deny's sources/licenses/bans checks), but it never checks "notify + std only"; std needs no entry at all, and the watcher's manifest and source are read at review. | commands 3, 4 (Tauri half); review (manifest/source; command 6 incidental only, never this list) |
| **D4/D5 — frontend: no Tauri import outside bridge; bridge is sole importer** | **ESLint-enforced:** the flat config carries `no-restricted-imports` rules blocking `@tauri-apps/*` for every path except `bridge/` (and the bridge's own surface rules). This is configuration *of gate command 5*, exactly like the existing declared path scopes — not a seventh command. | command 5 |
| **D6 — ipc-contract depends on serde only; no behavior on either side** | **Review-enforced.** Adding a dependency to the contract crate compiles, so **no command checks the serde-only claim** — command 6 may fail *incidentally* on such an added dep (git source, non-allow-listed license, duplicate version), but it never enforces a per-component crate list; "no business logic" is a design property that no lint in the six commands asserts. The nearest command check is the C4 round-trip below — it fails on *type drift*, not on added behavior. The contract crate's manifest and source are read at review. | review (command 4 covers drift only, not this rule; command 6 incidental only) |
| **D7 — bundle-config and gate-tooling live on the build plane, never imported by runtime code** | **Review-enforced.** These are configuration and scripts, not linkable modules; nothing in the six commands watches who reads or writes them (ESLint restricts only `@tauri-apps/*`, per D4/D5), so no command fails on a violation. The separation is a design property — held by review, and structurally supported by keeping runtime code out of the build plane's directories. | review |
| **C4 — ipc-contract stays one contract** | Round-trip unit test: the same sample payloads deserialize on the Rust side and parse against the TypeScript mirror; drift fails the test. | command 4 |
| **C1/C2/C3 behavior (parse containment, debounce, argv intake, open pipeline)** | Component test split: mdcore owns the bulk (fixture-level units for FR-001…FR-007 at the parse level), watcher owns debounce-timing units, shell owns argv/open-path units — all headless Rust inside command 4. | command 4 |
| **C5/C6 webview behavior (badges, replacement, presentation)** | Honest limit: the six-command gate has no JavaScript unit-test runner — the frontend fast lane is lint (command 5) plus this architecture's *thin-webview* rule; behavior over real fixtures (mermaid/math badges, replacement) is exercised by the fixture-driven packaging and performance gates and the test stages. Keeping logic in Rust (QA-003) is what keeps this gap small. | commands 5, packaging gate, test stages |

**Storage and external interfaces:** unchanged from system.md — no persisted
application state, read-only file access, no network capability, and the same
external-interface table (argv in, dialog in, file read, OS registration
*out*, shell ⇄ webview IPC). This document introduces **no** new external
interface and no new scope; the registration scripts named above are
build-plane tooling for mechanisms system.md already declared (the HKCU
fallback), not runtime features.

## Architecture decisions (AD index)

- **AD-001** Layered structure with mdcore as a headless core — keeps the
  load-bearing logic testable inside the gate and Tauri at the edges — cost:
  a little ceremony (contract mirror) at the IPC boundary.
- **AD-002** Windows ships the **NSIS** installer only — emits the FR-010
  registry verbs with user-scope registration and built-in uninstall cleanup,
  no admin/VBScript prerequisites; MSI not built — cost: no enterprise/GP
  deployment story (never requested; Q-005's deferral list stands).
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

## Open questions

None blocking this stage. Deliberately still deferred (system.md, SW-010 /
Q-005): distribution channels, package-manager packaging, auto-update — none
of them is needed to build, verify or ship the association-carrying artifacts
of FR-009/FR-010, and none of them is an owner ask yet.
