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
