# System: MarkdownViewer

## About this document

This is the **system-stage definition** for MarkdownViewer: it names the major
parts of the system, decides the technology stack against the requirements'
stated criteria (C-002), confirms the four provisional performance thresholds
and pins the reference machine, resolves open questions Q-001…Q-006, and
defines the concrete verification gate for NFR-QA-001.

- **Kind:** system definition (V-pipeline stage 2), artifact of ticket **T-002**
  (basis: T-001, requirements DONE).
- **Read by:** the **owner** (this is the stack verdict to accept or reject),
  then the **architecture/design** stages (they structure the chosen stack, they
  do not re-litigate it), the **implementation** stage (it scaffolds the gate
  into the project's AGENTS.md), and the **test stages** (they execute the
  gate and the confirmed envelope).
- **Input:** `docs/requirements.md` — read in its **post-amendment state**,
  i.e. including the owner's O7 amendment of 2026-11-27 ("this should become my
  default Markdown viewer…") with US-005, FR-010, FR-011, AC-015, AC-016 and the
  re-disposed Q-005. This document never restates requirement text as its own;
  requirement ids (`FR-…`, `NFR-…`, `Q-…`, `AC-…`) are citations back to that
  file, which remains authoritative for *what* and *why*.
- **Related:** `docs/requirements.md` (upstream), software-architecture stage
  (downstream), `test-software-system` (verification of this stage's wiring).

Evidence labels used below: **[measured]** = read from this dev machine during
this stage; **[known]** = established fact from vendor documentation /
long-standing public benchmarks carried in the author's knowledge (this stage
ran with no network access, so such figures are *not* re-verified here — the
gate turns the load-bearing ones into measurements); **[estimate]** = the
author's projection for this workload, explicitly not a citation.

## Overview

MarkdownViewer is a desktop viewer that opens a local Markdown file and shows
it rendered — GitHub-flavoured Markdown with mermaid diagrams and KaTeX math —
on Windows, Linux and macOS from one source tree. The system is a **Tauri 2
application**: a small **Rust shell** (window, file intake, file reading,
watching, Markdown parsing) hosting the OS's **system webview** as the render
surface, where bundled, offline **mermaid.js** and **KaTeX** assets turn
diagram fences and math delimiters into images and formulas. The stack is
chosen for the owner's priorities in order: *load and rendering speed is key*
(O4) → one codebase for three platforms (O1/O2) → zero-error, zero-warning lint
gate (O5) → default-handler OS integration (O7).

## Major Parts

| # | Part | Responsibility | Requirement coverage |
|---|---|---|---|
| P1 | **App shell (Rust, Tauri runtime)** | Window + lifecycle, argv/path intake at cold start, native open-file dialog, read-only file access, process exit. No logic beyond orchestration. | FR-001, FR-006, FR-009, FR-011 |
| P2 | **Markdown core (Rust library)** | Parse a document: GFM + footnotes + `$…$`/`$$…$$` math via pulldown-cmark → self-contained HTML payload with mermaid/math placeholders; containment for unreadable files and malformed fragments. Unit-testable headlessly. | FR-001, FR-004, FR-005, FR-006, FR-007 |
| P3 | **Render surface (system webview)** | Display the HTML/CSS; run bundled mermaid.js on diagram fences and KaTeX on math placeholders; per-block error badges when a diagram/expression fails. | FR-001, FR-003, FR-004, FR-005, FR-007 |
| P4 | **Refresh pipeline** | File watcher (debounced) → re-read → P2 re-parse → IPC → repaint; also the explicit re-open path. | FR-002, NFR-PERF-002, Q-002 |
| P5 | **Association & packaging layer** | Per-OS `.md` handler registration material generated from **one** declarative build config (bundle declarations); per-OS named deliverable. | FR-008, FR-009, FR-010, Q-005 |
| P6 | **Verification gate tooling** | One driver script that runs build + lint + tests, counts diagnostics, enforces zero/zero. | NFR-QA-001, AC-014 |

Parts are responsibilities, not folders — the physical layout (a Cargo project
plus a static `frontend/` asset tree) is an organizational choice inherited by
the architecture stage, per the skill's rule that package layout is not the
system decomposition.

## Stack selection (AC1 + AC6)

### The hard fact first

**Mermaid and KaTeX are JavaScript libraries that require a DOM.** mermaid
performs SVG layout with browser APIs (`getBBox`, SVG DOM, `document`); KaTeX
produces HTML/MathML with DOM measurement. Neither can run "natively" — any
stack that promises FR-003/FR-004/FR-005 must host **a JavaScript engine inside
a browser-grade DOM** on all three OSes (FR-008: one source tree). The
selection question is therefore not *whether* a web engine appears, but *how*
it appears: bundled (heaviest) or system-provided (lightest), and how well each
candidate's packaging story delivers FR-010's default-handler integration.

### Criteria (from the requirements + AC6)

C1 FR-003/004/005 feasibility (JS + DOM on 3 OSes) · C2 performance budgets
NFR-PERF-001/002/003 + NFR-MEM-001, weighed against the owner's "speed is key"
as tiebreaker · C3 single build definition, one source set (FR-008) · C4
per-OS deliverable names (FR-009) · C5 zero-errors/zero-warnings lint
ecosystem, enforceable as a *counted* gate (NFR-QA-001) · C6 **OS integration
(AC6)**: (i) file-association mechanisms on all three OSes, (ii) launch with
file path, (iii) what packaging must deliver for "set as default markdown
viewer" — all **from one build**.

### Candidate comparison

| Candidate | C1 mermaid+math | Cold start (window+first paint) | Idle RSS (proc. tree) | Deliverable size | C3/C4 one build, named artifacts | C5 lint gate | C6 OS integration (association / path / packaging) | Verdict |
|---|---|---|---|---|---|---|---|---|
| **Tauri 2** (Rust + system WebView2/WKWebView/WebKitGTK) | ✅ real browser engine (the OS webview) | **0.15–0.5 s [estimate]**; system webview is already on disk, no engine load of our own | ~150–300 MB [estimate] (browser+GPU+renderer children) | ~5–20 MB app + ~3–10 MB installer [known: Tauri's published positioning vs Electron's ~50–100 MB; own figure is estimate] | ✅ one Cargo project + one `tauri.conf.json`; `tauri build` names the `.exe` / binary / `.app` | ✅ clippy `-D warnings`, rustfmt, eslint, cargo-deny — all strict-mode, all offline-capable | ✅ **best of all candidates**: `bundle.fileAssociations` in the *same* config declares `.md` for Windows (registry verbs via installer), macOS (`CFBundleDocumentTypes`) and Linux (`.desktop` `MimeType`) [known: Tauri bundler feature, not re-verified]; argv path at cold start ✅; single-instance forward via `tauri-plugin-single-instance` [known] | **WINNER** |
| **Electron** (Node + Chromium) | ✅ (bundles Chromium) | **0.4–1.0 s [estimate]**, warm-cache literature ~0.3–0.8 s [known: public hello-world benchmarks] | ~150–350 MB idle [estimate]; Chromium baseline + ours | ~85–110 MB Windows zip [known: Electron release archives]; hundreds of MB installed | ✅ one build, `electron-builder` names artifacts per OS | ✅ eslint `--max-warnings=0` excellent; Node side needs its own gate | ✅ associations possible (`electron-builder` fileAssociations for win/nsis, mac CFBundleDocumentTypes, linux desktop entry) [known]; argv ✅ | **loses C2** heaviest startup, heaviest RSS on MEM-001, ~10× deliverable — fails the owner's speed priority on every axis it can lose |
| **Avalonia/.NET + embedded webview** | ⚠️ only via a **third-party** WebView control (no first-party cross-platform webview in Avalonia) | ~0.2–0.6 s [estimate] (self-contained .NET + webview child) | ~150–300 MB [estimate] | ~40–90 MB self-contained publish [estimate] | ⚠️ one csproj, but the webview control is a separate dependency per-OS with uneven maturity | ⚠️ analyzers can be `-warnaserror`, but zero-warning needs curation of StyleCop/CA rules; workable, more knobs | ⚠️ association = hand-rolled per OS (Avalonia has no bundler story); path ✅ | **loses C1/C6 robustness**: the one component FR-003 and FR-010 hinge on is not first-party; on this machine `dotnet` exists **without any SDK [measured]** |
| **Qt 6** (Quick + WebEngine or WebView) | ✅ with WebEngine (bundled Chromium); ⚠️ with Qt WebView (system) — Linux adapter weak/immature [known] | WebEngine 0.5–1.5 s [estimate]; system-webview path uneven | WebEngine ~300–600 MB [estimate] | ~100–200 MB with WebEngine [estimate] | ⚠️ one CMake/QML tree, but per-OS deployment tooling (`windeployqt` etc.) and LGPL dynamic-linking obligations | ⚠️ qmllint/qmlformat fine; C++ zero-warning achievable but the toolchain is heavier | ⚠️ possible (qRegisterResourceSystem + manual registration) but no first-party one-config association story [estimate] | **loses C2 + C6**: heavy engine, licensing/deploy complexity, no bundled association mechanism |
| **Flutter** (Dart + platform webview) | ⚠️ desktop webview is **not first-party**: Windows via third-party `webview_windows`, Linux via third-party WebKitGTK wrapper, macOS official [known] | ~0.3–0.8 s [estimate] | ~150–300 MB [estimate] | ~20–50 MB [estimate] | ✅ one tree builds 3 OSes | ✅ `flutter analyze` strict mode is solid | ⚠️ no first-party association/bundling story for desktop; manual per-OS work | **loses C1/C6**: the webview (the part mermaid depends on) is third-party on 2 of 3 OSes |
| **Genuinely native: egui (pure Rust)** | ❌ **cannot render mermaid as required — stated plainly:** mermaid needs a JS engine *and* a browser-grade DOM (`getBBox`, SVG DOM). egui has neither. Math *could* be approximated only by running KaTeX inside an embedded JS engine and then displaying its HTML — which requires an HTML renderer we do not have (egui renders widgets, not arbitrary HTML). So FR-003 is out of reach without embedding a browser engine, at which point the app *is* a Tauri app with extra steps. | 0.05–0.2 s [estimate] | 30–100 MB [estimate] | 2–10 MB [estimate] | ✅ | ✅ clippy | ❌ no bundler, all association material hand-written ×3 | **rejected on C1** — the honest number: best startup/RSS, infeasible on the owner's central feature (O3) |

### Winner: **Tauri 2 (Rust + system webview)** — decision SW-001

Why it wins, in requirement order:

1. **FR-003/004/005 on three OSes from one tree (FR-008):** the system webview
   *is* the browser-grade DOM mermaid and KaTeX need — WebView2 on Windows
   (Evergreen runtime **158.0.4370.33 present on the reference machine
   [measured]**), WKWebView on macOS, WebKitGTK 4.1 on Linux. One Rust source
   set, one asset tree, no per-OS product forks.
2. **Owner's speed priority (O4):** the app never loads an engine of its own —
   the OS webview is already resident. Cold start 0.15–0.5 s [estimate] vs
   Electron's 0.4–1.0 s [estimate]; smallest memory baseline of the webview
   candidates [estimates]; deliverable in the 5–20 MB class [estimate] vs
   Electron's ~100 MB [known] — faster to obtain, faster to launch.
3. **AC6 / O7 — default viewer from one build:** Tauri's bundler takes
   `bundle.fileAssociations` **once** in `tauri.conf.json` and emits the
   Windows shell registration (installer), the macOS `CFBundleDocumentTypes`
   (in the `.app`'s `Info.plist`) and the Linux `.desktop` `MimeType` line
   [known]. No other candidate has a single-declaration, three-OS association
   story. Path-at-launch (FR-011) is plain `argv` in Rust [measured-available:
   std process args] — no dialog is shown because the shell path is intake, not
   the dialog path.
4. **NFR-QA-001 counted zero-diagnostics:** `cargo clippy -- -D warnings` and
   `cargo fmt --check` are deterministic, exit-code-honest, offline; eslint
   covers the frontend with `--max-warnings=0`; `cargo deny` covers supply
   chain. Strictness is a flag, not a fight.
5. **FR-009:** `tauri build` produces `MarkdownViewer.exe` (Windows), the
   `MarkdownViewer` binary (Linux) and `MarkdownViewer.app` (macOS) natively
   from the same config [known].

**Costs accepted (honest ledger):** Rust toolchain must be installed on the
reference machine (today it is **not** — `cargo`/`rustc` absent, Node
v24.22.1/npm 11.19.1 present **[measured]**; one-time setup prerequisite);
system-webview rendering varies by WebKitGTK version across Linux distros
(mitigated by the Q-001 floors); the webview RSS floor is above a pure-native
app (mitigated by NFR-MEM-001's measured gate).

### Rejected alternatives — why each lost

| Loser | Primary reason | Secondary reasons |
|---|---|---|
| Electron | C2: worst cold start, highest idle RSS, ~10× deliverable size — directly opposed to "load and rendering speed is key" | heaviest association packaging of the webview class; no lint disadvantage, it simply loses on weight |
| Avalonia + webview | C1/C6: no first-party cross-platform webview — the exact component mermaid (FR-003) and association polish (FR-010) depend on is a third-party control with per-OS unevenness | no bundler story for associations; .NET SDK absent on the dev machine [measured] |
| Qt 6 | C2: QWebEngine is a bundled Chromium (Electron-class weight); Qt WebView's Linux system path is immature [known] | licensing/deploy complexity; association wiring hand-rolled per OS |
| Flutter | C1/C6: desktop webview not first-party on Windows/Linux — the owner's core feature rides on third-party wrappers | no first-party desktop association/bundling story |
| egui (native) | C1: **cannot satisfy FR-003** — mermaid requires a JS engine plus browser DOM APIs that a native immediate-mode GUI does not provide; faking it (pre-rendering elsewhere, screenshot diagrams) would violate the "no hacks" doctrine and the oracle | wins the perf table but the owner's central feature (O3) is unreachable; association all hand-written |

## OS integration (AC6, FR-010 / FR-011) — what the winner delivers

Decided mechanism classes (exact registration wiring is architecture's to
detail; the *class* is fixed here):

- **Windows:** `.md` association written as a shell verb in the registry,
  shipped through the Tauri installer generated from `bundle.fileAssociations`
  [known]. Bare-exe path (FR-009's `MarkdownViewer.exe` without install): a
  HKCU-user-scope registration step is the fallback (no admin rights needed).
  User makes it *default* via "Open with → Always" (or the registry `ProgId`
  default) — OS-owned UI, per FR-010's oracle.
- **Linux:** the `.desktop` entry produced from the same config carries
  `MimeType=text/markdown;text/x-markdown;`; the file ships beside the
  binary. The *default* is a user action — `xdg-mime default
  MarkdownViewer.desktop text/markdown` — because Linux gives no app the right
  to self-appoint default. FR-010's wording ("user SHALL be able to make it
  the default") is exactly this.
- **macOS:** `bundle.fileAssociations` → `CFBundleDocumentTypes` inside
  `MarkdownViewer.app`'s `Info.plist`; Launch Services registers the bundle on
  first launch; user sets default via Finder → Get Info → Open with → Change
  All.
- **Launch with path (FR-011):** cold-start `argv` carries the file path on
  all three OSes **[measured-feasible: standard process argv]**; the viewer
  opens it directly with no dialog. Delivering a path into an *already
  running* instance (second double-click) is feasible via
  `tauri-plugin-single-instance` [known] — **single-instance vs new-window
  policy is explicitly architecture's call**; this stage only confirms the
  stack can receive the path either way.
- **Packaging scope (Q-005 reconciliation):** each platform's deliverable
  **must carry its association material** — that is now required (O7/FR-010),
  not optional. Still deferred, with reason: installer *format* (NSIS vs MSI),
  distribution channels, package-manager packages and auto-update — the owner
  asked for none of these, and no downstream stage needs them to build, test
  or ship the association-carrying artifacts of FR-009/FR-010.

## Confirmed performance envelope (AC2)

### Reference machine (pinned — AC-010 follow-up)

Measured on this dev machine during this stage:

| Item | Value |
|---|---|
| CPU | **Intel(R) Core(TM) Ultra 7 265F**, 20 cores / 20 threads (8P+12E), max reported clock 2400 MHz **[measured]** |
| RAM | 32 GiB installed (34,359,738,368 B DIMM total; ~31.6 GiB usable reported by OS) **[measured]** |
| OS | **Windows 11 Pro, 64-bit, version 10.0.26300 (build 26300)** **[measured]** |
| Machine | Acer Predator PO5-660 **[measured]** |
| WebView2 | Evergreen runtime **158.0.4370.33** **[measured]** |
| Toolchains | Node v24.22.1, npm 11.19.1, PowerShell 7.7.0 **[measured]**; Rust **not installed** (setup prerequisite) **[measured]** |

All four thresholds below are measured **on this machine, on Windows**. FR-008
build-success and FR-009/FR-010 per-OS checks run on their own platforms; the
perf *numbers* have exactly one home, here.

### Threshold dispositions

| Threshold | Provisional value | Disposition | Justification (stack-relative) |
|---|---|---|---|
| **NFR-PERF-001** first render, 1 MB | 2.0 s | **CONFIRMED** | Tauri cold start 0.15–0.5 s [estimate] + pulldown-cmark parse of 1 MB in tens of ms [estimate] + one webview layout pass with one mermaid block and KaTeX — lands ~1.0–1.5 s [estimate], i.e. real headroom while still failing a slow-start stack (Electron, Qt WebEngine). Applies unchanged to FR-011 association launches (same pipeline, no dialog). If the gate's fixture run breaches it, the number goes back to requirements — it is not quietly loosened here. |
| **NFR-PERF-002** re-render, 100 KB | 300 ms | **CONFIRMED** | Watcher debounce **100 ms** (this stage's decision, counted *inside* the budget) + re-parse [estimate: single-digit ms] + HTML swap + repaint [estimate: tens of ms] ⇒ ~120–200 ms total [estimate]. Both trigger paths (file-watch and manual re-open) must satisfy the same 300 ms. |
| **NFR-PERF-003** startup responsiveness | 1.5 s | **CONFIRMED** | Shell window + system webview init 0.2–0.6 s [estimate] for an empty viewer — roughly 3× headroom; anything above it would indicate a heavy runtime, which is exactly what this selection filtered out. Also governs FR-011 cold launches. |
| **NFR-MEM-001** 10 MB doc | 512 MB | **CONFIRMED — with measurement scope pinned** | **Scope (this stage's clarification, applied to the oracle):** peak RSS summed over the **MarkdownViewer process tree** (main process + the webview child processes it owns) — measuring only the main process would game the metric, since the renderer is where a 10 MB document's DOM lives. The number itself stays 512 MB: it remains generous enough for the strategy this confirmation assumes (single DOM copy, `content-visibility` off-screen, no syntax-highlight engine — see Key trade-offs) and still fails runaway duplication. **This is the tightest of the four budgets for a webview stack**; the test stage measures it honestly and any breach escalates to requirements, not to a silent adjust. |

No threshold was adjusted; the owner's "speed is key" was the tiebreaker in
every CONFIRMED judgment above.

## Resolved open questions (AC3)

| Question | Decision | Rationale |
|---|---|---|
| **Q-001** OS floors | **Windows 10 1809+ (x64, WebView2 Evergreen required** — present by default on Win 11 and most Win 10; installer/first-run handles the rest**), macOS 12+, Linux x86_64 with glibc and WebKitGTK 4.1 available (Ubuntu 20.04+, Debian 11+, Fedora 34+ class)** | Floors = where the required system webviews exist and the OSes are still supported; all three are decisions this stage owns because they fix FR-008/FR-009's build matrix. |
| **Q-002** auto-reload | **DECIDED: automatic file watching.** The watcher (Rust `notify`-class, **100 ms debounce**, replaces/renames handled) re-renders the current document on disk change within NFR-PERF-002's 300 ms; explicit re-open remains available and FR-002 (switching documents) is untouched — the watch only ever refreshes the *currently displayed* path. | PERF-002 exists precisely for a change trigger; a viewer that must be manually re-opened after every editor save fails the owner's speed intent. FR-002's honesty: opening a *different* file still replaces the view through the normal open path. |
| **Q-003** offline assets | **DECIDED: fully offline.** mermaid.js, KaTeX + its fonts are pinned as npm dependencies at build time and copied into the bundled assets; the runtime **denies network capability** (no HTTP scope in the Tauri capability config) — the app never fetches at render time. | Deterministic ≤2.0 s first render with no network in the loop; hermetic test oracles; air-gap correctness; supply chain pinned once, in `package-lock.json`. |
| **Q-004** Markdown dialect | **DECIDED: GitHub-flavoured Markdown** — GFM tables, strikethrough, task lists + footnotes + `$…$`/`$$…$$` math — as implemented by pulldown-cmark's extension set (which also emits native math events, feeding KaTeX without string hackery). Plain-CommonMark documents must render identically (GFM ⊇ CommonMark) — fixtures cover both. | GFM is what real READMEs and docs use; one dependency gives the whole answer; fixtures and test expectations derive from this decision. |
| **Q-005** packaging scope | **RE-DISPOSED per O7:** association registration material is **required** and ships with every platform's deliverable (mechanism classes fixed in the OS-integration section above). **DEFERRED to architecture, with reason:** installer format (NSIS vs MSI), distribution channels, package-manager packaging, auto-update — the owner asked for none of these, and no downstream stage needs those answers to build or verify FR-009/FR-010. | Reconciles AC3 with AC6: "bare deliverables only" is no longer true — deliverable = artifact + its association material. |
| **Q-006** nice-to-haves | **DECIDED: none in scope.** Dark theme, TOC sidebar, PDF export, recent-files list all stay deferred; any of them needs a new requirement (C-003) before implementation touches it. | Requirements-only product; extras would also drag in state persistence (recent files) that this stage deliberately does not create. |

## Verification gate (AC4 — NFR-QA-001's concrete tool set)

**Gate driver: `node tools/verify.mjs`** — runs the steps below in order,
captures each tool's full stdout+stderr into `gate-logs/<step>.log`, prints a
summary table (`step | exit | errors | warnings`) plus `gate-logs/summary.json`,
and exits 0 **iff every step exited 0 AND counted errors = 0 AND counted
warnings = 0**.

| # | Step | Exact command | Diagnostic counting (per tool) |
|---|---|---|---|
| 1 | Format | `cargo fmt --all -- --check` | non-empty diff ⇒ 1 error counted |
| 2 | Rust lint | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | count lines `^warning:` and `^error(\[|:)`; `-D warnings` also makes any warning an exit≠0 |
| 3 | Build | `cargo build --release --workspace` | count rustc `^warning:` / `^error` lines |
| 4 | Rust tests | `cargo test --workspace` | exit≠0 or `test result: FAILED` ⇒ error counted |
| 5 | Frontend lint | `npx eslint . --max-warnings=0` (ESLint 9 flat config) | parse the summary `N problems (E errors, W warnings)`; both numbers must be 0; `--max-warnings=0` also fails the exit code |
| 6 | Supply chain | `cargo deny check licenses bans sources` | any finding ⇒ counted as error (advisory-DB step is documented as *online-extended*, not part of the offline core) |

**No suppression rule (NFR-QA-001):** the counting driver has **no
message-text allow-list** — a diagnostic is never ignored by content. The only
exclusions are *path scopes declared up front* in the tool configs: vendored
third-party assets (`mermaid.min.js`, `katex/…` dist files copied by the
build) and `node_modules/` are third-party code, never project lint targets —
they are governed by the pinned `package-lock.json` instead, not silenced.

**Packaging gate (FR-009/FR-010, per platform — separate from the fast loop):**
`npx tauri build` produces the platform's named artifact **and** its
association material from `tauri.conf.json`; verification asserts the artifact
name, launches it, and checks the OS handler listing (AC-009/AC-015).
Fixtures (basic, mermaid, math, malformed, 100 KB, 1 MB, 10 MB) are generated
deterministically by `node tools/gen-fixtures.mjs` (seeded; size-asserted).

**Prerequisites:** `cargo fetch --locked` and `npm ci` once (network), then
the core gate runs offline. Rust toolchain installation is a documented
setup step (missing on the reference machine today **[measured]**).

## Data storage

**The application persists no state.** It reads the opened `.md` file
(read-only) and watches that path; it writes nothing to disk at runtime — no
settings file, no cache, no recent-files list (Q-006 deferred), no database.
File-system scope: *read* the opened document, *watch* its path; no writes
anywhere (consistent with C-003, viewer-only). If a future requirement adds
persisted state (e.g. recent files), it lands in the OS-standard per-app
config directory — that is an architecture decision *then*, not now.
Repository-side writes: generated fixtures and `gate-logs/` are gitignored.

## External interfaces

| Interface | Direction | What crosses it |
|---|---|---|
| **OS launch / file association** (argv) | in | file path argument at process start (FR-011, CLI automation for the perf oracles); zero args ⇒ empty viewer (PERF-003) |
| **Native open-file dialog** (Tauri dialog) | in | user-selected file path (FR-001/FR-002); *this dialog is never shown on association launches* |
| **File system** | read | file contents of the opened document; watcher events on that path. **No writes, no delete, no create** |
| **Network** | — | **NONE.** No network capability is declared; rendering is fully offline (Q-003) |
| **OS registration surfaces** | out | Windows registry shell verbs (via installer/registration step), Linux `.desktop`/`xdg-mime`, macOS `Info.plist`/Launch Services — the material FR-010 needs to be set default |
| **Shell ⇄ webview IPC** (internal, named because it crosses a process/language boundary) | both | render payload (HTML + placeholders), refresh triggers, per-block error signals from mermaid/KaTeX back to the shell for FR-007 badges |

No sockets, no services, no stdin protocols, no remote APIs.

## Key trade-offs / open questions (carried downstream)

1. **NFR-MEM-001 is the tightest number for a webview stack.** The architecture
   stage inherits a mandate, not a hope: keep a single DOM copy of the document,
   use `content-visibility` (or equivalent) for off-screen subtrees, and do
   **not** add a JS syntax-highlighting engine in v1 — FR-001 asks for
   *styled* code blocks, which CSS alone delivers; highlighting is an
   owner-triggered future requirement (Q-006 discipline). The gate measures the
   tree-sum honestly; a breach escalates to requirements.
2. **Linux webview variance.** Rendering fidelity depends on the distro's
   WebKitGTK; Q-001's floors bound it, and the FR-008 build matrix must include
   one pinned distro (architecture decides which). Distros below the floors are
   explicitly unsupported — an owner call if that's not acceptable.
3. **Estimates vs measurements.** All RSS/startup/size figures not marked
   **[measured]** are estimates or prior-knowledge figures (no network at this
   stage). The confirmed envelope + test stages convert the load-bearing ones
   into measurements; nothing in this document is allowed to stay an estimate
   once AC-010…AC-013 run.
4. **Single-instance vs new-window** on repeated association launches —
   feasibility confirmed (argv + single-instance plugin), policy decided at
   architecture (needs the UX call, not this stage).
5. **Default-setting is user-mediated on every OS** (FR-010's own wording
   allows this): the app *registers*; the user *designates*. Nothing in the
   stack can or should bypass that.

## Decision index (SW-ids)

- **SW-001** Stack: Tauri 2, Rust shell, system webview (winner above).
- **SW-002** Markdown engine: pulldown-cmark, GFM + footnotes + native math
  events (Q-004).
- **SW-003** Render surface: OS system webview; mermaid.js + KaTeX bundled
  offline via pinned npm assets (Q-003).
- **SW-004** Refresh: debounced file watcher (100 ms) + explicit re-open
  (Q-002, PERF-002).
- **SW-005** OS floors: Win10 1809+ / macOS 12+ / Linux+WebKitGTK 4.1
  (Q-001).
- **SW-006** Association: one declarative `tauri.conf.json`
  `fileAssociations` source for all three OS mechanisms; deliverable =
  artifact + association material (FR-010, Q-005).
- **SW-007** No persisted application state (Data storage).
- **SW-008** Gate: `node tools/verify.mjs`, six steps, counted zero/zero, no
  message suppression (NFR-QA-001).
- **SW-009** Envelope: four thresholds CONFIRMED as stated, measured on the
  pinned reference machine; measurement scope for MEM-001 = process tree.
- **SW-010** Out of scope: installers-formats/channels/auto-update
  (Q-005-deferred), all Q-006 extras, JS syntax highlighting in v1.
