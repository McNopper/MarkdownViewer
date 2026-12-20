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
  re-disposed Q-005 — and, in this post-verdict round, the owner's O8 amendment
  (US-006/US-007, FR-012/FR-013/FR-014, AC-017/AC-018/AC-019, the re-disposed
  Q-006) and O9 (constraint **C-005**, free/open-source components only, with
  its inventory-and-gate oracle) — and, re-read for this document's
  re-verification, the owner's O10 (FR-015 drag-and-drop; FR-001's in-app
  mechanism pinned to the native single-file dialog), O11 (FR-016 fullscreen)
  and O12 (constraint **C-006**, architecture diagrams as mermaid source in C4
  notation): O10 lands in the External interfaces table below, O12's gate
  question is answered under Verification gate, and O11 moves nothing here —
  fullscreen is window state only: no interface, no number, no decision of
  this stage's. This document never restates requirement text
  as its own;
  requirement ids (`FR-…`, `NFR-…`, `Q-…`, `AC-…`) are citations back to that
  file, which remains authoritative for *what* and *why*.
- **Related:** `docs/requirements.md` (upstream), software-architecture stage
  (downstream), `test-software-system` (verification of this stage's wiring).

Evidence labels used below: **[measured]** = read from this dev machine during
this stage; **[known]** = established fact from vendor documentation /
long-standing public benchmarks carried in the author's knowledge (the original
stage run had no network access, so such figures are *not* re-verified here —
the gate turns the load-bearing ones into measurements; the post-verdict O8/O9
round did have network and re-read its licensing facts live, carrying their own
**[verified]** label in that subsection); **[estimate]** = the
author's projection for this workload, explicitly not a citation.

## Overview

MarkdownViewer is a desktop viewer that opens a local Markdown file and shows
it rendered — GitHub-flavoured Markdown with mermaid diagrams and KaTeX math —
on Windows, Linux and macOS from one source tree. The system is a **Tauri 2
application**: a small **Rust shell** (window, file intake, file reading,
watching, Markdown parsing) hosting the OS's **system webview** as the render
surface, where bundled, offline **mermaid.js** and **KaTeX** assets turn
diagram fences and math delimiters into images and formulas. The reader can
find text inside the open document, copy content out of it, and pick a dark,
bright or system-following skin (O8: FR-012/FR-013/FR-014) — and every
component the project selects, builds with, bundles or ships is free and open
source (O9: C-005). The stack is chosen for the owner's priorities in order:
*load and rendering speed is key* (O4) → one codebase for three platforms
(O1/O2) → zero-error, zero-warning lint gate (O5) → default-handler OS
integration (O7), with C-005 as a hard floor on all of them.

## Major Parts

| # | Part | Responsibility | Requirement coverage |
|---|---|---|---|
| P1 | **App shell (Rust, Tauri runtime)** | Window + lifecycle, argv/path intake at cold start, native open-file dialog, read-only file access, process exit — whose newest trigger since O43/FR-040 is the File → Exit menu arm (still shell-side: no message, no capability). No logic beyond orchestration. | FR-001, FR-006, FR-009, FR-011, FR-040 |
| P2 | **Markdown core (Rust library)** | Parse a document: GFM + footnotes + `$…$`/`$$…$$` math via pulldown-cmark → self-contained HTML payload with mermaid/math placeholders; containment for unreadable files and malformed fragments. Unit-testable headlessly. | FR-001, FR-004, FR-005, FR-006, FR-007 |
| P3 | **Render surface (system webview)** | Display the HTML/CSS; run bundled mermaid.js on diagram fences and KaTeX on math placeholders; per-block error badges when a diagram/expression fails; host the O8 affordances — find (FR-012), skins (FR-014), the copy surface (FR-013) — per the feasibility note below. | FR-001, FR-003, FR-004, FR-005, FR-007, FR-012, FR-013, FR-014 |
| P4 | **Refresh pipeline** | File watcher (debounced) → re-read → P2 re-parse → IPC → repaint; also the explicit re-open path. Since O41's tabs (FR-038): ONE debounced watch per OPEN TAB — a change re-renders ITS tab (background tabs included, the active tab never stolen), and a closed tab's watch is released. | FR-002, FR-038, NFR-PERF-002, Q-002 |
| P5 | **Association & packaging layer** | Per-OS `.md` handler registration material — the shipped owner-run script pair (`registration/register.ps1` / `unregister.ps1`, FR-010) for Windows, Linux/macOS mechanics undecided (O32: no bundler declaration) — plus the per-OS named deliverable (portable executables, FR-009); packaging = build/bundle configuration, no installer (O32). | FR-008, FR-009, FR-010, Q-005 |
| P6 | **Verification gate tooling** | One driver script that runs build + lint + tests, counts diagnostics, enforces zero/zero, and enforces the C-005 license policy over both dependency trees (Cargo + npm). | NFR-QA-001, AC-014, C-005 |

Parts are responsibilities, not folders — the physical layout (a Cargo project
plus a static `frontend/` asset tree) is an organizational choice inherited by
the architecture stage, per the skill's rule that package layout is not the
system decomposition.

### O8 feasibility note (FR-012 / FR-013 / FR-014) — where the new features run

All three O8 features run **inside the webview, on content that is already
loaded**; none adds an external dependency to the stack and none changes the
six parts above:

- **FR-012 search** = find over the **rendered DOM**: a webview-local
  TypeScript find over the displayed text implementing FR-012's four elements
  (query box, match indication, count, next/previous). No search library, no
  Rust change, no new component — plain frontend code for gate command 5 to
  lint: no new *command* is needed for it, but command 5's config first had to
  be extended to TypeScript (config change plus a `typescript-eslint` parser —
  see the O8 gate-coverage note below; that extension has since landed with
  T-005's gate-gap round).
- **FR-014 skins** = **CSS custom properties + `prefers-color-scheme`**
  (webview-local): the three skins are a variable set over the payload already
  on screen, and *system* follows OS preference changes live. No new
  dependency; the skin selection *is* one of FR-025's persisted values — the
  settings record's `skin`, written by `settings.rs` beside `layout` — so
  SW-007 is narrowed, not standing: "these view settings persist (FR-025),
  and SW-007 is narrowed accordingly — everything else stays session-only"
  (requirements:511), the extent fixed by design: exactly three remembered
  values (skin, layout, zoom), nothing else.
- **FR-013 copy** = the webview's clipboard surface (selection-copy already
  exists on rendered text; the per-block controls emit text or image payloads).
  The **mechanism** — the webview's own clipboard API versus a Tauri clipboard
  plugin (a Rust dependency plus a capability declaration) — is
  **architecture's decision, not this stage's**: this stage fixes only that
  whichever mechanism is chosen must satisfy C-005 (free/open source) and pass
  gate command 6's license check over both trees. See `docs/architecture.md`.

## Stack selection (AC1 + AC6)

### The hard fact first

**Mermaid and KaTeX are JavaScript libraries that require a DOM.** mermaid
performs SVG layout with browser APIs (`getBBox`, SVG DOM, `document`); KaTeX
produces HTML/MathML with DOM measurement. Neither can run "natively" — any
stack that promises FR-003/FR-004/FR-005 must host **a JavaScript engine inside
a browser-grade DOM** on all three OSes (FR-008: one source tree). The
selection question is therefore not *whether* a web engine appears, but *how*
it appears: bundled (heaviest) or system-provided (lightest), and how well each
candidate supports FR-010's default-handler integration — O32 fixed that
association as the standalone owner-run scripts, with no packaging story
(Q-005 closed).

### Criteria (from the requirements + AC6)

C1 FR-003/004/005 feasibility (JS + DOM on 3 OSes) · C2 performance budgets
NFR-PERF-001/002/003 + NFR-MEM-001, weighed against the owner's "speed is key"
as tiebreaker · C3 single build definition, one source set (FR-008) · C4
per-OS deliverable names (FR-009) · C5 zero-errors/zero-warnings lint
ecosystem, enforceable as a *counted* gate (NFR-QA-001) · C6 **OS integration
(AC6)**: (i) file-association mechanisms on all three OSes, (ii) launch with
file path, (iii) what delivers "set as default markdown
viewer" — all **from one build** · C7 **licensing (C-005/O9)**: every
component the stack selects, builds with, bundles or ships is free and open
source, enforced as a gate (checked in the licensing section below; the
platform webview sits outside the boundary per requirements' reading).

### Candidate comparison

| Candidate | C1 mermaid+math | Cold start (window+first paint) | Idle RSS (proc. tree) | Deliverable size | C3/C4 one build, named artifacts | C5 lint gate | C6 OS integration (association / path / deliverable) | Verdict |
|---|---|---|---|---|---|---|---|---|
| **Tauri 2** (Rust + system WebView2/WKWebView/WebKitGTK) | ✅ real browser engine (the OS webview) | **0.15–0.5 s [estimate]**; system webview is already on disk, no engine load of our own | ~150–300 MB [estimate] (browser+GPU+renderer children) | ~5–20 MB app + ~3–10 MB installer [known: Tauri's published positioning vs Electron's ~50–100 MB; own figure is estimate] | ✅ one Cargo project + one `tauri.conf.json`; `tauri build` names the `.exe` / binary / `.app` | ✅ clippy `-D warnings`, rustfmt, eslint, cargo-deny — all strict-mode, all offline-capable | ✅ **best of all candidates**: `bundle.fileAssociations` in the *same* config declares `.md` for Windows (registry verbs via installer), macOS (`CFBundleDocumentTypes`) and Linux (`.desktop` `MimeType`) [known: Tauri bundler feature, not re-verified]; argv path at cold start ✅; single-instance forward via `tauri-plugin-single-instance` [known] | **WINNER** |
| **Electron** (Node + Chromium) | ✅ (bundles Chromium) | **0.4–1.0 s [estimate]**, warm-cache literature ~0.3–0.8 s [known: public hello-world benchmarks] | ~150–350 MB idle [estimate]; Chromium baseline + ours | ~85–110 MB Windows zip [known: Electron release archives]; hundreds of MB installed | ✅ one build, `electron-builder` names artifacts per OS | ✅ eslint `--max-warnings=0` excellent; Node side needs its own gate | ✅ associations possible (`electron-builder` fileAssociations for win/nsis, mac CFBundleDocumentTypes, linux desktop entry) [known]; argv ✅ | **loses C2** heaviest startup, heaviest RSS on MEM-001, ~10× deliverable — fails the owner's speed priority on every axis it can lose |
| **Avalonia/.NET + embedded webview** | ⚠️ only via a **third-party** WebView control (no first-party cross-platform webview in Avalonia) | ~0.2–0.6 s [estimate] (self-contained .NET + webview child) | ~150–300 MB [estimate] | ~40–90 MB self-contained publish [estimate] | ⚠️ one csproj, but the webview control is a separate dependency per-OS with uneven maturity | ⚠️ analyzers can be `-warnaserror`, but zero-warning needs curation of StyleCop/CA rules; workable, more knobs | ⚠️ association = hand-rolled per OS (Avalonia has no bundler story); path ✅ | **loses C1/C6 robustness**: the one component FR-003 and FR-010 hinge on is not first-party; on this machine `dotnet` exists **without any SDK [measured]** |
| **Qt 6** (Quick + WebEngine or WebView) | ✅ with WebEngine (bundled Chromium); ⚠️ with Qt WebView (system) — Linux adapter weak/immature [known] | WebEngine 0.5–1.5 s [estimate]; system-webview path uneven | WebEngine ~300–600 MB [estimate] | ~100–200 MB with WebEngine [estimate] | ⚠️ one CMake/QML tree, but per-OS deployment tooling (`windeployqt` etc.) and LGPL dynamic-linking obligations | ⚠️ qmllint/qmlformat fine; C++ zero-warning achievable but the toolchain is heavier | ⚠️ possible (qRegisterResourceSystem + manual registration) but no first-party one-config association story [estimate] | **loses C2 + C6**: heavy engine, licensing/deploy complexity, no bundled association mechanism |
| **Flutter** (Dart + platform webview) | ⚠️ desktop webview is **not first-party**: Windows via third-party `webview_windows`, Linux via third-party WebKitGTK wrapper, macOS official [known] | ~0.3–0.8 s [estimate] | ~150–300 MB [estimate] | ~20–50 MB [estimate] | ✅ one tree builds 3 OSes | ✅ `flutter analyze` strict mode is solid | ⚠️ no first-party association/bundling story for desktop; manual per-OS work | **loses C1/C6**: the webview (the part mermaid depends on) is third-party on 2 of 3 OSes |
| **Genuinely native: egui (pure Rust)** | ❌ **cannot render mermaid as required — stated plainly:** mermaid needs a JS engine *and* a browser-grade DOM (`getBBox`, SVG DOM). egui has neither. Math *could* be approximated only by running KaTeX inside an embedded JS engine and then displaying its HTML — which requires an HTML renderer we do not have (egui renders widgets, not arbitrary HTML). So FR-003 is out of reach without embedding a browser engine, at which point the app *is* a Tauri app with extra steps. | 0.05–0.2 s [estimate] | 30–100 MB [estimate] | 2–10 MB [estimate] | ✅ | ✅ clippy | ❌ no bundler, all association material hand-written ×3 | **rejected on C1** — the honest number: best startup/RSS, infeasible on the owner's central feature (O3) |

C7 (O9 licensing) is not a column above because it eliminates **no** candidate —
every one of them is FOSS-licensed — so it is scored per candidate in the
licensing section immediately below instead.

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
3. **AC6 / O7 — default viewer from one build:** Tauri's bundler *can* take
   `bundle.fileAssociations` **once** in `tauri.conf.json` and emit the
   Windows shell registration (installer), the macOS `CFBundleDocumentTypes`
   (in the `.app`'s `Info.plist`) and the Linux `.desktop` `MimeType` line
   [known]. No other candidate has a single-declaration, three-OS association
   story — and O32 keeps the capability while shipping none of it: no
   installer is built, and the `.md` association is the standalone
   owner-run script pair (FR-010). Path-at-launch (FR-011) is plain `argv` in Rust [measured-available:
   std process args] — no dialog is shown because the shell path is intake, not
   the dialog path.
4. **NFR-QA-001 counted zero-diagnostics:** `cargo clippy -- -D warnings` and
   `cargo fmt --check` are deterministic, exit-code-honest, offline; eslint
   covers the frontend's JS **and TypeScript** with `--max-warnings=0` (its
   `*.ts`/`*.tsx` extension — config + parser — landed with T-005's gate-gap
   round); `cargo deny` covers the Rust supply chain and step 6's npm
   inventory SHALL cover the JS tree — both trees' licenses against one
   approved list (gate section). Strictness is a flag, not a fight.
5. **FR-009:** `tauri build` produces `MarkdownViewer.exe` (Windows), the
   `MarkdownViewer` binary (Linux) and `MarkdownViewer.app` (macOS) natively
   from the same config [known].

**Costs accepted (honest ledger):** Rust toolchain had to be installed on the
reference machine (it was **absent** when this stage measured it —
`cargo`/`rustc` absent, Node v24.22.1/npm 11.19.1 present **[measured]**; a
one-time setup prerequisite, since taken: `cargo`/`rustc` 1.100.0 present
**[measured at status pass]**, the prerequisite resolved by T-005's AC1);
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

### Licensing re-validation (C-005 / O9) — the winner still passes

*Evidence for this subsection: license fields marked **[verified]** were read
live from the components' public registry metadata (crates.io API,
registry.npmjs.org) during this post-verdict round on this dev machine — direct
reads, not recall; unmarked license facts are **[known]**.*

Inventory of every component this stage **selects**:

| Component (tree) | Role | License | Evidence |
|---|---|---|---|
| `tauri`, `wry`, `tauri-plugin-single-instance` (Cargo) | shell, system-webview wrapper, single-instance plugin | `Apache-2.0 OR MIT` | [verified] |
| `pulldown-cmark` (Cargo) | Markdown parser (P2) | `MIT` | [verified] |
| `notify` (Cargo) | debounced file watcher (P4) | `CC0-1.0` | [verified] |
| `serde` (Cargo) | IPC contract serialization (design D6) | `MIT OR Apache-2.0` | [verified] |
| `mermaid` (npm) | diagram rendering (P3), bundled offline | `MIT` | [verified] |
| `katex` (npm) | math rendering (P3), bundled offline | `MIT` | [verified] |
| `@tauri-apps/api` (npm) | webview ⇄ shell API surface | `Apache-2.0 OR MIT` | [verified] |
| `eslint`, `@eslint/js`, `globals` (npm) | gate command 5 | `MIT` | [verified] |
| `typescript` (npm) | frontend build (design's TypeScript mirror) | `Apache-2.0` | [verified] |
| frontend bundler, `tauri-plugin-clipboard-manager`-class plugin if architecture picks one, and **every transitive entry of `Cargo.lock` + `package-lock.json`** | build / runtime | not hand-enumerated here — the gate checks the complete trees as sets: Cargo-deny for Cargo, the step-6 npm inventory for JS (decided in the gate section; implemented in `tools/verify.mjs` since T-005's gate-gap round) | gate command 6 |

**Every license in the table is on the approved free/open list recorded in the
gate section, so C-005 holds for the selected set** — and it keeps holding for
dependencies not yet pinned (runtime npm assets arrive with implementation; the
lockfiles are the complete inventory, so nothing can enter a tree unseen by the
gate section's checks — the npm half of which is decided there and has run in
the gate driver since T-005's gate-gap round). The build toolchains (Rust,
Node/npm) are themselves free/open [known] and are build-time infrastructure,
not shipped components.

**The platform-webview boundary.** WebView2 (Windows), WKWebView (macOS) and
WebKitGTK (Linux) are platform-provided: the deliverables do not select, build
with, bundle or ship them — Q-001 treats their presence as an OS floor. This
stage **agrees** with requirements' C-005 boundary reading as stated — and for
requirements' stated reason: the reading is **chosen on practicality, not as
the sole option** (the OS-provided webview is not ours to select or ship, the
platform itself is not ours to choose). Requirements also acknowledges the
stricter project-scoped variant rather than dismissing it — exclude the
platform itself, hold every runtime dependency of ours to the constraint, and
bundle a FOSS webview (a CEF- or QtWebEngine-class engine) instead of the
OS-provided one — and that variant satisfies O1 just as well, at the cost of a
webview we bundle and ship ourselves; it is a real alternative the owner may
prefer, and taking it would simply be requirements' interpretation overturned.
This stage takes the boundary reading (Q-001's floors ride on it) and records
the stricter variant as live and O1-compatible — nothing here forecloses it.
Its one stated consequence binds us: if MarkdownViewer's **distribution**
ever requires *us* to **redistribute** a platform runtime (a WebView2
Evergreen bootstrapper), that piece becomes a shipped component under C-005 —
which is not free/open — and there is no installation media today: O32
removed the installer, the deliverable is the portable executables of
FR-009, so nothing redistributes a runtime *were that ever to change* — the
non-redistributing paths (runtime already present [measured] on the
reference machine) or escalation to requirements would then apply.

**Ranking check — does O9 move any loser or the winner? Checked, not
assumed:**

- **Tauri (winner):** all selected components FOSS ✓ — SW-001 stands.
- **Electron:** Electron is `MIT` and Chromium BSD-class [verified for Electron;
  Chromium BSD-3-Clause [known]] — FOSS, so O9 does *not* disqualify it; it
  still loses C2 exactly as before.
- **Avalonia:** MIT [known] — FOSS; ranking unchanged, still loses C1/C6.
- **Qt 6:** the open-source edition is LGPL [known] — *is* open source, so O9
  does not newly disqualify it; its LGPL dynamic-linking obligations were
  **already** recorded as a rejection factor, and this stage's copyleft policy
  (gate section) treats that same obligation class as a cost. Still loses
  C2 + C6 — unchanged.
- **Flutter:** BSD-3-Clause [known] — FOSS; still loses C1/C6.
- **egui:** `MIT OR Apache-2.0` [verified] — FOSS; still infeasible on C1.

**Result: O9 changes no ranking and not the winner** — every candidate was
already FOSS-licensed, so the constraint separates none of them; what O9
changes is enforcement (both trees gate-checked below), not selection.

## OS integration (AC6, FR-010 / FR-011) — what the winner delivers

Decided mechanism classes (exact registration wiring is architecture's to
detail; the *class* is fixed here):

- **Windows:** `.md` association written as a shell verb in the registry via
  the shipped owner-run script pair `registration/register.ps1` /
  `unregister.ps1` (FR-010 — build-plane, HKCU user scope, no admin rights
  needed; agents never execute registration; the pre-O32 bundler emitter
  `bundle.fileAssociations` left the config with the installer cut,
  O32/T-067).
  User makes it *default* via "Open with → Always" (or the registry `ProgId`
  default) — OS-owned UI, per FR-010's oracle.
- **Linux:** FR-010's named mechanism class is a `.desktop` entry carrying
  `MimeType=text/markdown;text/x-markdown;` — **mechanics UNDECIDED** at
  system/architecture today: only the Windows script pair ships, and the
  bundler's `fileAssociations` emitter left the config with the installer cut
  (O32/T-067), so how that entry is produced is not yet chosen. The *default*
  is a user action — `xdg-mime default
  MarkdownViewer.desktop text/markdown` — because Linux gives no app the right
  to self-appoint default. FR-010's wording ("user SHALL be able to make it
  the default") is exactly this.
- **macOS:** FR-010's named mechanism class is `CFBundleDocumentTypes` inside
  `MarkdownViewer.app`'s `Info.plist` — **mechanics UNDECIDED** at
  system/architecture (same cut: no bundler association emission ships);
  Launch Services registers the bundle on
  first launch; user sets default via Finder → Get Info → Open with → Change
  All.
- **Launch with path (FR-011):** cold-start `argv` carries the file path on
  all three OSes **[measured-feasible: standard process argv]**; the viewer
  opens it directly with no dialog. Delivering a path into an *already
  running* instance (second double-click) is feasible via
  `tauri-plugin-single-instance` [known] — **single-instance vs new-window
  policy is explicitly architecture's call**; this stage only confirms the
  stack can receive the path either way. *(Fixed at requirements level since
  O41, quoted the way it stood: "policy is explicitly architecture's call" —
  the policy is now requirement text: the running instance serves the launch
  as a NEW ACTIVE TAB and never a second window, FR-002/FR-038(c); the
  stack row above still stands.)*
- **Packaging scope (Q-005, re-disposed per O32):** **no packaging story** —
  the executables are sufficient (owner verbatim), so no packaging or
  installation step participates in the association (FR-010). What must exist
  for "set as default markdown viewer" is the standalone owner-run
  registration script pair (FR-010); installer *format*, distribution
  channels, package-manager packages and auto-update are **closed, not
  deferred** (requirements' Q-005: NOT NEEDED), and no downstream stage needs
  them to build, test or ship FR-009's portable artifacts.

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
| Toolchains | Node v24.22.1, npm 11.19.1, PowerShell 7.7.0 **[measured]**; Rust **not installed** when measured (setup prerequisite) **[measured]** — installed since (`cargo`/`rustc` 1.100.0 **[measured at status pass]**, T-005's AC1) |

All four thresholds below are measured **on this machine, on Windows**. FR-008
build-success and FR-009/FR-010 per-OS checks run on their own platforms; the
perf *numbers* have exactly one home, here.

### Threshold dispositions

| Threshold | Provisional value | Disposition | Justification (stack-relative) |
|---|---|---|---|
| **NFR-PERF-001** first render, 1 MB | 2.0 s | **CONFIRMED** | Tauri cold start 0.15–0.5 s [estimate] + pulldown-cmark parse of 1 MB in tens of ms [estimate] + one webview layout pass with one mermaid block and KaTeX — lands ~1.0–1.5 s [estimate], i.e. real headroom while still failing a slow-start stack (Electron, Qt WebEngine). Applies unchanged to FR-011 association launches (same pipeline, no dialog). If the gate's fixture run breaches it, the number goes back to requirements — it is not quietly loosened here. |
| **NFR-PERF-002** re-render, 100 KB | 300 ms | **CONFIRMED** | Watcher debounce **100 ms** (this stage's decision, counted *inside* the budget) + re-parse [estimate: single-digit ms] + HTML swap + repaint [estimate: tens of ms] ⇒ ~120–200 ms total [estimate]. Both trigger paths (file-watch and manual re-open) must satisfy the same 300 ms. |
| **NFR-PERF-003** startup responsiveness | 1.5 s | **CONFIRMED** | Shell window + system webview init 0.2–0.6 s [estimate] for an empty viewer — roughly 3× headroom; anything above it would indicate a heavy runtime, which is exactly what this selection filtered out. Also governs FR-011 cold launches. |
| **NFR-MEM-001** 10 MB doc | 512 MB → **1,600 MiB** (re-scoped by requirements at T-018, 2026-11-27) | **CONFIRMED — with measurement scope pinned; BOUND RE-SCOPED AT T-018 after the T-016 breach (escalation rule kept)** | **Scope (this stage's clarification, applied to the oracle):** peak RSS summed over the **MarkdownViewer process tree** (main process + the webview child processes it owns) — measuring only the main process would game the metric, since the renderer is where a 10 MB document's DOM lives. **Escalation record (2026-11-27):** the breach this note anticipated HAPPENED — T-016 measured whole-run process-tree peaks of 1494.7 / 1533.3 / 1523.6 MiB (stable 1381–1401) against the then-512 MB number, and the reviewer's probes pinned the split: idle tree ≈ 352 MiB with no document open, so the ≈ 1.0–1.15 GB above it is doc-driven, not a leak (`fixtures/10mb.md` carries 1,129 mermaid fences + 1,080 `$$` blocks — the honest cost of 1,129 rendered SVGs). It escalated to requirements exactly as ruled — never a silent adjust — and requirements re-scoped MEM-001 at T-018: the bound is now **1,600 MiB** process-tree peak, with the idle baseline (≈ 352 MiB) and the doc-driven delta stated and the premise corrected; **docs/requirements.md → NFR-MEM-001 is the single source for the current number** (the former "stays 512 MB" stood until this escalation). **This remains the tightest of the four budgets for a webview stack**, and the rule itself is unchanged: the test stage measures it honestly and any breach escalates to requirements, not to a silent adjust. |

No threshold was adjusted by this stage's amendments; the owner's "speed is
key" was the tiebreaker in every CONFIRMED judgment above. Dated scope
(2026-11-27): ONE threshold has since moved — NFR-MEM-001, 512 MB → 1,600 MiB
at T-018 — and it moved **through the escalation path this document itself
prescribes** (T-016's breach escalated to requirements, which re-scoped the
bound on the measured facts), which is the rule working as written, not a
silent adjust; the other three thresholds stand unchanged.

### Amendment impact (O8) — the four thresholds do not move *by amendment*
*(dated scope, 2026-11-27: the one later move — NFR-MEM-001, 512 MB → 1,600
MiB at T-018 — went through the escalation path instead, see the
threshold-dispositions row above; the rule itself stands)*

FR-012/FR-013/FR-014 introduce **no new numbers** (requirements says so
explicitly) and move **no confirmed threshold**, for a structurally statable
reason: all three run **webview-local on already-loaded content** — skins are a
style-variable switch over the payload already on screen (no file or parse work
added), copy fires only on a user action (outside both measured windows), and
search reads the displayed text that FR-001 already put in the DOM.

The one place honesty is required is **search over the 1 MB fixture**, where
requirements' non-regression contract is the binding text: NFR-PERF-001 and
NFR-PERF-002 SHALL still hold **with the find feature present** (AC-010/AC-011
run unchanged; AC-017 asserts exactly this). What must therefore be true of the
implementation — the mandate architecture inherits:

1. **PERF-001 (2.0 s first frame):** no find work sits on the first-frame
   critical path — the match index over the 1 MB document's displayed text is
   built lazily (on first find invocation) or cheaply enough that the first
   fully rendered frame still lands ≤ 2.0 s with the feature present.
2. **PERF-002 (300 ms re-render):** a refresh does not re-walk the whole 1 MB
   text synchronously inside the 300 ms window — a stale index is invalidated
   and rebuilt on demand (or rebuilt incrementally with the swapped DOM), so
   the measured refresh path is unchanged with search present.
3. **MEM-001 (1,600 MiB — bound re-scoped at T-018):** any index is one small additional structure over
   already-counted text and must not duplicate the document (the single-DOM
   mandate, trade-off 1), keeping the process-tree peak in budget.

Skins and copy carry no fourth risk: no new budget applies to them and none is
measured. **If any of the three statements fails at test time, the number goes
back to requirements — thresholds are not moved here.** O9 moves no number
either: it constrains which components may sit in the trees, not how long
anything takes, and every selected component already qualifies (licensing
section above).

## Resolved open questions (AC3)

| Question | Decision | Rationale |
|---|---|---|
| **Q-001** OS floors | **Windows 10 1809+ (x64, WebView2 Evergreen required** — present by default on Win 11 and most Win 10; where it is absent nothing in the deliverable installs it (O32: portable executables — no installer/first-run step exists), and C-005's boundary clause governs any hypothetical future redistribution (see the licensing section) — plus macOS 12+, Linux x86_64 with glibc and WebKitGTK 4.1 available (Ubuntu 20.04+, Debian 11+, Fedora 34+ class) | Floors = where the required system webviews exist and the OSes are still supported; all three are decisions this stage owns because they fix FR-008/FR-009's build matrix. |
| **Q-002** auto-reload | **DECIDED: automatic file watching.** The watcher (Rust `notify`-class, **100 ms debounce**, replaces/renames handled) re-renders the current document on disk change within NFR-PERF-002's 300 ms; explicit re-open remains available. *Amended by O41, quoted old → new:* "FR-002 (switching documents) is untouched — the watch only ever refreshes the *currently displayed* path … opening a *different* file still replaces the view through the normal open path." *New (from here on):* since FR-038 (tabs) the watcher holds ONE debounced watch per OPEN TAB — a change refreshes its own tab (background tabs included) within the same NFR-PERF-002 window per tab — and opening a different file opens a NEW ACTIVE TAB through the normal open path (FR-002 as amended; the tab set is session state, never persisted). | PERF-002 exists precisely for a change trigger; a viewer that must be manually re-opened after every editor save fails the owner's speed intent. FR-002's honesty since O41: an open never discards the displayed document — it lands beside it as a tab; every threshold stays as pinned (no new number). |
| **Q-003** offline assets | **DECIDED: fully offline.** mermaid.js, KaTeX + its fonts are pinned as npm dependencies at build time and copied into the bundled assets; the runtime **denies network capability** (no HTTP scope in the Tauri capability config) — the app never fetches at render time. | Deterministic ≤2.0 s first render with no network in the loop; hermetic test oracles; air-gap correctness; supply chain pinned once, in `package-lock.json`. |
| **Q-004** Markdown dialect | **DECIDED: GitHub-flavoured Markdown** — GFM tables, strikethrough, task lists + footnotes + `$…$`/`$$…$$` math — as implemented by pulldown-cmark's extension set (which also emits native math events, feeding KaTeX without string hackery). Plain-CommonMark documents must render identically (GFM ⊇ CommonMark) — fixtures cover both. | GFM is what real READMEs and docs use; one dependency gives the whole answer; fixtures and test expectations derive from this decision. |
| **Q-005** packaging scope | **RE-DISPOSED per O32:** the packaging story is **NOT NEEDED** — the executables are sufficient (owner verbatim), so the `.md` association rides the standalone owner-run scripts (FR-010), not packaging; no installer format, distribution channel, package-manager packaging or auto-update is required *or* deferred — closed, not parked at architecture (requirements' Q-005 is the authority; its superseded pre-O32 framing is kept there in full, quoted in short here: "association registration material is **required** and ships with every platform's deliverable … **DEFERRED to architecture, with reason:** installer format (NSIS vs MSI), distribution channels, package-manager packaging, auto-update"). | Reconciles AC3 with AC6: deliverable = FR-009's portable artifacts; association = FR-010's build-plane scripts, with no packaging step. |
| **Q-006** nice-to-haves | **RE-DISPOSED per O8:** the theme item is now **REQUIRED** — dark, bright and system skins, derived as **FR-014** (owner O8), so it is no longer a nice-to-have and no longer out of scope. **Still out:** TOC sidebar, PDF export and recent-files list — any of them needs a new requirement (C-003) before implementation touches it. | Reconciles AC3 with the O8 amendment, mirroring requirements' Q-006 re-disposal. The remaining extras would also drag in state persistence (recent files) that this stage deliberately does not create; the theme's skin is remembered per FR-025 — one of SW-007's three narrowed values — so SW-007 is narrowed accordingly and everything beyond those three values still does not persist. |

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
| 6 | Supply chain | `cargo deny check licenses bans sources` | any finding ⇒ counted as error (advisories are **not** gate-scanned — they belong to the online *advisory-scan* runbook step below, decided T-006); **plus an npm license inventory that SHALL run inside this same step of the driver — no seventh command — counted the same way (decision + policy below; implemented in `tools/verify.mjs` since T-005's gate-gap round)**; **plus a CREDITS freshness check inside this same step (DS-024, since T-046's menu/About round — still no seventh command): `tools/verify.mjs` regenerates the About credits in memory (`tools/gen-credits.mjs` over the manifests + both locks) and compares them with the committed `src-tauri/credits.txt`, and treats an input newer than that file as the staleness tell — stale or mismatched ⇒ counted error(s) in this step, the step's report naming the remedy (`node tools/gen-credits.mjs` / `npm run build`)** |

**Advisory scan — a named, online, NON-GATE runbook step (mechanism decision,
T-006).** The six commands check properties of the **committed tree**; an
advisory check compares that tree against an **external database that moves**,
so it deliberately does not join the counted gate. The procedure — which is
what the old "advisory-DB step … online-extended, not part of the offline
core" phrase pointed at without existing — is now stated, exactly:

- **Commands (network required):** `cargo deny check advisories` (cargo-deny
  fetches `https://github.com/RustSec/advisory-db` on **every run**; measured
  2026-11-27 on this machine: online ⇒ `advisories ok`, exit 0, zero findings
  on the current Cargo tree; a dead network ⇒ `ERROR failed to fetch advisory
  database …`, exit 1 — an honest failure; cargo-deny's `--offline` flag skips
  the fetch and trusts whatever local DB clone exists, so the verdict then
  rides on when *this machine* last synced — a runbook-mode choice, never a
  gate-stable one) and `npm audit` (registry bulk
  endpoint over the resolved `package-lock.json` tree, **dev + prod**
  dependencies — the default, deliberately not `--omit=dev`; measured same
  day: online ⇒ findings reported, exit 1; network-down ⇒ `npm error audit
  endpoint returned an error`, exit 1; `npm audit --offline` ⇒ **exit 0
  reporting "found 0 vulnerabilities" — a false green**, which alone disqualifies
  it from ever sitting inside the gate).
- **Cadence:** at least **weekly**, on **every `package-lock.json` /
  `Cargo.lock` change**, and **before every release cut**; the run's output
  (counts + advisory ids) is recorded as evidence on the active ticket or the
  release checklist.
- **Verdict policy (severity floor):** **high or critical in either tree ⇒
  fix or escalate before merge/release; moderate/low ⇒ may be accepted only
  with a written, per-finding rationale recorded together with the run's
  evidence** — never a silent skip, in the same spirit as the no-suppression
  rule below (the floor is a policy declared up front here, not a
  message-text filter).
- **Why this stays out of the six (the decision, vs wiring it in):** inside
  the driver, a network-down run would fail the whole gate — contradicting
  the prerequisites below, which promise the gate runs offline after setup —
  and the only fallback (an offline-skipped or `--offline` run) passes
  **scanning nothing** (the measured false green above): a silent hole in a
  counted gate. Even a fully networked gate run would have a verdict that
  *ages* — the same commit turns red the day a new CVE lands — so exit status
  would depend on wall-clock and network instead of the committed tree,
  against NFR-QA-001's counted-zero being a pure property of the tree and
  against SW-008's six-command structure (a seventh command needs an explicit,
  reviewed gate change; this is not one — note command 6's npm inventory
  avoided exactly that bar by needing no external service, which advisories
  cannot do).
- **Known accepted state at T-006 (quoted — `npm audit` post-state after
  `typescript-eslint` 8.74.0):** `2 low severity vulnerabilities` —
  `katex` 0.11.0–0.18.1 (`GHSA-238p-pmpm-9mq7`, "Existing prototype pollution
  can bypass trust restrictions"; the fix installs `katex` ≥ 0.18.2 as a
  **breaking change**) and `mermaid` (flagged only as "Depends on vulnerable
  versions of katex"). **Accepted with rationale:** both are *low*; they sit
  in the bundled runtime assets whose bump changes shipped behavior — an
  owner/asset decision outside this ticket's lane — so they are held at the
  floor's written-acceptance side, re-evaluated at each runbook run. The
  former **7 moderates** are **resolved, not accepted**: one advisory
  (`minimatch`, `GHSA-g3hv-75wg-m249`, DoS via globparts amplification)
  counted across the `typescript-eslint` 8.56.0 dev chain; the pin moved to
  8.74.0 with the reviewed `BlueOak-1.0.0` admission below and the moderate
  count went **7 → 0**.

**Embedding freshness SLA (P1 item 4 / FR-049, 2026-12-20) - "always current
embeddings" as a PROMISE, not luck (no updater by purpose).** The subject is
the bundled runtime assets - `mermaid`, `katex`, `highlight.js` - whose
versions are now **named at the top of About** (`Bundled engines: ...`,
generated from the locked tree by `tools/gen-credits.mjs` and kept honest by
command 6's regenerate-and-compare: the version the dialog shows IS the
version the lock resolved, never a hope). The promise has three named legs:

- **Visibility (shipped):** the About line above - the shipped truth, in the
  dialog, on every platform build.
- **Automation (shipped):** `.github/dependabot.yml` - the established
  solution (GitHub's built-in dependency PRs; no external service, nothing
  published) - bumps npm weekly and Cargo monthly, each PR gated by the
  six-command CI before it can merge.
- **Cadence + verdict (runbook, online - the advisory scan's sibling):**
  `npm outdated` joins the weekly online run; at **every release cut** the
  bundled engines SHALL be at the ecosystem's current stable or the gap
  SHALL carry a written, per-engine rationale in the release notes (the
  same written-acceptance discipline as the advisory floor). A gap older
  than one release cycle escalates to the owner - freshness drifts only by
  decision, never by neglect. (Re-evaluation note, 2026-12-20: the known
  accepted `katex` advisory `GHSA-238p-pmpm-9mq7` above is **discharged**
  by the 0.19.1 bump of v0.9.0 - the fix landed in 0.18.2.)

**No suppression rule (NFR-QA-001):** the counting driver has **no
message-text allow-list** - a diagnostic is never ignored by content. The only
exclusions are *path scopes declared up front* in the tool configs: vendored
third-party assets (`mermaid.min.js`, `katex/…` dist files copied by the
build) and `node_modules/` are third-party code, never project lint targets —
they are governed by the pinned `package-lock.json` instead, not silenced.
They are **not** out of scope for licensing: the npm inventory below *SHALL
read* that same locked tree, so "not linted" never means "not license-checked".

**Approved free/open-source license list (C-005 / O9 — the policy this stage
records; requirements deliberately defined none).** One list, recorded once
here, carried in two mechanisms:

- **Cargo tree → `deny.toml` `[licenses] allow`** (the scaffolded config
  mirrors this list; a change to either side is a visible policy diff, never
  a quiet drop): `MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`,
  `BSD-3-Clause`, `0BSD`, `Zlib`, `Unicode-3.0`, `MPL-2.0`, `CC0-1.0`,
  `MIT-0`, `Unlicense`, `ISC`, `BSD-2-Clause`, `Python-2.0`, `BSL-1.0`,
  `BlueOak-1.0.0` — sixteen ids.
  *Handoff, fulfilled: the scaffold's `deny.toml` carried the original eleven
  until T-005's gate-gap sync; the tree now holds the same sixteen (same ids
  in the same order — read on disk at this pass: fifteen through T-011's
  addition, sixteen since T-006's below). That sync was the scaffold
  file's own change, as routed; this stage's first edit of the mirror is
  T-011's reviewed addition below.*
- **npm/JS tree → the gate driver's inventory check**, a counted step inside
  the existing driver (decision below; implemented in `tools/verify.mjs` since
  T-005's gate-gap round), holding the **same sixteen SPDX ids**
  as its approved list: every entry of the resolved `package-lock.json` tree
  (`package.json` deps plus all transitives) SHALL have its license read from
  `node_modules/<pkg>/package.json`; an `OR` expression passes if at least one
  alternative is on the list (cargo-deny's rule), an `AND` expression requires
  every part, and a missing, unparseable or non-approved license field SHALL
  be **counted as an error** — by field value, never by message text.

*Acceptance bar: **OSI-approved or equivalent free/open.** The permissive
standards on the list (MIT, Apache-2.0, BSD-3-Clause, 0BSD, Zlib, Unlicense,
MPL-2.0, ISC, BSD-2-Clause, Python-2.0) are OSI-approved [known]; `CC0-1.0` —
needed because `notify` carries it — is a public-domain dedication outside
OSI's catalogue, accepted here as *equivalent* free/open under O9's plain
wording; `MIT-0` and `Unicode-3.0` are obligation-free grants admitted under
the same "or equivalent" clause.*

*Why exactly three additions — the current tree's scan, quoted: the resolved
`package-lock.json` tree as it stands reads MIT 61, Apache-2.0 12,
BSD-2-Clause 6, ISC 5, BSD-3-Clause 1, Python-2.0 1 [measured at rework — 86
dependency entries, matching the scaffold review's scan]. MIT, Apache-2.0 and
BSD-3-Clause were already on the list, so the only ids the inventory would
fail on are `ISC`, `BSD-2-Clause` and `Python-2.0` — all three OSI-approved,
permissive, none copyleft (the copyleft line below is untouched) — and no
other id occurs anywhere in the current tree, so these three are the **only**
additions needed. **The list is therefore closed against the current trees
and extensible by reviewed addition only:** a future dependency carrying a new
license id escalates here as a visible list change, never a quiet drop (part
2's pinned assets — mermaid/katex, both MIT — add no id today).*

*First reviewed addition under that clause (T-011): `BSL-1.0` — admitted for
T-009's blocker — the crates `clipboard-win` 5.4.3 + `error-code` 3.4.0
carrying arboard's Windows backend, hard-required by the architecture-
authorized `tauri-plugin-clipboard-manager` (AD-006) — after verifying it is
OSI-approved (opensource.org: "Approved: January 9, 2008", SPDX `BSL-1.0`) and
FSF-listed "a lax, permissive non-copyleft free software license": permissive,
no deliverable obligation on the shipped binary, so the copyleft line below is
untouched. One motion, all three mirrors: this list, `deny.toml`'s
`[licenses] allow`, `tools/verify.mjs`'s `APPROVED_LICENSES`.*

*Second reviewed addition under that clause (T-006): `BlueOak-1.0.0` —
admitted so `typescript-eslint` can move off its 8.56.0 pin (the pin existed
only because 8.56.1+ pulls this id) — after verifying it is OSI-approved
(opensource.org's license page, read live 2026-11-27: "Submitted: November 9,
2023 … **Approved: January 19, 2024** [Board minutes]", SPDX short identifier
`BlueOak-1.0.0`, "Open Source Initiative Approved License" badge; SPDX
license-list data `isOsiApproved: true`) — i.e. squarely on this document's
acceptance bar ("OSI-approved or equivalent"), and permissive: a copyright
grant with notice retention only (plus an optional patent grant), no
reciprocity, so the copyleft line below is untouched. Measured need: the
resolved tree at this pass carries `BlueOak-1.0.0` on exactly two entries —
`@typescript-eslint/typescript-estree`'s `minimatch` ≥10 and
`@isaacs/nonrecursive-glob-match` — both behind `typescript-eslint` 8.74.0,
and no other off-list/missing id occurs (inventory probe: 224 entries, 2
off-list, both this id). One motion, all three mirrors, same as T-011: this
list, `deny.toml`'s `[licenses] allow`, `tools/verify.mjs`'s
`APPROVED_LICENSES`. The consequence on the advisory axis is recorded in the
advisory-scan block above (the 7 moderates shed with the pin move).*

*Copyleft handling (decided here in one line, as required — requirements
deferred it):* **weak copyleft `MPL-2.0` stays on the list** because its
file-level reciprocity attaches only to files we modify and never to the rest
of the shipped binary, while **strong copyleft (LGPL/GPL/AGPL) stays off**
because it would impose redistribution and source-disclosure obligations on the
deliverable the owner has not taken on — the same obligation class that was
already a Qt rejection factor; a future component needing one escalates to
requirements as a new constraint, never in through a dependency.

**Why the JS check lives inside the driver (the npm inventory — decided here,
implemented there).** cargo-deny
(command 6) enforces the Cargo tree only, while C-005's oracle requires both
trees. An external license-checker package would itself be an unvetted npm
dependency — with its own license to vet and its own suppression semantics —
exactly the policy-layer risk NFR-QA-001 forbids; a seventh command would also
break SW-008's six-command structure for a check that needs no external tool.
The driver already parses tool output into counted diagnostics, so step 6
SHALL gain the inventory as the same kind of step — no new command, no new
dependency, the same iff-exit rule: any tree entry whose license is missing or
off the list SHALL ⇒ 1 counted error ⇒ gate exit ≠ 0. **Implementation
status:** decided here and landed in the gate driver (`tools/verify.mjs`) with
the scaffold's gate work in T-005's gate-gap round — `npmLicenseInventory()`
walks the resolved `package-lock.json` tree inside step 6 (the step carries
`inventory: true`), reads each `node_modules/<pkg>/package.json` license,
applies SPDX `OR`/`AND` semantics against the same sixteen ids, and adds one
counted error per off-list or missing entry to step 6's total — so the driver
runs both halves, cargo-deny **and** the npm inventory, in the one command.

**O8 gate coverage — still no seventh command; the TypeScript config has
landed, the CSS residual stands.** The code FR-012/FR-013/FR-014 add is
frontend TypeScript (find, skin switching, copy controls), CSS, and — only if
architecture's copy mechanism is a plugin — a bit of Rust. Command 5's
whole-tree ESLint (`npx eslint .`, flat config, `--max-warnings=0`) covers the
new TypeScript **with no new command** — the price was a config change, never
a command: at authoring the flat config matched only `**/*.js|*.mjs|*.cjs` and
carried no TypeScript parser, so directory runs silently skipped every `.ts`
file (probe at rework: `--stdin-filename frontend/find.ts` → *File ignored
because no matching configuration was supplied*; the `find.js` control lints
normally). That config change has since landed with the scaffold's gate work
(T-005's gate-gap round): `eslint.config.js` now imports `typescript-eslint`
and matches `**/*.js`, `**/*.mjs`, `**/*.cjs`, `**/*.ts`, `**/*.tsx` — the
same rule forms binding both file classes — so command 5 lints the TypeScript
tree, still with no seventh command (post-landing probe at this pass:
`--stdin-filename frontend/find.ts` → *2 errors, exit 1* — it no longer falls
through as unconfigured). If the copy mechanism adds Rust, commands 1–4
lint/build/test it and command 6's license gate covers the new crate
automatically. **Stated
residual — the one hole left, stated plainly:** **CSS** (the skin variable
set) is not a target of any of the six commands — a pre-existing
scope fact of this gate, not something O8 introduces (FR-001's styles were
always review-scoped), and skins' *behavior* is the paired test oracle's job
(AC-019), not lint's; adding a CSS linter would buy a new external tool plus a
seventh command for a file class the gate never claimed — rejected, recorded
as residual.

**C-006's gate question (O12) — decided here: doc-mermaid checking stays out
of the six.** C-006's oracle hands this stage the gate call it raises —
"whether a doc-mermaid check joins the gate is a gate-definition decision for
the system/architecture stage" — so it is answered here rather than left
hanging: **no seventh command, and no change to the six for it.** None of the
six commands parses Markdown or a diagram today (C-006's oracle states the
same fact: the gate "lints no markdown and syntax-checks no diagram"), and
nothing here needs the gate to enforce C-006: its oracle is an inspection
over `docs/architecture.md` plus the product's own mermaid render — the
dogfood check — which is how the diagrams are verified. Wiring one in would
need an execution environment this tree does not carry: mermaid is a
JavaScript-plus-DOM library (the hard fact in the stack section), so parsing
a fence outside the product's webview needs a DOM or headless harness that
is not a dependency here (`package.json` lists none [measured]) — a new
component to vet under C-005 and a new command against SW-008's six, for a
file class the gate never claimed (the residual class of the CSS note above;
the license inventory avoided exactly that by needing no external tool).
Recorded as a future candidate under this document's standing rule: wanted ⇒
an explicit, reviewed gate change — a named command, a tool vetted onto the
approved list — never a quiet widening of the six.

**Packaging gate (FR-009/FR-010, per platform — separate from the fast loop):**
`npx tauri build` produces the platform's named portable artifact (no
installer — O32: the executables are sufficient); the association material is
the standalone owner-run script pair `registration/register.ps1` /
`unregister.ps1`, never a bundler emission (FR-010). Verification asserts the
artifact name, launches it, and checks the OS handler listing as AC-015's
**owner-run** leg — the owner runs register/unregister; agents never execute
registration — beside AC-015's headless mirror-pair legs (AC-009/AC-015).
Fixtures (basic, mermaid, math, malformed, 100 KB, 1 MB, 10 MB) are generated
deterministically by `node tools/gen-fixtures.mjs` (seeded; size-asserted).

**Prerequisites:** `cargo fetch --locked` and `npm ci` once (network), then
the core gate runs offline. Rust toolchain installation is a documented
setup step (it was missing on the reference machine at stage time
**[measured]**; installed since — T-005's AC1, `cargo`/`rustc` 1.100.0
**[measured at status pass]**).

## Data storage

**The application persists exactly FR-025's six-kind remembered set and
nothing else** - and O41's tabs (FR-038(b)) add NOTHING to this: the SET OF
OPEN TABS is session state (a relaunch is an ordinary launch), tab
documents are never cached (paths and view settings only, C-003), so the
record's shape is unchanged. It reads each opened `.md` file (read-only)
and watches that path — one watch per OPEN TAB since FR-038(a), each
debounced — the runtime writes being the view-settings record (skin and
layout, JSON written by `settings.rs` `write_record` into the app config
dir's `view-settings.json`, design's W17 storage row), the webview's own
`localStorage` `zoom` key, the recent-files PATH list (FR-030's shell
store — paths only, never content — added by O36's FR-025 widening), and
the content-hash-keyed reading-position entries in the webview's
`localStorage` (the same widening; the path never crosses). *Staleness
found and corrected in this pass:* the sentence here used to read "No
cache, no recent-files list (Q-006 deferred)" — false since O36 shipped
FR-030; the honest sentence is the five-kind enumeration above. No cache
of document content, no database, no
registry key is ever written, and no document is modified.
FR-025 narrowed SW-007, verbatim from requirements: "these view settings
persist (FR-025), and SW-007 is narrowed accordingly — everything else stays
session-only"; design fixes the extent: "exactly three remembered values —
one shell settings record (`skin`, `layout`) plus the webview's own `zoom`
key - nothing else persists, and the record never carries a path or any
document content (C-003)". O42's tab tooltip (FR-039) adds NOTHING here -
AFFIRMED: its path string is display-only inside the page (never stored,
never keyed; the reading-position rule above stands byte-for-byte), so
the five kinds, the session-only tab set and the "record never carries a
path" rule are all unchanged. File-system scope: *read* each open tab's
document, *watch* each open tab's path (one watch per tab since FR-038(a),
released when its tab closes); documents stay read-only, no writes to them anywhere
(consistent with C-003, viewer-only). Any further persisted state (e.g.
recent files, still deferred) lands in the same OS-standard per-app config
directory — that is an architecture decision *then*, not now.
Repository-side writes: generated fixtures and `gate-logs/` are gitignored.

**O42's stage dispositions, stated once** (T-103's ledger): the external-
interface table above is AMENDED only in the IPC row (the one bounded
payload string, FR-039); storage and **SW-007** are AFFIRMED (nothing new
persists - quoted above); the watcher (one watch per open tab, unchanged by
the tooltip), the stack selection **SW-001**, the six-command gate and every
perf/memory threshold are AFFIRMED unchanged - no new number, no dependency,
no capability entry, no eval.

**O43's stage dispositions, stated once** (T-113's ledger): P1 is AMENDED
only in naming File → Exit as process exit's newest trigger (the
responsibility predates the feature); the external-interface table, data
storage and **SW-007** are AFFIRMED (quitting persists nothing beyond the
already-seamed writes; no new interface); the stack selection **SW-001**,
the watcher, the six-command gate and every perf/memory threshold are
AFFIRMED unchanged - no new number, no dependency, no capability entry, no
eval.

**O44's stage dispositions, stated once** (T-125's ledger): the
external-interface Network row is AMENDED (the ONE conditional network
surface: FR-042's user-gated remote-image fetch - images only, OFF by
default, the carrier AMENDED BY AR-6a to the OS webview's own stack with
the trusted page stripping blocked content before load); storage
is AMENDED (the remembered set grows five -> six kinds: the remote-content
choice; the tab set stays session-only); the STACK row is the ARCHITECTURE
child's decision (resolved by AR-6a: NO HTTP dependency - the
gate's license/dependency mirrors grew by nothing); the watcher, the
six-command gate and
every perf/memory threshold are AFFIRMED unchanged (no new number - the
fetch has no stated budget; if one is wanted it escalates per the bound
rule). **O45/O46's stage dispositions, stated once (AR-7):** every row
AFFIRMED unchanged - no network (a tooltip, a context menu and an anchor
jump fetch nothing), no storage, no external-interface growth; the
payload's optional `anchor` field is shell-to-webview display data (an
envelope widening, not a message), and the context menu is page-local UI.
**O47's stage dispositions, stated once (AR-8):** the message count moves
EIGHT -> NINE (`Forward`, the field-less Back sibling); `TabInfo` gains
the two depth fields (a widening, not a message); the history leaves the
shell singleton for PER-TAB stacks (session-only memory - storage
unchanged, still not a persisted kind); no network, no external-interface
growth. **O49's stage dispositions, stated once (AR-9):** every row
AFFIRMED unchanged - the accepted document set grows to three extensions
(`.md`/`.mmd`/`.mermaid`) and the build plane's association registers
them (external-interface shape unchanged: one ProgId, the default stays
the user's); no network, no storage, no message, no capability growth.

## External interfaces

| Interface | Direction | What crosses it |
|---|---|---|
| **OS launch / file association** (argv) | in | file path argument at process start (FR-011, CLI automation for the perf oracles); zero args ⇒ empty viewer (PERF-003); since O41 a path launch opens as a NEW ACTIVE TAB when a document is already displayed — never a second window (FR-002/FR-038(c)) |
| **Native open-file dialog** (Tauri dialog) | in | user-selected file path — opened as a NEW ACTIVE TAB since O41 (FR-001/FR-002 as amended, FR-038(c)); *this dialog is never shown on association launches* |
| **Drag-and-drop onto the view** (OS drag gesture) | in | dropped file path (FR-015), into the running application — a second route into FR-001's rendered state (not a second pipeline); since O41 the drop opens a NEW ACTIVE TAB and ITS path is watched while every other tab's watch keeps running (FR-038(a)/(c), Q-002 as amended); the *mechanism* — shell-side drag-drop events vs a webview `dataTransfer` + path bridge, i.e. whether this adds an IPC message — is architecture's decision, as with the clipboard row |
| **File system** | read | file contents of each open tab's document; watcher events on the open tabs' paths (one per tab since FR-038(a)). **No writes, no delete, no create to documents** (C-003 — the shell's file writes are the config-dir view-settings record and the recent-paths store, FR-025/FR-030, inventoried under *Data storage*) |
| **Network** | - (CONDITIONAL since O44/FR-042) | **OFF by default: no network capability is declared; rendering is fully offline (Q-003). The ONE bounded exception: when the user disables the remote-content security setting (FR-042, persisted - the sixth remembered kind), REMOTE IMAGE content is loaded for the displayed document through the OS WEBVIEW's own network stack (native image requests - images only, no script can run) - the page's POLICY strips the src while blocked, so nothing is fetched by default; rendering itself (mermaid/math/highlight assets) stays bundled and offline. |
| **System clipboard** | out | FR-013 payloads, written on user action only: selected text as plain text, a rendered diagram as image data, math as its original markup. No file is ever modified (C-003); the *mechanism* (webview clipboard API vs Tauri plugin) is architecture's decision — O8 feasibility note above |
| **OS registration surfaces** | out | Windows registry shell verbs via the owner-run scripts (`registration/register.ps1` / `unregister.ps1`, FR-010 — never the running app), Linux `.desktop`/`xdg-mime` and macOS `Info.plist`/Launch Services (FR-010's named classes — mechanics UNDECIDED beyond the shipped Windows pair) - the material FR-010 needs to be set default |
| **Shell ⇄ webview IPC** (internal, named because it crosses a process/language boundary) | both | render payload (HTML + placeholders + the view state and, since O41, the tab list; since O42/FR-039 that list carries each tab's full path as ONE display string - requirements' bounded payload exception, the crossing's SHAPE still architecture's grant - pending this round's architecture child), refresh triggers, per-block error signals from mermaid/KaTeX back to the shell for FR-007 badges |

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
6. **Find vs the refresh path (O8).** The three statements under
   *Amendment impact* — indexing off the first-frame critical path, no
   synchronous full re-walk inside PERF-002, one single-copy index — are
   architecture's mandate for FR-012; the binding contract is requirements'
   non-regression (PERF-001/002 must hold with search present), so a breach
   goes back to requirements, never to a looser local number.

## Decision index (SW-ids)

- **SW-001** Stack: Tauri 2, Rust shell, system webview (winner above).
- **SW-002** Markdown engine: pulldown-cmark, GFM + footnotes + native math
  events (Q-004).
- **SW-003** Render surface: OS system webview; mermaid.js + KaTeX bundled
  offline via pinned npm assets (Q-003).
- **SW-004** Refresh: debounced file watcher (100 ms) **per open tab** (one watch per tab since O41/FR-038(a), released on tab close) + explicit re-open
  (Q-002, PERF-002).
- **SW-005** OS floors: Win10 1809+ / macOS 12+ / Linux+WebKitGTK 4.1
  (Q-001).
- **SW-006** Association: the shipped standalone script pair
  `registration/register.ps1` / `unregister.ps1` is the Windows mechanism
  (FR-010, owner-run); Linux/macOS mechanism classes named per FR-010, their
  mechanics undecided beyond the pair; deliverable = the portable executables
  of FR-009 — association never rides packaging (Q-005 closed by O32; the
  former `tauri.conf.json` `fileAssociations` source left the config with the
  installer cut, T-067 — the bundler section is reduced to the icon path
  (`active: false`, `targets: []`, `icon` kept), no installer is built).
- **SW-007** Narrowed by FR-025, not deleted: exactly three view values
  persist — the shell's `view-settings.json` record (skin, layout) under the
  app config dir plus the webview's `localStorage` `zoom` key; no other
  application state, no network, no registry write, documents read-only
  (Data storage).
- **SW-008** Gate: `node tools/verify.mjs`, six steps, counted zero/zero, no
  message suppression (NFR-QA-001); step 6 enforces the C-005 license policy
  over **both** trees — cargo-deny against `deny.toml` for Cargo, and the npm
  inventory against the same approved list for npm/JS (decided here;
  implemented in `tools/verify.mjs` since T-005's gate-gap round).
- **SW-009** Envelope: four thresholds CONFIRMED as stated, measured on the
  pinned reference machine; measurement scope for MEM-001 = process tree; the
  O8 set moves none of them (non-regression contract, envelope section).
- **SW-010** Out of scope: installer formats, distribution channels,
  auto-update — **closed by O32, no longer deferred** (no installer exists;
  Q-005 re-disposed NOT NEEDED); TOC sidebar, PDF export and recent-files
  list (Q-006 as re-disposed by O8 — the theme is **in** scope as FR-014); JS
  syntax highlighting in v1.
- **SW-011** O8 features run webview-local on already-loaded content — search =
  find over the rendered DOM, skins = CSS custom properties +
  `prefers-color-scheme`; FR-013's clipboard *mechanism* (webview API vs Tauri
  plugin) is architecture's decision (O8 feasibility note).
- **SW-012** Licensing (C-005/O9): approved free/open list = the sixteen ids
  recorded in the gate section, carried by `deny.toml` (Cargo; the scaffold's
  file now holds the same sixteen — T-005's gate-gap sync plus T-011's and
  T-006's reviewed additions) and by
  the gate driver's npm inventory (JS; implemented in `tools/verify.mjs` since
  that round); permissive +
  MPL-2.0, strong copyleft off; the platform webview is platform-provided and
  sits outside the shipped inventory; winner re-validated, no ranking change.
