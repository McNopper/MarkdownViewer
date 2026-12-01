# AGENTS.md — MarkdownViewer

## About this document

- **Kind:** repo-level convention contract (auto-loaded by opencode from the
  git root).
- **Read by:** any agent working in this repository; **written by:** maintainers.
- **Related:** `docs/requirements.md`, `docs/system.md`, `docs/architecture.md`,
  `docs/design.md` — the authoritative V-pipeline definitions. This file links,
  never restates; where it and a stage document disagree, the stage document
  wins for its field, and the current ticket (harness store) wins for scope.

## This repository's home

- **Canonical checkout:** this repository — `github.com/McNopper/MarkdownViewer`
  (**public**). All work happens in this checkout (owner directive,
  2026-11-30: "in the future, I will work within this repo directory"); the
  earlier offline scratch checkout is superseded and stays as an archive.
- **This repository is public.** Every commit must carry no machine-local
  absolute paths, no credentials, and no private correspondence or data — the
  only person-like identifier that belongs here is the public GitHub identity
  that is this repository's own address. The gate's counted-zero rule covers
  code; these cover content.
- **CI:** `.github/workflows/verify.yml` runs the six-command gate (below) on
  every push and pull request — ubuntu + windows matrix, the documented build
  order (`npm ci` → `npm run build` → cargo steps, so credits generation
  precedes any cargo command) — and uploads the one-file build artifact for
  each platform (O37: the deliverable is one file). A push that turns CI red
  is not done.
- **Tags are the releases of record:** `v0.2.0` is the current stable;
  `v0.1.0` and `acceptance-candidate` mark earlier cuts (`git describe` names
  the tree you are on).

## What this project is

**MarkdownViewer** — a fast, fully offline desktop viewer for local `.md`
files: GitHub-flavoured Markdown + footnotes, mermaid diagrams, `$…$`/`$$…$$`
math (KaTeX), on Windows/Linux/macOS from one source tree (O1/O2/O3, FR-008).
Stack (SW-001): **Tauri 2** — a Rust shell hosting the OS system webview, with
bundled offline assets (SW-003/Q-003: the runtime declares **no network
capability**, never writes a registry key, and never modifies an opened
document; its only writes since FR-025 are the view-settings record (skin,
layout) in the app's local config dir (`view-settings.json`) and the webview's
own `localStorage` `zoom` key — SW-007 narrowed accordingly, the external-
interface table, architecture's runtime boundary).

Scope lines that bind every worker: it is a **viewer only** — no editing, no
saving, no sync (C-003); runtime **read-only** file access, **single-instance**
launch (AD-003), `.md` association is registered by the build plane, **never by
the running app**. In scope beyond the core viewer: the O8 features —
find-in-page (FR-012), dark/bright/system skins (FR-014) and copy-out
(FR-013), all webview-local per `docs/system.md`'s O8 feasibility note — they
**landed with part 2** (2da0381), not part 1. What is deferred is whatever
`docs/requirements.md`'s Q-block currently says — this file links, never
restates (as last re-disposed: the O36 round shipped the TOC and
recent-files; PDF export stays deferred; the dark theme left that set when
it became FR-014).

**Status:** `v0.2.0` (2026-11-29) — the O1…O40 owner arc shipped end to end.
The owner trail and every Q-re-disposition live in `docs/requirements.md`;
the message-set contract lives in `docs/architecture.md` (seven messages
since AR-3 at T-079 — architecture owns the count; this file carries only a
dated pointer); both platforms run the gate green, locally and in CI
(above). The implementation arrived in staged parts — part 1 = scaffold +
configs + the six-command gate (its post-verdict gap round added the npm
license inventory inside step 6 and closed command 5's `*.ts` hole), part 2
= the core feature code (9e5d049 → 2f7aaa5 → 2da0381: mdcore's full
pipeline, ipc-contract, the frontend render-surface/bridge/mirror incl.
O8's find/skins/copy, watcher, path-launch, fixtures-driven behavior) —
kept as archaeology, not as current status. The `docs/` set is closed at
its stage — code gaps go back as a `clarification:` on the basis ticket,
never a silent redesign in code.

## Where the code lives

Layout follows `docs/design.md` (DS-008, components C1–C8):

| Path | Component | Contents |
|---|---|---|
| `mdcore/` | C1 render core | Pure Rust: `render_document(&str) -> RenderedDocument`. D2 — pulldown-cmark + std **only**: no Tauri, no files, no IPC types. |
| `src-tauri/` | C3 shell (+ C7 config) | The Tauri binary (`MarkdownViewer`), `tauri.conf.json`, `capabilities/`, icons. The only Rust crate allowed to import Tauri (D1). |
| `frontend/` | C5/C6/C4 mirror | Static tree `tauri.conf.json` points at; `render-surface/`, `bridge/`, `contract/` — and O8's webview-local find / skins / copy — landed with part 2. |
| `registration/` | C7 | Repo-owned HKCU `register.ps1` / `unregister.ps1` mirror pair for the bare-executable path. |
| `tools/` | C8 | `verify.mjs` (the gate driver), `gen-fixtures.mjs` (seeded, size-asserted fixtures). |
| `fixtures/` | — | Generated inputs (gitignored); recreate with `node tools/gen-fixtures.mjs`. |
| `testdata/` | — | Tracked synthetic checklist inputs (dialog-pick, drop discriminators, invalid-UTF-8, Lean sample) the owner-run legs use. |
| `.github/workflows/` | — | CI: the six-command gate on push/PR (ubuntu + windows) with the per-platform one-file artifact upload. |
| `deny.toml`, `eslint.config.js`, `package.json` | C8 | The lint/policy configs gate commands 5 and 6 read; `package-lock.json` is command 6's npm inventory input. |
| `docs/` | — | The four closed stage documents. |

Part 2 added `watcher/` (C2) and `ipc-contract/` (C4, crate + `frontend/contract/`
mirror). **Dependency rules D1–D7 are default-deny and live in
`docs/architecture.md`** — never add an edge that is not listed there.

## Conventions

- **No hacks.** Fix at the layer that owns the problem; the docs are the
  contract — surface gaps as clarification, don't paper over them.
- **Rust:** `cargo fmt` + `cargo clippy -- -D warnings` are law; tests assert
  contracts, not implementation details; every engine outcome that is not
  success is logged where it happens.
- **Frontend:** ESLint 9 flat config (`eslint.config.js`). JavaScript **and
  TypeScript** are linted — `typescript-eslint`'s non-type-checked `recommended`
  supplies the `*.ts` parser (no tsconfig/project needed to lint); the
  `no-restricted-*` DS-002/D4/D5 rules bind both file classes, and the bridge
  exception covers `frontend/bridge/**` in both. D4/D5: only
  `frontend/bridge/**` may import `@tauri-apps/*`. DS-002: `withGlobalTauri`
  stays an explicit `false`, the capability stays exactly
  `["core:default", "core:window:allow-set-fullscreen"]` (O11's amended DS-002
  floor — nothing else: no `dialog:*`, no `http:*`, no `fs:*`), and the
  global identifiers (`__TAURI__`, `__TAURI_INTERNALS__`, the `window.`- and
  `globalThis.`-qualified forms) are banned outright — pinned by a command-4
  config-pin test and the command-5 lint rules.
- **Workflow/tickets** live in the **Hephaestus harness store** — the
  `markdownviewer` project inside the Hephaestus repository (public:
  `github.com/McNopper/Hephaestus`; on the owner's machine the sibling
  checkout `../Hephaestus` carries `.harness/tasks/markdownviewer/`), **not in
  this repository** - and the repository's own `opencode.json` wires the
  `tasks` MCP server for sessions opened here with paths relative to that
  sibling checkout, so ticket tools load per-project with no machine-global
  MCP entry involved - the store is the single blackboard:
  claim → record artifacts → evidence comment → `in-review`. Never rewrite the
  closed `docs/` from a worker ticket. No `git commit` from workers; the
  coordinator commits milestones.
- **A clone WITHOUT the sibling has no ticket tools.** The `tasks` server's
  command is the sibling-relative path above, so in a MarkdownViewer-only
  checkout it fails to connect (visible in `/mcps`) and sessions carry no
  `task_*` tools - build, the six-command gate, CI and the docs are
  unaffected (zero Hephaestus references in the tooling), ticket work is
  simply unavailable and an agent should say so rather than work around it.
  Full workflow: check out the public `github.com/McNopper/Hephaestus` as
  `../Hephaestus` - the existing wiring then works with no config change.
- **Harness machinery lives in the harness repo** (owner placement rule,
  2026-11-30): the coordination agents (`reviewer`, `executor`,
  `orchestrator`, …), the V-workflow skills (`software-*`,
  `test-software-*`, `project-manager-*`) and the ticker live in
  `../Hephaestus`'s `.opencode/` — **nothing is copied into this
  repository**. Sessions opened here carry this project's own config only
  (this file + the `tasks` server above); work needing a harness agent is
  either run from the harness checkout or dispatched with its full contract
  in the prompt. A MarkdownViewer-specific agent or skill — if one is ever
  needed — belongs **here**, under this repository's `.opencode/`.

## THE VERIFICATION GATE

Gate driver: **`node tools/verify.mjs`** — runs, **in order**, `docs/system.md`'s
six exact commands, captures each step's full output to `gate-logs/<step>.log`,
prints a `step | exit | errors | warnings` summary plus `gate-logs/summary.json`:

| # | Step | Exact command |
|---|---|---|
| 1 | Format | `cargo fmt --all -- --check` |
| 2 | Rust lint | `cargo clippy --workspace --all-targets --all-features -- -D warnings` |
| 3 | Build | `cargo build --release --workspace` |
| 4 | Rust tests | `cargo test --workspace` |
| 5 | Frontend lint | `npx eslint . --max-warnings=0` (JS **and** TS, flat config) |
| 6 | Supply chain | `cargo deny check licenses bans sources` **+ the driver's built-in npm license inventory (no seventh command — both trees)** |

**Counted-zero rule (NFR-QA-001 / AC-014):** the gate exits 0 **iff every step
exited 0 AND counted errors = 0 AND counted warnings = 0** — counted, never
eyeballed. The driver has **no message-text allow-list**: a diagnostic is never
ignored by content. The only exclusions are **path scopes declared up front in
the tool configs** (eslint's `ignores` for `node_modules`/`target`/`gate-logs`/
`fixtures`/`dist`/vendored `frontend/assets`; the policy lists in `deny.toml`).
A run that passes only by suppressing or demoting diagnostics does not satisfy
NFR-QA-001 — a red gate is always FAIL.

**Step 6 covers BOTH dependency trees** (C-005/O9): cargo-deny against
`deny.toml` for Cargo, plus the driver's built-in npm license inventory for the
JS tree — the resolved `package-lock.json` walked, each `node_modules`
package's license field read and matched against the **sixteen approved SPDX
ids** recorded in `docs/system.md`'s gate section (system owns the list;
`deny.toml` and the driver's inventory mirror it). A missing, unparseable or
off-list license is a counted error — **by license id, never by package name**
— and fails the gate iff-style like every other counter. Log:
`gate-logs/6-deny-npm-licenses.log`.

**Advisory scanning (CVEs) is an online, NON-GATE runbook step (T-006):** the
six commands check the committed tree — they query **no** advisory database
(the gate runs offline by contract, above). The procedure, its measured
network behavior, the severity floor and the current accepted state all live
in `docs/system.md`'s gate section, *Advisory scan*: `cargo deny check
advisories` + `npm audit` **with network** — at least weekly, after every
`package-lock.json`/`Cargo.lock` change, and before each release — floor:
high/critical ⇒ fix or escalate before merge/release, moderate/low ⇒ written
per-finding acceptance recorded with the run's evidence. Never fold an
advisory step into the six without an explicit, reviewed gate change.

**Prerequisites (once per machine):** Rust stable via rustup, default profile
(rustc, cargo, rustfmt, clippy) — `%USERPROFILE%\.cargo\bin` on PATH;
`cargo-deny` (`cargo install cargo-deny` or its release binary into the same
bin dir); Node + npm. Then once with network: `cargo fetch --locked` and
`npm ci` — after that the six-command gate runs offline.

**Packaging gate (separate from the fast loop, per platform):** `npx tauri build`
produces the FR-009 portable artifact (`MarkdownViewer.exe` / `MarkdownViewer` /
`MarkdownViewer.app` — **no installer is built**: O32 ruled the executables
sufficient, AD-002 superseded) **and** the `.md` association material lives in
the standalone owner-run scripts `registration/register.ps1` /
`unregister.ps1` — never a bundler emission (`bundle.fileAssociations` left
the config with the installer cut, FR-010);
verification asserts the artifact name, launches it, and checks the **OS
handler listing** for `.md` plus its unregister-cleanup half as **AC-015's
owner-run legs** — the *owner* runs register/unregister, agents never execute
registration — beside AC-015's headless mirror-pair legs (FR-009/FR-010,
AC-009/AC-015, architecture's packaging-gate section). It is a full release
build, so it lives outside the six-command loop and is exercised by the test
legs — never silently folded into `tools/verify.mjs`.

**Reference machine (pinned in `docs/system.md`; all perf numbers have exactly
one home):** Intel Core Ultra 7 265F (20C/20T), 32 GiB RAM, Windows 11 Pro
build 26300, WebView2 Evergreen 158.0.4370.33, Node v24.22.1 / npm 11.19.1 /
PowerShell 7.x, Rust stable (toolchain installed 2026-11-27: rustc 1.100.0).
The four thresholds (1.5 s cold start, 2.0 s first render of 1 MB, 300 ms
re-render of 100 KB, 1,600 MiB process-tree peak RSS on the 10 MB fixture) are
confirmed there and measured only there; a breach escalates to requirements,
never to a structural fudge. That memory bound's premise and history live in
`docs/requirements.md` → NFR-MEM-001: the fixture is composition-pinned (1,129
mermaid fences + 1,080 `$$` blocks, not "10 MB of text"), the number is a
whole-run process-tree peak in MiB over the reference machine including the
≈ 352 MiB idle baseline, and it was re-scoped 512 MB → 1,600 MiB at T-018
(2026-11-27) through exactly that escalation rule — never a silent adjust.

## What "done" means

- **Done is a gate verdict, not a claim.** An implementation ticket reaches
  `done` only through review with the four boxes checked: artifact recorded on
  the ticket · coverage (upstream definition ids) declared · every acceptance
  criterion verified against the actual result · the quality gate (the six
  commands, counted-zero) ran. "It works" is proven on the paired `test-*`
  stage of the V, never by the implementer's own say-so.
- **Honest scope is part of done:** evidence states what is *not* done in this
  ticket — no overclaim. Not-yet-built things (today: the test legs) are
  named as such, not implied.
- The store's `task_doctor` reports clean for the project before review
  hand-off.
