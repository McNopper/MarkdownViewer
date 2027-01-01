# Changelog

All notable changes to MarkdownViewer, newest first. Versions follow
[Semantic Versioning](https://semver.org/); each release is a portable
one-file build per platform (`npx tauri build`, no installer - O32).

## [0.10.5] - 2027-01-01

### Fixed

- **Tabs close on the first click, on every route, in any order** (owner report:
  "closing some of them does not work properly. i have first to close others
  until i can close all"). Two compounding defects in `ShellState::close_tab`:
  (1) for a non-last active close it read `tabs[index].payload` **before**
  removing the tab - the closed tab's own cached payload - then activated the
  post-removal neighbour slot with the closed tab's content, leaving the closed
  document on screen under the survivor's tab and leaving the survivor's cache
  unfilled; (2) with the survivor's cached payload `None` (unread lazy session
  tab from FR-048 session restore), `current_payload()` became `None` and
  `let next = next?` turned subsequent active, background **and** Ctrl+W /
  File -> Close requests into silent no-ops (Ctrl+W on a last-position tab
  beside a lazy neighbour also failed on the very first press). Fix: `close_tab`
  closes **every in-range tab immediately** and returns `CloseOutcome` -
  `Present(payload)` with the survivor's OWN cached payload read after removal,
  or `ReadSurvivor(path)` for an unread lazy survivor, read through the ONE open
  pipeline (dedupes onto the survivor's existing tab - no duplicate tab, one
  render, no intermediate blank flash, no history pushed onto the survivor).
  `close_document` returns and forwards `Option<CloseOutcome>` and never
  swallows it; a shared `finish_close` tail serves all three close routes.
  Only out-of-range ordinals stay inert, and they are logged.
- **Per-tab scroll positions stay with their tab across closes.** Closing a
  background tab before the active tab shifted ordinals without re-keying
  `tabScrollOffsets`, so `applyTabs` treated the ordinal shift as a tab switch
  and restored a stale (often the closed tab's) offset onto the active
  document, and later switches restored stale ordinal slots. New pure
  `nextTabScrollState` helper re-keys remembered offsets to surviving tabs' new
  ordinals first, never saves a closed tab's scroll onto a survivor, keeps live
  scroll when the active tab stays, and restores only a different tab's own
  remembered offset on a genuine switch. DS-032 (b)'s never-store rule holds
  literally: `path` is only compared inline (`===`), never assigned to a
  variable, keyed, stored in an object field or persisted.

### Security / supply chain (pre-release online advisory scan)

- Lockfile-only updates, zero manifest dependency-spec changes, zero new
  packages:
  - Cargo: `zbus` 5.19.0 -> 5.19.3 (`RUSTSEC-2026-0724`, `RUSTSEC-2026-0740`,
    `RUSTSEC-2026-0752`), `zvariant` 5.15.1 -> 5.15.3 (`RUSTSEC-2026-0741`),
    `zbus_macros` 5.19.0 -> 5.19.3, `zvariant_utils` 4.2.0 -> 4.2.2 (Linux
    single-instance D-Bus chain, pulled by `tauri-plugin-single-instance`).
  - npm (dev tooling transitive): `minimatch` 11.0.19 -> 11.0.33 and
    `@isaacs/nonrecursive-glob-match` 1.1.9 -> 1.1.15 resolve both moderate
    findings (`GHSA-p9q2-3w37-w9wr` superlinear compile-time CPU DoS,
    `GHSA-69rp-mmxg-f33g` DFA cache eviction memory retention) - **0 accepted,
    0 remaining**.
- Online re-scan results: `cargo deny check advisories` -> **`advisories ok`**
  (exit 0; one non-vulnerability `warning[yanked]` for transitive
  `field-offset` remains, exit 0 by policy); `npm audit` -> **0 vulnerabilities**.
- Bundled-engine freshness SLA (`docs/system.md`): `mermaid` 13.0.0 and
  `highlight.js` 11.13.0 are at npm current stable. **`katex` per-engine gap
  rationale:** held at `0.19.2` (npm latest `0.19.8`, same `0.19` line; `npm
  audit` reports 0 vulnerabilities for `0.19.2`) so this hotfix changes zero
  math rendering assets or layout versus the verified `0.10.4`; `katex`
  `0.19.8` is deferred to a maintenance round with math rendering verification.

### Verification

- Six-command gate (`node tools/verify.mjs`): **PASS - 0 errors, 0 warnings**,
  all six steps exit 0, **217 Rust tests** pass (4 new tests this round: 3
  `state.rs` close tests and 1 `node`-executed `nextTabScrollState` model test
  with 20,000 deliveries plus a pre-fix negative control), eslint/clippy/fmt
  counted-zero, npm license inventory 140 packages all on the approved list.
- Live on the reference machine (real WebView2, real DOM clicks and chords,
  safe PID-scoped temp harnesses, user settings record restored byte-for-byte):
  - Pre-fix `0.10.4` reproduced the owner's report (1/9 close checks passed;
    `x` left `beta` content under `gamma` and subsequent `x` clicks all
    refused; Ctrl+W failed 4/4 presses; all-cached close also left the closed
    document's `<h1>` on screen under the next tab) and the scroll bug
    (closing background `alpha` at 800 jumped `beta` from 2000 to 800, then
    `gamma` restored ~1998 instead of 3200).
  - Fixed build passes **9/9** close checks, all-cached close, `Ctrl+Shift+T`
    newest-first reopen without duplicates, and both scroll checks (`beta`
    stays at 2000, `gamma` restores its own ~3200).

## [0.10.4] - 2026-12-26

### Fixed

- **Window title bar and menu bar show the stored dark or bright skin after
  restart, every time.** Root cause (beyond the 0.9.1/0.10.3 attempts): the
  `set_theme(None)` -> `set_theme(target)` cycle wrote opposite
  `DWMWA_USE_IMMERSIVE_DARK_MODE` values microseconds apart with no DWM
  composition flush between them, so DWM coalesced the pair and left a stale
  caption background brush (pale title bar with white text while the
  attribute read dark and the menu mark read Dark). The pin now calls
  `set_theme` once to the target (no unflushed round-trip, no double
  WebView2 media-query flip) and on Windows frame-flushes the opposite and
  target attribute values through public `dwmapi` `DwmSetWindowAttribute`
  + `DwmFlush` (`std` FFI, no new crate). Page-load re-pin reads the seeded
  session skin instead of re-reading the settings file. Verified live on
  the reference machine: 0 failures across 40 restarts and 20 menu switches
  including `System` (baseline was 5/10 dark restarts wrong).

### Changed

- **Compatible library currency and advisory-clean tree:**
  - Rust: full semver-compatible lock update (`tauri` 2.13.1 aligned with
    `@tauri-apps/api` 2.13.0, `wry` 0.58.2, `tao` 0.38.0,
    `tauri-plugin-dialog` 2.9.0, `pulldown-cmark` 0.13.6, `serde_json`
    1.0.157). Replaced `chrono` (declared unmaintained in
    `RUSTSEC-2026-0543` after the update's advisory scan) with its advisory's
    recommended alternative `jiff` 1.1.1, keeping the same local timestamp
    format in Properties. `cargo deny check advisories` reports
    `advisories ok`.
  - npm: `katex` 0.19.2 (About's bundled-engines line follows the lock),
    `typescript-eslint` 8.77.0, `typescript` 6.0.3 (latest inside
    `typescript-eslint`'s `<6.1.0` peer range; TypeScript 7 left out as
    incompatible with `typescript-eslint` 8). `npm audit` reports 0
    vulnerabilities. Supply-chain `skip` exceptions reduced from 47 to 16.

### Performance

- **Faster position hashing:** FNV-1a 64 evaluated in exact 16-bit limb
  arithmetic instead of per-byte `BigInt` allocation/mul/mask - bit-identical
  keys (stored scroll positions stay valid) and ~5-7x faster hash time.
- **Lazy KaTeX JS on first math block:** `katex.min.js` is no longer a launch
  script; a single-flight `ensureKatex()` loads it only for documents with
  math placeholders (same contained badge/`block-error` handling on failure).
  `katex.min.css` stays linked for math layout. Math-free startups skip
  fetching and parsing the KaTeX engine entirely.
- Measured on the reference machine: 1 MB cold to filled placeholders median
  742 -> 561 ms, 1 MB F5 228 -> 170 ms, 10 MB cold 2699 -> 2282 ms, 10 MB F5
  1778 -> 1390 ms; 10 MB process-tree peak RSS ~826 MiB (all four NFR
  thresholds pass with wide margin). Six-command gate PASS 0/0 (213 tests).

## [0.10.3] - 2026-12-20

### Fixed

- **The window bar ignored the dark skin** (owner-reported, "still there"
  after the 0.9.1 attempt): a same-value `set_theme` is a no-op in tao,
  so the startup re-pin never repainted the title bar the show-time paint
  left wrong - while the manual skin switch worked because it CHANGES the
  value. Every theme pin now routes through a change (`None` first, then
  the target), so the frame repaints on launch, restart and switch alike.

## [0.10.2] - 2026-12-20

### Changed

- **The Contents bar is a left panel, not an overlay** (owner-ruled, live
  testing): it sits below the measured top bar - the tabs and navbar stay
  visible (a ResizeObserver keeps the measurement exact, the bars grow) -
  and the rendered document sits BESIDE it (pushed, never covered). The
  contents is per document: the list re-derives from the presented
  document on every delivery, so a tab switch never shows a stale list.
  The panel carries no close button (the owner's ruling): the Contents
  toggle - always reachable now - closes it, and Esc closes it too (the
  × added in 0.10.1 is retired by this ruling).

## [0.10.1] - 2026-12-20

### Fixed

- **The Contents bar had no reachable close** (owner-reported): an open
  TOC drawer covered its own toggle - the only close route - leaving no
  way out. The drawer now carries its own close: an × button in its
  reserved top band and Esc (the overlay seam rule, "while the overlay
  is open the press belongs to the overlay"), both landing on one
  idempotent close primitive beside the toggle.

## [0.10.0] - 2026-12-20

The community-give-back round: P0 (security, fidelity, speed), P1 (the
browser experience) and P2 (the give-back prep) shipped sequentially per
the decided roadmap (`ROADMAP.md` carries the Purpose lines and the
delivery log).

### Added

- **Link-safety gate** (P0): `http(s)` opens in the default browser as
  always; `javascript:`/`data:`/`vbscript:`/`blob:`/`about:`/`view-source:`/
  `file:`/`search-ms:` are refused; every other scheme and every
  non-markdown local target needs a native Ok/Cancel confirmation before
  the OS handler sees it (fail-closed).
- **CSP + hostile-content fixture** (P0): a Content Security Policy in
  `tauri.conf.json` (verbatim - `dangerousDisableAssetCspModification`,
  so mermaid's inline SVG styles keep working) and `testdata/hostile-html.md`
  proving author raw HTML renders as escaped text, never live markup.
- **Fidelity trio** (P0): GitHub alerts (`[!NOTE]`...`[!CAUTION]` as
  tinted panels), YAML front matter as GitHub's key/value table, and
  `\(...\)` / `\[...\]` math delimiters (normalized before parse).
- **Lazy mermaid** (P0): the diagram engine loads on first use, never at
  launch - a document without diagrams never parses it; renders are
  serialized (`mermaid.render` is not reentrant).
- **Browser-parity keys** (P1): middle-click / Ctrl+click opens a link in
  a new tab; Ctrl+Tab / Ctrl+Shift+Tab cycle tabs; Ctrl+Shift+T reopens
  the last closed tab (the tenth wire message, `reopen_closed_tab`, with
  a bounded closed-tab stack).
- **Diagram zoom/pan + dark diagrams** (P1): clicking a diagram opens a
  lightbox (wheel zoom to cursor, drag pan, double-click reset, Esc
  close); dark skin renders diagrams with mermaid's dark theme on a
  matching dark canvas; light skins unchanged.
- **Session + window-geometry restore** (P1): reopen the app and the
  workspace is as it was - tabs return lazily (the active one reads at
  once), the window returns where it was (clamped to the current
  monitor); state stays in the one config-dir record.
- **Embedding freshness SLA + versions in About** (P1): the dialog names
  the bundled engines' versions (generated from the locked tree); the SLA
  runs on three legs (visibility, Dependabot automation, the weekly
  `npm outdated` runbook + the release-cut rule).
- **The give-back prep** (P2, prepared and published NOWHERE): the
  offline-embed npm package (mermaid + KaTeX + highlight.js fully
  offline + licenses + a checksummed manifest + a copy API), the `mdcore`
  crate as crates.io-ready (registry metadata + a headless CLI), and the
  counted-zero gate as reusable tooling (`@mcnopper/verify-gate`, the
  config-driven doctrine + a CC0 synthetic corpus).

### Fixed

- **The black-and-white diagrams** (owner-reported): two root causes -
  `mermaid.render` is not reentrant (serialized now) and Tauri's CSP
  asset-modification invalidates `'unsafe-inline'` (the CSP ships
  verbatim; pinned by a config test).
- **The super-small window** (owner-reported): the window's create-time
  events could persist a pre-restore rect - the geometry saver arms only
  after the restore applies now, pre-layout captures never save, and a
  sub-minimum stored size keeps the config default (heals a corrupt
  record).

### Changed

- The bundle identifier is `com.github.mcnopper.markdownviewer` (the
  public GitHub identity; the settings record moves with it).
- Work tracking moved from the owner's local ticket store into this
  repository: `ROADMAP.md` (decisions + delivery log) and
  `docs/history.md` (the development chronology).

## [0.9.1] - 2026-12-20

### Fixed

- Jumps land at the top of the reading area below the measured sticky
  bars (the browser's own behavior).
- The window bar keeps the stored skin's coloring after a restart.
- Fragment links forgive slug drift (punctuation-run differences).

## [0.9.0] - 2026-12-19

### Added

- Mermaid 13: whole new diagram families (Agentflow, Architecture, Block,
  C4, Kanban, Mindmaps, Treemap and more).

### Fixed

- KaTeX 0.19 with the math render fixed (the render arm passed the raw
  placeholder source - delimiters included, by design for Copy - to KaTeX,
  which rejects it; the render now strips one wrapper pair).

### Changed

- The regression net (mdcore copy-contract unit + gate source pins);
  tauri 2.13.1 / notify 9 / esbuild 0.28 / ESLint 10; the smoke corpus.

## [0.8.1] - 2026-12-11

### Added

- `.mmd` / `.mermaid` files open directly (the Mermaid file formats -
  the ecosystem's standard extensions).

### Fixed

- Same-page anchors jump in the page (the paginator-aware scroll).
- Dependency tree patched (serde_json advisories RUSTSEC-2026-0649/0650/
  0659, the yanked serde/sha2/pin-project-lite crates, the cross-spawn
  critical; npm in-range bug-fix bumps).

## [0.8.0] - 2026-12-01

### Added

- Per-tab Back/Forward navigation history (chords, File-menu entries,
  always-visible navbar buttons; a step never opens a new tab).
- The viewer's link context menu (Copy / Select All / Open in New Tab).
- Link hover popups; external links in a distinct color.

### Fixed

- Relative+anchor links land on their section; same-page anchors.

## [0.7.0] - 2026-12-01

### Added

- File > Exit (O43).
- Document images with the remote-content security setting (O44, FR-042):
  remote images are off by default and gated by one explicit setting.

### Fixed

- The asset route resolves against the document's directory (the
  owner-reported missing-image defect).
- The double-click cold-start freeze (the state lock is never held across
  cross-thread UI writes).
- Source-pin line-ending immunity (a CRLF checkout stays green).

## [0.6.0] - 2026-11-30

### Added

- Tab-hover tooltip with the full path (O42, FR-039).

## [0.5.0] - 2026-11-30

### Added

- Tabs end to end (O41, FR-038): multiple open documents, the tab strip,
  activate/close, per-tab watches.

## [0.4.0] - 2026-11-29

### Fixed

- The double-click cold-start freeze (hotfix; see 0.7.0 for the follow-up).
- About tells the truth about the version.

## [0.3.0] - 2026-11-29

### Fixed

- Watcher: macOS event-order tests (re-key removal + the setup-race drain);
  the macOS path-form defect (absolute() resolves directories).

### Changed

- CI: macOS joins the gate matrix; gate-logs upload on every run.

## [0.2.0] - 2026-11-28

The first stable cut of the O1..O40 owner arc: the six-command
verification gate (counted-zero), the O8 feature set (find-in-page,
dark/bright/system skins, copy-out), the packaging gate and the
`.md` association scripts.

## [0.1.0] - 2026-11-28

The scaffold release: Tauri 2 shell, mdcore render core, the watcher,
the ipc-contract, the frontend render-surface/bridge, the offline asset
bundling (mermaid + KaTeX + highlight.js) and the six-command gate.

[0.10.3]: https://github.com/McNopper/MarkdownViewer/compare/v0.10.2...v0.10.3
[0.10.2]: https://github.com/McNopper/MarkdownViewer/compare/v0.10.1...v0.10.2
[0.10.1]: https://github.com/McNopper/MarkdownViewer/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/McNopper/MarkdownViewer/compare/v0.9.1...v0.10.0
[0.9.1]: https://github.com/McNopper/MarkdownViewer/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/McNopper/MarkdownViewer/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/McNopper/MarkdownViewer/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/McNopper/MarkdownViewer/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/McNopper/MarkdownViewer/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/McNopper/MarkdownViewer/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/McNopper/MarkdownViewer/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/McNopper/MarkdownViewer/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/McNopper/MarkdownViewer/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/McNopper/MarkdownViewer/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/McNopper/MarkdownViewer/compare/acceptance-candidate...v0.1.0
