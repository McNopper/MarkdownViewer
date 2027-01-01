# MarkdownViewer roadmap

> Public, deliberately short. The authoritative requirement set lives in
> [`docs/requirements.md`](docs/requirements.md) (its Q-block is the source
> of truth for every deferral); this file is the at-a-glance view.
>
> **Purpose before output** (C-008, owner, 2026-12-20): "in the age of AI,
> output is easy. However, outcome and value, this is challenging. So, the
> purpose needs to be noted." Every item below carries its Purpose line -
> the outcome it serves and who benefits. An item whose purpose cannot be
> stated does not enter this file.

## Decided (owner, 2026-12-20): P0 → P1 → P2, sequentially

The community-give-back research round (competitive survey, 2026-12-20)
produced the candidate lists; the owner decided the shape: implement the
three tiers in order. **P2 is prepared but published NOWHERE** ("do not
upload to foreign places like npm yet") - extraction and packaging only.

**Status (2026-12-20): P0, P1 and P2 COMPLETE - `v0.10.0` prepared and
released (all tiers green: 209 tests, six-command gate counted-zero).**
This file is the project's ONLY tracker (owner, 2026-12-20: "you work
with a markdown roadmap only" - no ticket store, no ticket tooling);
the delivery log at the end of this file is the evidence trail.

### P0 - security, fidelity, speed

| Item | Purpose (outcome + beneficiary) |
|---|---|
| **Link-safety gate** | A document can never become a launchpad: `http(s)` opens as today; other schemes and non-markdown local targets need a confirmation or are refused; `javascript:`/`data:` blocked. For everyone who opens files from the internet. |
| **CSP + a hostile fixture** | Defence in depth for the offline promise; raw-HTML escaping becomes a *tested requirement*, not a dependency default. |
| **GitHub alerts + YAML front matter + `\(...\)` / `\[...\]` math** | Real-world and AI-written documents render as authored. The fidelity the market converged on. |
| **Lazy modular mermaid load** | Faster launch and less memory: mermaid 13's modular engine is bundled but unused; today the full engine parses synchronously on every start. |

### P1 - the browser experience

| Item | Purpose |
|---|---|
| **Browser-parity keys** (middle-click / Ctrl+click new tab, Ctrl+Tab, closed-tab reopen) | Hands that know browsers stop being surprised. |
| **Diagram zoom/pan + dark diagrams** | Big architecture diagrams become readable; dark skin becomes consistent. |
| **Session + window-geometry restore** | Daily-driver comfort; state stays in the config dir. |
| **Embedding freshness SLA + versions in About** | Trust: "always current embeddings" becomes a promise, not luck (no updater by purpose). |

### P2 - give back to the community (prepared, NOT published)

Per C-007 ("our architecture should be modular. that we can give things
back to the community."): extract and package, publish nowhere yet.

| Item | Purpose |
|---|---|
| **Offline-embed bundler** (npm-ready package) | Ship mermaid + KaTeX + highlight.js fully offline in any app - no dedicated equivalent exists; our best community gift. |
| **`mdcore` crate + headless CLI** (crates.io-ready) | A markdown+math+mermaid-marking core others can build on (the Markdig-in-PowerToys pattern). |
| **The gate driver + test corpus** (config-driven, licence-scrubbed) | The counted-zero verification method as reusable tooling. |

## Not by purpose (deliberately rejected)

Editing/saving · sync/cloud/accounts · plugin systems and AI assistants ·
installers and auto-updaters · Electron or bundled engines · local HTTP
servers · vaults/file browsers · PDF export (print covers it) ·
telemetry · freemium tiers. Each maps to a named constraint in
`docs/requirements.md` (C-003, Q-003, O32/Q-005, SW-001, FR-001, O9).

## Mission risks to keep honest

- **Code signing** is the hidden prerequisite of "one file, no install"
  (SmartScreen/Gatekeeper); either budget for it or document the
  right-click-open path.
- **"One file" is platform-conditional** (WebView2 / WebKitGTK; macOS
  ships an `.app`).
- **No updater** - the freshness SLA and release cadence are the
  substitute.

## Shipped recently

- `v0.10.5` - tab close fixed (every tab closes on the first click on strip `x`,
  Ctrl+W and File -> Close in any order; lazy survivors read through the one
  open pipeline with their own content) and per-tab scroll memory re-keyed
  across ordinal shifts so closes never jump your place; release advisory
  lock updates (`zbus` family, npm `minimatch`).
- `v0.10.4` - window title bar keeps the stored dark/bright skin on restart
  (DWM frame-flushed mechanism), current compatible libraries with
  advisory-clean tree (`chrono` retired for `jiff` under RUSTSEC-2026-0543),
  faster large-document present and lazy KaTeX JS.
- `v0.10.0` - the community-give-back round: P0 (link-safety gate, CSP +
  hostile fixture, the fidelity trio, lazy mermaid), P1 (browser-parity
  keys, diagram lightbox + dark diagrams, session + geometry restore,
  the embedding freshness SLA + versions in About) and P2 (the give-back
  prep: offline-embed package, mdcore crate + CLI, the counted-zero
  gate + corpus - prepared, published NOWHERE).
- `v0.9.1` - top-landing jumps (browser-true), the window-bar skin fix,
  slug-tolerant fragment links.
- `v0.9.0` - mermaid 13 (new diagram families) + KaTeX 0.19 with the math
  render fixed + the regression net + the platform round.
- `v0.8.1` - the Mermaid file formats (`.mmd` / `.mermaid`) + the
  same-page anchor fix + dependency patches.
- `v0.8.0` - the navigation round: per-tab Back/Forward history with
  buttons, the link context menu, hover popups, external-link colors.

## Delivery log (evidence trail)

The per-item evidence for the decided tiers. Shipped builds are deployed
to `C:\bin` for owner testing; the coordinator commits milestones.

### P0 - complete (2026-12-20)

1. **Link-safety gate** - `link_safety(url)` in `src-tauri/src/links.rs`:
   `http(s)` opens in the default browser as always; `javascript:`/`data:`/
   `vbscript:`/`blob:`/`about:`/`view-source:`/`file:`/`search-ms:` are
   refused (cancelled + logged); everything else (`mailto:`,
   `ms-settings:`, unknown schemes) and every gate-refused local target
   gets a native Ok/Cancel confirmation before any OS handler - fail-closed.
   The research round's finding that drove it: `[click](setup.bat)` used to
   launch silently. Unit pins the 9-way scheme table. (Purpose: a document
   can never become a launchpad.)
2. **CSP + hostile fixture** - `security.csp` in `tauri.conf.json`
   (script-src 'self', object-src 'none', base-uri 'self',
   form-action 'none'; img-src allows https/http/data/blob for FR-042's
   gated remote images); `testdata/hostile-html.md` proves raw author HTML
   renders as escaped text. The probe that mattered: inline raw HTML
   arrives as `Event::InlineHtml`, a different variant from block
   `Event::Html` - both now map to `Event::Text` in mdcore. (Purpose:
   raw-HTML escaping is a tested requirement, not a dependency default.)
3. **Fidelity trio** - GitHub alerts (pulldown-cmark's own `ENABLE_GFM`
   flag -> its `markdown-alert-*` classes -> tinted CSS panels), YAML
   front matter (`ENABLE_YAML_STYLE_METADATA_BLOCKS` -> GitHub's
   key/value table; std-only line parse - D2 forbids a YAML crate), and
   `\(...\)` / `\[...\]` math (normalize_backslash_math() before parse -
   established practice; post-parse is impossible because pulldown
   CONSUMES the escape backslashes). Copy source for backslash formulas
   is the canonical `$..$` form (recorded bound). (Purpose: real-world
   and AI-written documents render as authored.)
4. **Lazy modular mermaid** - the engine is injected on first diagram
   (single-flight), never at launch: a diagram-less document never parses
   the 2.6 MB engine. Two root-caused regressions fixed en route:
   `mermaid.render` is NOT reentrant (a serialized render queue is the
   established pattern), and Tauri's CSP asset-modification invalidates
   `'unsafe-inline'` per spec - which mermaid's inline SVG theme CSS
   needs. The CSP ships VERBATIM (`dangerousDisableAssetCspModification:
   true`; safe because `withGlobalTauri: false` means Tauri injects
   nothing needing a hash) with its security directives intact, pinned
   by a config test. (Purpose: faster launch, less memory.)

Also in P0's round: the community-give-back constraints C-007/C-008/C-009
landed in `docs/requirements.md`, the give-back map in
`docs/architecture.md`, and this roadmap. Gate at the round's end: 196
tests (153 + 28 mdcore + 12 + 3), six commands PASS 0/0 counted.

### P1 - in progress

1. **Browser-parity keys** (done, 2026-12-20) - middle-click / Ctrl+click a
   document link opens it in a new tab (the `/__mv_open_tab/` marker swap,
   the context row's own channel); Ctrl+Tab / Ctrl+Shift+Tab cycle the tabs
   (through the existing `tab_action` message - no new crossing); and
   Ctrl+Shift+T reopens the last closed tab via the NEW field-less tenth
   message `reopen_closed_tab` (AR-10: the closed-tab stack is shell
   memory, bounded to ten, newest-first, inert when empty - the `Back`
   family's pattern). Shortcut help grew its lines (incl. a Forward line
   the AR-8 round never added - a FR-034 truth gap now closed). Units:
   the closed-stack pop order/bound/inert-end, the nine-arm dispatch pin,
   the help-truth pins (every advertised chord names its shipping arm).
   Live-verified end to end (screenshots): two tabs via single-instance
   forwarding, Ctrl+Tab switches, Ctrl+W closes, Ctrl+Shift+T reopens.
   Bound recorded: a reopened tab appends (dedupe activates an open
   target); Ctrl+click on a same-document fragment keeps the in-page jump
   (FR-002's dedupe forbids a second tab of the same document); the
   mouse-gesture half is unit-pinned but not synthetic-input-captured
   (the machine's input races make mouse capture unreliable - owner-run
   is authoritative there).
2. **Diagram zoom/pan + dark diagrams** (done, 2026-12-20) - clicking a
   rendered diagram opens the established lightbox (modal stage + the
   figure CLONE - the document keeps its own figure and copy corners):
   wheel zooms toward the cursor (crisp vector), drag pans, double-click
   resets to fit, Esc / scrim / button close. Dark skin renders diagrams
   with mermaid's own dark theme (the established solution - the engine
   ships `theme: "dark"`) on a matching dark canvas (`#333`, the theme's
   own ground - the live capture proved dark-theme edges vanish on a light
   one, the watch item's own trap reversed); light skins keep the fixed
   light canvas watch item (a) ruled. A skin flip re-renders filled
   diagrams through the one fill path and closes the viewer. FR-047
   recorded (Purpose line; amends FR-014's figure-pixels fence + design's
   watch item (a) for dark only). C-009: zoom/pan pattern adopted with no
   dependency (panzoom/medium-zoom exist; the modal shell is ours either
   way and the transform math is elementary). Pins:
   `the_diagram_viewer_and_the_dark_retheme_are_pinned` (the arms, one
   fill path, theme-at-render, flip retheme, print-hide) + the print
   palette anti-drift pin grew the `--mv-figure-canvas` pair. Live-verified
   (screenshots): dark flowchart on dark canvas; click opens the viewer;
   4x wheel zooms; Esc closes with the document intact.
3. **Session + window-geometry restore** (done, 2026-12-20) - the ONE
   config-dir record grows two keys (FR-048): `geometry` (position + size
   + maximized; saved on move/resize throttled to 1/s, flushed at close
   and File->Exit; restored clamped to the current monitor) and `session`
   (the tab paths + active index; saved on every tab-shape change through
   the seam's write-on-change - the copy's own compare is the gate, no
   flag can miss a mutator; restored LAZY: tabs return payload-less, the
   active one reads at once, an unread tab's activation runs the one open
   pipeline, and an argv document still wins). Cap 20 tabs. C-009:
   `tauri-plugin-window-state` exists (established) but splits state
   ownership across two files/lifecycles against SW-007's one-record seam
   and the session half has no established solution (app data) - the
   established patterns (the `recent` emission/compose rule, payload-less
   tabs) adopted in our record, recorded like the diagram-viewer precedent.
   The old "no window geometry, no window state" fence amended (FR-048;
   C-003 kept: paths + five numbers, never content). Units: the record
   round-trips (geometry/session/caps/emission rules/pre-P1 records read
   fine), the lazy restore + read-target, the clamp; pins: the wiring +
   the widened setup order. **Owner-found defect (2026-12-20, "the window was
   super small"), root-caused and fixed:** the window's create-time events
   fire BEFORE setup's restore (tauri builds the config windows first), so
   the saver persisted the pre-restore pre-layout rect and the 1 s throttle
   suppressed the corrected save - force-kills (the deploys) kept the
   garbage. Fix: the saver ARMS only after the restore (create/restore
   events never persist), a sub-200x150 capture never saves (pre-layout
   noise), and a sub-400x300 stored size keeps the config default (heals a
   corrupted record). Live-verified: the force-kill cycle keeps the record
   and the rect round-trips; a corrupt 120x90 record relaunches at the
   config default. 204 tests, gate PASS 0/0.
4. **Embedding freshness SLA + versions in About** (done, 2026-12-20) -
   "always current embeddings" as a promise (FR-049). The About dialog
   names the bundled engines at its top (`Bundled engines: mermaid 13.0.0,
   katex 0.19.1, highlight.js 11.13.0`) - GENERATED from the locked tree
   by gen-credits (the shown version IS the locked one; gate 6's
   regenerate-and-compare keeps it honest). The SLA's three legs:
   visibility (the line), automation (`.github/dependabot.yml`, the
   established solution - GitHub's built-in dependency PRs, npm weekly /
   Cargo monthly, each gated by CI), and the runbook cadence (`npm
   outdated` joins the weekly online run; at every release cut the engines
   SHALL be current or the gap carries a written per-engine rationale; a
   gap older than one release cycle escalates). C-009: Dependabot = the
   established freshness solution, adopted as config (no external
   service, nothing published). Note: the known accepted katex advisory
   is discharged by the 0.19.1 bump (recorded in system.md). Pins: the
   About-line contract (the three engines' versions = the lock's; the
   generator refuses to render without one). 204 tests, gate PASS 0/0.

### P1 COMPLETE (4/4). P2 - the give-back prep (prepared, published NOWHERE):

**Owner live-testing round (2026-12-20, after v0.10.0):** three reported
defects/design rulings, all root-caused and fixed - the black-and-white
diagrams (P0's mermaid round), the super-small window (the pre-restore
geometry capture), and the Contents bar (first a trap - an overlay with
no reachable close; then ruled: a LEFT PANEL below the measured top bar,
beside the document, per-document, no close button - the toggle closes
it, Esc too). Shipped as `v0.10.1` (the close route) and `v0.10.2` (the
panel ruling); each pinned (`the_contents_bar_opens_and_closes_is_pinned`,
the geometry wiring pins).

1. **Offline-embed npm-ready package** (done, 2026-12-20) -
   `packages/offline-embed/` (`@mcnopper/offline-embed` 0.1.0): the
   pinned offline dists of mermaid + KaTeX + highlight.js, their license
   texts verbatim (NOTICE.md), a version manifest with per-file sha256,
   and one copy API + CLI (`embed.mjs`, Node stdlib only). The assembler
   (`tools/gen-offline-embed.mjs`, `npm run build:offline-embed`) reads
   the LOCKED tree only (no network, never "latest") and is
   deterministic; the generated parts are build products (gitignored -
   the gen-credits precedent). C-009: each engine ships its own dists
   (copied verbatim); highlight.js ships NO prebuilt browser build
   (measured in build-frontend.mjs) so its asset is ASSEMBLED with the
   pinned esbuild-wasm - the vanilla common set for the community
   package. The offline meta-package has no established equivalent (the
   roadmap's own claim checked) - built per npm conventions. Verified:
   `npm pack --dry-run` = 70 files / 4.2 MB unpacked, the consumer path
   (`embed.mjs <target>`) copies assets + manifest + notices and names
   the engines. Prepared, published NOWHERE (the owner's rule). Pins:
   `the_offline_embed_package_is_pinned` (the trio, the locked-tree rule,
   the checksums, the copy API + CLI, the generated-parts gitignore).
2. **mdcore crate + headless CLI** (done, 2026-12-20) - the give-back
   map's mdcore row, crates.io-READY (prepared, published NOWHERE):
   registry metadata (repository/readme/keywords/categories + the MIT
   LICENSE inside the crate), the crate README (the lib contract + the
   CLI), and the `mdcore` headless binary - the thinnest wrapper over
   `render_document` / `render_mermaid_document` (stdin/file in, a
   self-contained page or `--fragment` HTML out, `-o` for files, `.mmd`
   via `--mermaid`; contained diagnostics to stderr, one document per
   run). C-009: the CLI parsing is std-only hand-rolled - the dependency
   tree stays pulldown-cmark alone (D2's promise at its purest; clap was
   the established alternative and was rejected for exactly that
   tree-shape reason, recorded). Verified: the two CLI units (the
   one-document arg contract, the escaping page wrapper), `cargo
   package` = 9 files / 22.9 KiB and the .crate COMPILES standalone,
   `cargo publish --dry-run` reaches the upload step and aborts
   ("aborting upload due to dry run"), and a live stdin smoke (page mode
   + the .mmd placeholder path). Pins:
   `the_mdcore_crate_is_crates_io_ready` (the metadata, the D2
   dependency section, the CLI's two entry points, the README).
3. **Gate driver + test corpus** (done, 2026-12-20) - the give-back
   map's verification-gate + fixtures rows, npm-ready (prepared,
   published NOWHERE): `packages/verify-gate/` - the counted-zero
   doctrine GENERALIZED into a config-driven driver (steps + counting
   rules + the project's approved-license list all in `gate.config.json`;
   the npm license inventory counts BY LICENSE VALUE, never by package
   name, and the driver holds no policy of its own), plus the
   licence-scrubbed corpus (`corpus/`, CC0-1.0, six synthetic
   known-answer documents + their manifest). C-009: pre-commit /
   MegaLinter are the established step-config runners, but neither
   carries the counted-zero iff-exit doctrine (their models are
   hook-per-file / lint-wrapper) - the declarative config SHAPE adopted,
   the counting engine ours, recorded. Verified three ways (the
   doctrine's own proofs): a clean config PASSes (exit 0); a failing step
   FAILs (the safety floor counts the non-zero exit); findings in the
   OUTPUT with a zero exit are COUNTED ("counted, not eyeballed"). The
   app's own `tools/verify.mjs` stays the app's tuned gate - consolidating
   it onto the package is the named next step (recorded, never silent).
   Pins: `the_verify_gate_package_is_pinned` (the doctrine absolutes, the
   config shape, the CC0 corpus, the known-answer manifest).

### P2 COMPLETE (3/3). Release prep next.

## Delivery log - 2026-12-26 maintenance round (libraries, performance, window-bar skin)

Owner request (2026-12-26): "Update to latest compatible used libraries.
Improve startup and runtime performance and finally fix the dark and bright
skin bug in the window panel when restarting the markdownviewer."

**Purpose (C-008):** a fresh, advisory-clean dependency tree that stays
maintainable; faster launch and large-document present without touching
closed contracts; and a window title bar that shows the chosen skin after a
restart, every time - for the owner using the viewer daily.

### 1. Library currency and advisory hygiene (done, verified)

- **Cargo tree** (`cargo update`, full semver-compatible lock update; no
  `Cargo.toml` range widened): `tauri` 2.12.7 -> 2.13.1 (matches locked
  `@tauri-apps/api` 2.13.0), `tauri-runtime-wry` -> 2.14.0, `wry` 0.57.4 ->
  0.58.2, `tao` 0.37.3 -> 0.38.0, `tauri-build` -> 2.8.1, `tauri-plugin-dialog`
  2.8.4 -> 2.9.0, `pulldown-cmark` -> 0.13.6, `notify` 9.0.1, `serde` 1.0.230,
  `serde_json` 1.0.157, plus transitive updates. D1-D7 crate edges and
  `mdcore`'s pulldown-cmark + std purity (D2) untouched.
- **`chrono` retired under `RUSTSEC-2026-0543`** (online advisory run found
  `chrono is unmaintained`, all versions affected, no safe upgrade): replaced
  in its ONE datetime slot with `jiff` 1.1.1 - the advisory's own recommended
  alternative (`Unlicense OR MIT`, both on the approved sixteen), keeping
  `%Y-%m-%d %H:%M:%S` local formatting in Properties. Pure helper
  `format_timestamp_in_zone` unit-tested on exact epoch/offset vectors
  (`1970-01-01 00:00:00` UTC, `1969-12-31 19:00:00` at -05:00, sub-second drop).
- **npm updates:** `katex` 0.19.1 -> 0.19.2 (`MIT`; refreshes bundled
  `dist/` and About's generated engines line), `typescript-eslint` 8.74.0 ->
  8.77.0, `typescript` 5.9.3 -> **6.0.3** (latest inside `typescript-eslint`
  8.77.0's peer `>=4.8.4 <6.1.0`; `tsc --noEmit`, ESLint `--max-warnings=0`
  and build all exit 0). **Left at latest compatible with rationale:**
  `typescript` 7.1.2 (outside `<6.1.0` peer - incompatible with
  `typescript-eslint` 8.77.0), Rust `tauri` 3.0.0-alpha.7 (alpha prerelease -
  stable 2.13.1 used), `mermaid` 13.0.0 / `highlight.js` 11.13.0 / `eslint`
  10.17.0 / `@tauri-apps/api` 2.13.0 already latest stable.
- **`deny.toml` visible policy diff:** 32 obsolete `skip` entries removed
  (their versions left the graph in the update), 1 new narrowly-scoped
  Linux **build-script-only** skip added (`system-deps@7.0.8` via
  `soup3-sys 0.9.0` vs `system-deps` 9.0.1 in gtk-rs 0.19 build scripts -
  unavoidable upstream build metadata from Tauri 2.13's `webkit2gtk` 3
  chain, never linked into the binary; verified `cargo update -p ... --precise`
  rejects 9.0.1). Net skips **47 -> 16** (`grep -c` measured 16 entries).
  `skip` reason version notes refreshed from `Cargo.lock`.
- **Online advisory scan (runbook, network on, after lock changes):**
  - `cargo deny check advisories` after `jiff` swap: **`advisories ok`, exit 0**.
  - `npm audit`: **`found 0 vulnerabilities`, exit 0** (141 packages).
  - Gate step 6 (offline supply chain): `bans ok, licenses ok, sources ok` and
    npm inventory **140 packages, 0 off-list/missing**; credits freshness 0.

### 2. Skin on restart - root-caused and fixed at the DWM layer (done, verified)

- **Baseline failure reproduced quantitatively** on this reference machine
  (OS apps = light, `AppsUseLightTheme = 1`): stored `dark` cold restarts
  failed **5/10** at +2.5 s with a pale caption background (`R=229` avg) and
  white text while menu mark = `Dark` and `DWMWA_USE_IMMERSIVE_DARK_MODE`
  read `1` (PrintWindow `PW_RENDERFULLCONTENT` measurement, immune to
  occlusion; user `view-settings.json` backed up and restored byte-for-byte
  after every run).
- **Why `v0.9.1` and `v0.10.3` pins missed it** (read from `tao 0.37/0.38`,
  `wry 0.57/0.58`, `tauri-runtime-wry` sources and verified live): `tao`
  `set_theme` is a same-value no-op on `preferred_theme`, and `pin_theme`'s
  `None`-then-target cycle wrote **opposite `DWMWA_USE_IMMERSIVE_DARK_MODE`
  values microseconds apart with no DWM composition flush between them**.
  DWM coalesces the pair: attribute ends at `1` and text policy updates to
  light-on-dark, but the caption background brush never recomputes. The
  same cycle also queued two `ThemeChanged` events -> two WebView2
  `SetPreferredColorScheme` calls -> two page media-query flips.
- **Empirical discrimination on stuck windows (outside-in tests):**
  same-value `DWM20` rewrite + `RedrawWindow` healed **0/8**;
  `AllowDarkModeForWindow`/`SetWindowTheme`/`WM_NCPAINT` variants failed;
  `DWMWA_CAPTION_COLOR` explicit override fixed one but **poisoned the
  window's later switches permanently** (never used - hardcoded colors are
  wrong for Bright/System). The working primitive is **opposite value +
  `DwmFlush()` + target value + `DwmFlush()`**: healed **8/8** (80 ms gap)
  and **6/6 with 0 ms sleep** (~32 ms total for the two flushes).
- **Fix (`src-tauri/src/main.rs`):** `pin_theme` calls `window.set_theme(target)`
  **once** (no unflushed `None` cycle - also removes the double
  WebView2 media-query flip at startup), then on `#[cfg(windows)]` runs
  `refresh_caption_frame` (`std` `extern "system"` to public `dwmapi`
  `DwmSetWindowAttribute` + `DwmFlush` - **no new crate, no Cargo.toml
  dependency edge**, public `DwmFlush` frame separation between the opposite
  and target values ending at `target`'s dark flag so tao's
  `preferred_theme`/`current_theme` stay in sync with DWM). `System` never
  forced through explicit values (`caption_dwm_values(Skin::System) == None`).
  `on_page_load` re-pin now reads the seeded session `settings::current_skin()`
  instead of a second disk read of `view-settings.json` (and reflects any
  mid-load menu choice). Non-Windows builds exclude the DWM helper by cfg.
- **Live verification on final build (updated Tauri 2.13.1):**
  - Restarts with stored Dark: **0 failures / 20** (caption `R=27-28`,
    `dwm20=1`, mark `Dark`); stored Bright: **0 failures / 20** (`R=227-228`,
    `dwm20=0`, mark `Bright`). Baseline same script on old build: **5/10 dark
    restarts failed**.
  - 20 live native menu switches (Dark<->Bright, `Dark -> System` and
    `Bright -> System`): **0 failures / 20** (`System` with OS apps light
    correctly shows light caption `R=228-242`, `dwm20=0`, mark `System`).
  - Visual strip inspection (`PrintWindow`): dark title bar with crisp light
    title text and dark menu bar.
  - Pins updated (`pin_theme` single target call, negative on
    `window.set_theme(None)` inside `pin_theme`, DWM refresh presence) + unit
    test `caption_dwm_values_map_explicit_skins_and_leave_system_to_os`.

### 3. Startup and runtime performance (done, measured on reference machine)

Only changes with measured wins were made; micro-tweaks that measured at
~0.3 ms per 200 calls (`mermaid.initialize` caching), ~1.2 ms per 1,054
buttons (TOC list skip when closed), or pinned `setTimeout(resolve, 0)`
pagination yields were **deliberately not touched** (no churn for noise).
- **1) `fnv1a64` BigInt -> exact 16-bit limb arithmetic** (`render-surface.ts`):
  the position hash ran ~14 MB of UTF-8 bytes through per-byte BigInt
  xor/mul/mask synchronously inside `present()` (~374 ms on a 12 MB buffer in
  V8, ~7.5x slower than limb math on 1.2 MB). Limb version is **bit-identical**
  (so every stored `localStorage` position key remains valid) and **~5-7x
  faster wall time** (~70 ms vs ~374 ms on 12 MB). Tested headlessly in gate
  command 4 (`fnv1a64_limb_math_matches_bigint_reference_and_known_vectors`)
  by executing the real TS function via `node` against an independent BigInt
  reference over 60 deterministic vectors + fixed vectors, with a negative
  control. `TextEncoder` instance reused per present.
- **2) Lazy KaTeX JS on first math block** (mirrors P0's lazy mermaid pattern):
  `<script src="./assets/katex.min.js">` removed from `index.html`; single-flight
  `ensureKatex()` injects it on first math placeholder inside `resolveBlock`'s
  existing try/catch (load failure = contained badge + `block-error`, FR-007).
  `katex.min.css` stays linked so math layout/fonts never race. Source pins
  added. Live check: math-free document never fetches `katex.min.js` and
  `window.katex` stays `undefined` (code highlight still runs, 0 badges);
  rich document (`$..$`, `$$..$$`, `\(..\)` + mermaid) renders **4/4 KaTeX
  formulas + 1 mermaid SVG with 0 badges**.
- **3) Skin pin path cleanup above** also helps startup on pinned skins:
  no `None` round-trip on tao, no duplicate WebView2 `SetPreferredColorScheme`
  flips (no redundant `rethemeDiagrams` pass on launch), and one fewer
  `view-settings.json` read at page load.

**Measured before/after on the reference machine** (safe temp-dir harness,
no `taskkill` by name, record restored byte-for-byte, warm runs stated):
- Large-document & F5 runs (`big-present-bench.mjs`, identical harness):
  - 1 MB cold to all placeholders filled: median **742 ms -> 561 ms (-24%)**;
    `navStartFromSpawn` median **315 ms -> 240 ms**.
  - 1 MB F5 to refreshed filled paint: median **228 ms -> 170 ms (-25%)**;
    F5 DOM swap median **94 ms -> 48 ms**.
  - 10 MB cold to all placeholders filled: median **2699 ms -> 2282 ms (-15%)**;
    10 MB F5 to refreshed filled paint: median **1778 ms -> 1390 ms (-22%)**.
- `bench.mjs` runs (5-sample `bench` 1 MB poll): 1 MB cold median moved
  **517 ms -> 557 ms** (2 early post-build runs at 627/673 ms vs rest at
  539-557 ms - run variance on warm cache; both far inside the 2.0 s budget,
  ~3.6x headroom); `bench.mjs` 10 MB `presentedAtMs` **2702 ms -> 2070 ms**
  and 10 MB process-tree peak RSS **940 MiB -> 826 MiB** (826 MiB already
  observed with libraries-only update - attributed to the updated
  Tauri/wry tree, not claimed as a perf-edit effect).
- **All four stated thresholds hold with margin on every measured run:**
  NFR-PERF-001 1 MB (561 ms / 517 ms warm vs 2.0 s), NFR-PERF-002 100 KB watch
  paint median **135 ms** (vs 138 ms baseline) and F5 median **24 ms** (vs
  22 ms) vs **300 ms**, NFR-PERF-003 empty FCP **144-164 ms** page vs **1.5 s**,
  NFR-MEM-001 10 MB peak RSS **826-827 MiB** (final) vs **1,600 MiB**.

### Gate verdict and honest scope (2026-12-26)

- **Six-command gate (`node tools/verify.mjs`): PASS - 0 errors, 0 warnings**
  (steps 1-6 all exit 0; 213 Rust tests pass, 0 fail; npm inventory 140
  packages, 0 off-list; credits freshness 0). Online advisory run: `cargo deny
  check advisories` `advisories ok` and `npm audit` 0 vulnerabilities.
- **Release disposition (owner, 2026-12-26: "make a release, so commit and
  push and put to c:\bin"):** released as **`v0.10.4`** (version bumped in
  all manifests, `CHANGELOG.md` `[0.10.4]` section, committed and pushed on
  `main`, annotated tag `v0.10.4`, and the gated `0.10.4` release exe
  deployed to `C:\bin`). Windows title-bar mechanism verified live here;
  macOS/Linux compile only via `cfg` exclusion here (cross-platform `verify`
  CI covers them on push). Live OS-theme registry flip under `System` was not
  performed (owner's OS theme left untouched). Repo `measure-*.mjs` scripts
  contain `taskkill /IM MarkdownViewer.exe /F` by name - not run by this work
  (safe PID-scoped temp harnesses used instead; scripts left unedited).

## Delivery log - 2027-01-01 tab-close defect fix (owner report; gate green, live verified)

**Purpose (C-008):** Every open tab must close on the first click (strip `x`,
Ctrl+W, or File->Close), in any order, showing the surviving tab's own
document - so daily-driver session users are never trapped closing or
activating other tabs to get a stuck tab to close.

**Owner report (2027-01-01):** "i just had several tabs open. however,
closing some of them does not work properly. i have first to close others
until i can close all."

### Root cause (two compounding defects in `v0.10.4`'s `ShellState::close_tab`)

Regression window: FR-048 lazy session restore (`v0.10.0`) made
`TabEntry.payload == None` (unread lazy tab) a normal state, exposing a
broken survivor lookup in `close_tab`:

1. **Wrong survivor read before removal:** for an active close with
   `index + 1 < len`, `close_tab` computed `survivor = index` BEFORE
   `tabs.remove(index)` - `self.tabs[index].payload` is the CLOSED tab's own
   payload. After removal it activated post-removal slot `index` (the NEXT
   tab) via `activate_slot(survivor, next)` with the CLOSED tab's payload.
   Result: the closed tab leaves the strip, the next tab is marked active,
   **the closed tab's document stays on screen**, and the new active tab's
   own `TabEntry.payload` is never filled (`None` for an unread lazy session
   tab). Last-position closes only worked by index coincidence (`len - 2`
   pre-removal equals the new last index).
2. **Refusal cascade from `None` payload:** with `self.active` on the next
   tab whose `payload` is `None` (lazy session tab), `current_payload()`
   returns `None`, and `let next = next?` in `close_tab` (before any removal)
   turns closes into inert refusals - background `x` (`current_payload()`
   `None`), active `x` (neighbour `None`), and Ctrl+W / File->Close
   (`close_document` did `let _ = self.close_tab(active)`, swallowing
   `None`, and `pipeline::close_document` then saw `current_payload() == None`).
   Independently, Ctrl+W on a last-position active tab whose previous
   neighbour is an unread lazy session tab hit `tabs[len - 2].payload == None`
   and failed on the very first press. Clicking or closing other tabs refills
   caches through `run_open` / `activate_tab` - which is why the owner had
   "to close others until i can close all".

### Fix (at the owning layers; zero contract/wire/dependency changes)

- `src-tauri/src/state.rs`: new `CloseOutcome` enum -
  `Present(RenderPayload)` for a cached presentation (`Empty` on last close)
  or `ReadSurvivor(PathBuf)` for an unread lazy survivor whose path must run
  through the one open pipeline. `close_tab` now mutates on EVERY in-range
  ordinal: pushes the bounded `closed_tabs` stack, drops the closed tab's
  `viewer` watch (active close) or parked watch (entry removal), removes the
  entry, selects `survivor` POST-removal (`index.min(len - 1)` on active
  close, `self.active` after index adjustment on background close), and
  either activates with the survivor's OWN cached payload or sets
  `viewer = Empty` with `active = survivor` and returns `ReadSurvivor(path)`.
  `None` now means ONLY out-of-range ordinal (checked first, zero mutation).
  `close_document` returns `Option<CloseOutcome>` and delegates to
  `close_tab(active)` (never swallows it; `None` only when no tab exists).
- `src-tauri/src/pipeline.rs`: one `finish_close` tail shared by
  `close_document` (Ctrl+W + File->Close) and `tab_action`'s `Close` arm:
  `Present` -> `present` (one `render` with the matching payload and
  `tab_infos()`); `ReadSurvivor` -> `run_open` (dedupes onto the survivor's
  existing tab - fills its `payload` and watch, no duplicate tab, ONE render
  emission, no intermediate `Empty` flash, no departure pushed onto the
  survivor's history; a failed survivor read presents `Unreadable` with that
  survivor tab active). Inert `None` ends are logged (`trace` + `eprintln`).
- Closed `docs/` untouched; message count and wire shapes unchanged
  (`TabAction` stays ordinal-only, `RenderView` unchanged), capabilities,
  manifests, `Cargo.lock`, `package-lock.json`, `localStorage` keys all
  unchanged.

### Tests and gate

- 3 new deterministic unit tests in `state.rs` (active closes through lazy
  right AND left neighbours across both `close_tab` and `close_document`,
  `session_snapshot` / strip coherence / `closed_tabs` order / `Empty` end;
  background lazy closes + out-of-range negative controls that also assert
  `closed_tabs` got nothing; real watcher proving the closed active tab's
  watch releases BEFORE the lazy survivor's read lands) + extended wiring
  source pin in `main.rs` (`CloseOutcome` signatures, no `let _ =` swallow,
  `finish_close` + `ReadSurvivor -> run_open` routing). Rust tests **216**
  pass (was 213; shell binary 171, was 168).
- **Six-command gate (`node tools/verify.mjs`): PASS - 0 errors, 0 warnings**
  (steps 1-6 all exit 0; 216 Rust tests pass at this step; after the scroll
  companion below landed, the re-run with BOTH fixes passes 0/0 with **217**
  Rust tests, shell binary 172; npm inventory 140 packages, 0 off-list;
  credits freshness 0).

### Live evidence on the reference machine (real WebView2, real DOM clicks + chords)

Safe temp-dir CDP harness (outside the repo): PID-scoped close with path
check (no `taskkill /IM`, repo `measure-*.mjs` not run), refused to run if
any `MarkdownViewer` process existed beforehand, user's `view-settings.json`
backed up as raw bytes and restored byte-for-byte in `finally` (verified
`Buffer.compare == 0` and original keys intact; 0 leftover processes after
runs). Four distinct `.md` files with unique `<h1>` markers so the tab strip
and the displayed document are checked INDEPENDENTLY.

- **Pre-fix `C:\bin\MarkdownViewer.exe` (0.10.4) - FAIL-TO-PASS negative control:**
  - Lazy session `[alpha, beta, gamma, delta]`, active `beta` (`×` strip
    close buttons and Ctrl+W dispatched through `render-surface`/`bridge`):
    **1/9 checks passed, 8 failed** - closing active `beta` dropped `beta`
    from the strip and marked `gamma` active **while `beta`'s `<h1>` stayed
    on screen**; subsequent `×` clicks on `alpha` (background lazy), `gamma`
    (active) and `delta` ALL failed (same 3 tabs stayed open); Ctrl+W with
    active last tab `delta` failed **4/4 presses** (all 4 tabs stayed open).
  - All four tabs visited (every payload cached): closing non-last active
    `gamma` left `active: delta.md` with **`GAMMA` `<h1>` still displayed**
    instead of `delta` (FAIL).
- **Fixed `target\release\MarkdownViewer.exe` (built by gate step 3):**
  - Same two matrices: **9/9 checks passed, 0 failed** (every `×` and Ctrl+W
    closes the intended tab and renders the survivor's OWN `<h1>` through
    lazy neighbours to the `Empty` view with the strip hidden) and the
    all-cached non-last close shows `delta` active with `DELTA` content (PASS).
  - Extra legs: `Ctrl+Shift+T` after closes reopens the newest closed tab
    first; 3x `Ctrl+Shift+T` after the Ctrl+W chain reopens
    `alpha -> beta -> gamma` in newest-first order with no duplicate tabs.

### Companion fix (owner: "fix it", 2027-01-01): per-tab scroll memory survives ordinal shifts

**Purpose (C-008):** Reading or comparing several open documents must not
lose or jump your place when you close another tab - each tab keeps its OWN
remembered scroll position for the whole session, regardless of which other
tabs close around it.

**Defect (found while verifying the close fix):** `render-surface.ts` kept
`tabScrollOffsets` in a `Map` keyed by ordinal `tab.tab` (the Vec index) and
compared `active` against the previous ordinal `lastActiveTab`. Closing a
background tab at ordinal 0 while reading tab 1 at ordinal 1 made the active
tab's ordinal change from 1 to 0: `applyTabs` treated that pure close as a
tab SWITCH (`active !== previousActive`) and restored
`tabScrollOffsets.get(0)` - the CLOSED background tab's scroll offset! On
later switches, other ordinals still held pre-close numbers, mixing positions
across tabs.

**Fix (`frontend/render-surface/render-surface.ts`):** new pure helper
`nextTabScrollState(previousTabs, nextTabs, previousOffsets, previousActive,
currentScrollY)` called from `applyTabs` before any DOM swap (while outgoing
`window.scrollY` is still on screen):
- Aligns old and new `TabInfo` lists and re-keys `tabScrollOffsets` to each
  SURVIVING tab's new ordinal (closed tabs' entries drop out; nothing keyed
  by stale ordinals survives).
- **DS-032 (b) / AR-5 never-store rule held literally:** alignment compares
  `nextTab.path === oldTab.path` inline ONLY - never assigned to a variable,
  never a `Map`/`Set` key, never an object field, never `localStorage`
  (checked by grepping every `path` line in the helper: only `===`/`!==`
  comparisons). `body.title = tab.path` tooltip write and `lastTabs`
  handling unchanged. Fallback to `label` runs only for `path`-absent rows.
- Save/restore rules:
  - Displayed tab SURVIVES (background close, even before active tab, or
    re-present): outgoing live `window.scrollY` is saved under its NEW
    ordinal and `pendingTabRestore` is `null` - **zero scroll jump**.
  - GENUINE switch to a different tab: restores THAT tab's own remembered
    offset (`null` -> content-hash restore when none), never a neighbour's.
  - ACTIVE tab CLOSES: closed tab's `window.scrollY` is NOT written anywhere;
    survivor takes its OWN remembered offset if it has one (`null` -> hash
    restore otherwise).
  - Last tab closes / Empty: map cleared, `lastActiveTab` and
    `pendingTabRestore` both `null` (unchanged).

**Headless test (`menu_dispatch::tab_scroll_offsets_follow_tabs_across_closes_and_switches`
in `main.rs`):** extracts the SHIPPED `nextTabScrollState` from
`render-surface.ts` and runs it in `node` against an independent
`docId`-keyed model (paths used only in the test oracle, never in page code):
5 hand-built edge cases (bg close before active, identical `readme.md`
filenames in two folders with distinct paths, active close to remembered
survivor, last-tab Empty clear, `path`-absent label fallback) + **400 seeded
random sequences x 50 deliveries = 20,000 deliveries** every one checked for
exact `offsets` map equality, `lastActiveTab` and `pendingTabRestore` + a
negative control running the PRE-FIX logic through the same checker and
asserting the checker rejects it. Passed.

**Gate and live evidence (both fixes together in one build):**
- `npm run build` (`tsc --noEmit` clean) + `node tools/verify.mjs`: **PASS -
  0 errors, 0 warnings**, all six steps exit 0, **217 Rust tests** pass
  (172 shell binary, was 168 before this round), eslint/clippy/fmt 0/0, npm
  140 packages 0 off-list, credits 0.
- Live WebView2 scroll run (safe PID-scoped temp harness, fresh-salted tall
  documents so `localStorage["positions"]` never collides with or clears the
  owner's entries, record restored byte-for-byte, 0 leftover processes):
  tabs scrolled to `alpha = 800`, `beta = 2000`, `gamma = 3200`, switched back
  to `beta` (both builds restore `beta` at **2000** PASS):
  - **Pre-fix `C:\bin`:** closing background `alpha` jumped `beta` from
    **2000 -> 800** (`alpha`'s offset on `beta` - FAIL no-jump); switching
    next to `gamma` restored **y = 1998** instead of `3200` (FAIL - corrupted
    ordinal slot).
  - **Fixed `target\release`:** `beta` stayed at **2000** after closing
    `alpha` (zero jump, PASS), and switching to `gamma` restored **y = 3198**
    (~3200, `gamma`'s OWN offset, PASS).
  - Combined build re-ran the close matrices too: **9/9 close checks PASS**
    and all-cached non-last close PASS.

### Release disposition `v0.10.5` (2027-01-01, owner: "release")

- **Authorized and cut as `v0.10.5`:** version bumped everywhere it is stated
  (`Cargo.toml`, `src-tauri/Cargo.toml` package + 3 path dep versions,
  `Cargo.lock` 4 workspace entries, `package.json`, `package-lock.json` 2
  entries, `src-tauri/tauri.conf.json`, regenerated `src-tauri/credits.txt`
  starting `MarkdownViewer 0.10.5`), `CHANGELOG.md` `[0.10.5]` section added
  above `[0.10.4]`.
- **Pre-release online advisory scan (T-006 runbook) found new advisories
  since `0.10.4` - all fixed, none accepted:**
  - First run: `cargo deny check advisories` failed on 4 `zbus`/`zvariant`
    advisories (`RUSTSEC-2026-0724`, `RUSTSEC-2026-0740`, `RUSTSEC-2026-0741`,
    `RUSTSEC-2026-0752` - `zbus` 5.19.0, `zvariant` 5.15.1 via
    `tauri-plugin-single-instance` Linux D-Bus single-instance chain);
    `npm audit` failed on 2 moderates (`GHSA-p9q2-3w37-w9wr`,
    `GHSA-69rp-mmxg-f33g` via dev-transitive `minimatch` 11.0.19 and
    `@isaacs/nonrecursive-glob-match` 1.1.9). Neither high nor critical, but
    clean in-range lock fixes existed so they were fixed rather than accepted.
  - Lockfile-only updates (`cargo update -p zbus` + `npm audit fix`, then
    `npm ci` and `npm run build`): `zbus` 5.19.3, `zbus_macros` 5.19.3,
    `zvariant` 5.15.3, `zvariant_utils` 4.2.2; npm `minimatch` 11.0.33 and
    `@isaacs/nonrecursive-glob-match` 1.1.15. Zero `package.json` dependency
    spec or Cargo.toml dependency spec changes, zero new packages.
  - **Re-run online:** `cargo deny check advisories` = **`advisories ok`**
    (exit 0; one non-vulnerability `warning[yanked]` on transitive
    `field-offset`, exit unaffected by policy); `npm audit` = **found 0
    vulnerabilities** (exit 0).
  - Bundled-engine SLA: `mermaid` 13.0.0 and `highlight.js` 11.13.0 at npm
    current stable; `katex` held at `0.19.2` with written per-engine
    rationale in `CHANGELOG.md` `[0.10.5]` (0.19.8 same-line patch deferred
    to keep math rendering identical in a hotfix; `npm audit` 0 vulns).
- **Gate and live proof:** six-command gate `node tools/verify.mjs` on
  `0.10.5` = **PASS - 0 errors, 0 warnings**, **217 Rust tests** pass; live
  fail-to-pass on reference machine recorded above (pre-fix 1/9 close checks
  and Ctrl+W 0/4, scroll jump 2000 -> 800 -> fixed 9/9 close checks, scroll
  stable at 2000 and `gamma` restoring ~3200, both on one combined build).
- **Release execution order (no GitHub Release object - tags are releases of
  record):** single release commit on `main` pushed -> cross-platform
  `verify.yml` CI required green on that commit (ubuntu + windows + macos)
  BEFORE annotated tag `v0.10.5` is created and pushed -> gated release
  `target\release\MarkdownViewer.exe` (`FileVersion` `0.10.5`) copied to
  `C:\bin\MarkdownViewer.exe` only when zero `MarkdownViewer` processes are
  running (never overwrite a running exe), verified byte-identical by
  SHA-256. Cross-platform code has no new `cfg` branches; all three OSes
  compile and test it in CI before the tag exists.
