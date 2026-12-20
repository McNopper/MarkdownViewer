# MarkdownViewer development history

> The condensed work record, migrated 2026-12-20 from the owner's local
> ticket store (168 work-records, T-001..T-168) when that tooling left the
> project. The AUTHORITATIVE content of those records lives in this
> repository's own documents - the owner trail (O1..O52) and every
> requirement in [equirements.md](requirements.md), the architecture
> rulings (AR-1..AR-10) in [rchitecture.md](architecture.md), the
> performance envelope in [system.md](system.md), the contracts in
> [design.md](design.md), the shipped detail in [../CHANGELOG.md](../CHANGELOG.md)
> and the git history (its commit messages carry the per-work-item
> evidence). What this file keeps is the CHRONOLOGY - the map of the
> work - which no single git tag carries.

## Eras

- **T-001..T-022 - the V pipeline.** The four stage documents (requirements,
  system, architecture, design) in paired implementation/test arcs,
  implementation parts 1-3 (scaffold + gate; mdcore, frontend, shell;
  the O8 feature set, drag-and-drop), the measured system round (the
  reference machine, the four thresholds), and the first fixes (the
  first-render race, MEM-001's 512 MB -> 1,600 MiB re-scope at T-018).
- **T-023..T-040 - the owner's feature waves O13-O19.** The View menu and
  skins, links interception and external-browser handoff, zoom + A4/print
  layouts, syntax highlighting, reload with retry state.
- **T-041..T-105 - the O20-O42 era.** A4/pagination rounds, the
  packaging/installer cut (O32), the O36 verification wave, tabs (O41,
  AR-4's eighth message), the tab-hover tooltip (O42), the File > Exit
  and remote-image security settings (O43/O44).
- **T-106..T-164 - the O45-O49 era.** Hover popups, the link context menu,
  per-tab Back/Forward history (AR-8's ninth message), the mermaid file
  formats (AR-9), the v0.7.0-v0.9.1 releases and their fixes.
- **T-165..T-168 - the community-give-back round.** The C-007/C-008/C-009
  constraints, the decided P0->P1->P2 roadmap - all recorded in
  [../ROADMAP.md](../ROADMAP.md) with the per-item delivery log.

## Work-record index (168 records)

| Id | Created | Type | Title | Status |
|---|---|---|---|---|
| T-001 | 2026-11-27 | story | [requirements] MarkdownViewer - cross-platform markdown viewer with mermaid + math rendering (owner's rough... | done |
| T-002 | 2026-11-27 | story | [system] MarkdownViewer system definition: choose the optimal cross-platform stack with evidence, confirm t... | done |
| T-003 | 2026-11-27 | story | [architecture] MarkdownViewer architecture: module/library boundaries over the Tauri 2 stack with dependenc... | done |
| T-004 | 2026-11-27 | story | [design] MarkdownViewer design: component contracts, data structures and key workflows over the C1-C8 archi... | done |
| T-005 | 2026-11-27 | story | [implementation] MarkdownViewer implementation part 1: install the Rust prerequisite, scaffold the C1-C8 la... | done |
| T-006 | 2026-11-27 | story | [implementation] Gate advisory coverage: neither cargo-deny advisories nor npm audit runs today (7 known mo... | done |
| T-007 | 2026-11-27 | story | [implementation] Implementation part 2a: mdcore full block/diagnostic pipeline + the four-message ipc-contr... | done |
| T-008 | 2026-11-27 | story | [implementation] Implementation part 2b: frontend render-surface + bridge, bundler and deps, shell open/pat... | done |
| T-009 | 2026-11-27 | story | [implementation] Implementation part 2c: the O8 feature set - W7 search, W8 copy (incl. the clipboard plugi... | done |
| T-010 | 2026-11-27 | story | [implementation] Implementation part 3 (O11): apply the fullscreen capability pair - config + expected pin ... | done |
| T-011 | 2026-11-27 | task | [system] Admit BSL-1.0 to the approved FOSS license list (three mirrors in ONE motion) so the clipboard plu... | done |
| T-012 | 2026-11-27 | story | [test-implementation] test-implementation: verify the unit/contract layer against design's split-table (hom... | done |
| T-013 | 2026-11-27 | story | [implementation] Implementation part 3 (W11): the drag-and-drop open path - shell::drop_intake count gate, ... | done |
| T-014 | 2026-11-27 | story | [test-design] test-design: verify component-level test homes against the design tables (incl. W11's rows, t... | done |
| T-015 | 2026-11-27 | story | [test-architecture] test-architecture: verify library-level conformance (D-rules, gate structure, four-mess... | done |
| T-016 | 2026-11-27 | story | [test-system] test-system: measured system-level verification (perf envelopes on the reference machine, ski... | done |
| T-017 | 2026-11-27 | bug | [design] Design fix (F1): the first-render race - design promises 'never lost' but no replay/handshake exis... | done |
| T-018 | 2026-11-27 | bug | [requirements] Requirements re-scope (F2): MEM-001's 512 MB bound assumed '10 MB of text' - the fixture is ... | done |
| T-019 | 2026-11-27 | bug | [implementation] Packaging (F4): NSIS uninstall leaves the .md key shell + Markdown_backup + OpenWithProgid... | done |
| T-020 | 2026-11-27 | story | [test-requirements] test-requirements: the full acceptance sweep (AC-001..021 oracles, the live REPORT.MD d... | done |
| T-021 | 2026-11-27 | bug | [implementation] First-render fix wiring (T-017): bridge startup Refresh after listen() + state-derived Ref... | done |
| T-022 | 2026-11-27 | task | Docs sync: the 512 MB -> 1,600 MiB citation stragglers (AGENTS.md L155, system.md L338/L341 stale phrasing,... | done |
| T-023 | 2026-11-27 | bug | [implementation] Bug (owner-reported): Ctrl+O does not open the File->Open dialog - the shell-built menu ac... | done |
| T-024 | 2026-11-27 | bug | [implementation] Bug (owner-reported): drag-and-drop does not work - the W11 native drop path was never exe... | done |
| T-025 | 2026-11-28 | story | [design] Design round (O13-O19): the crossing mechanism, links interception, A4+zoom rendering, highlight e... | done |
| T-026 | 2026-11-28 | story | [implementation] Implementation (O13+menu): the View menu + shell-side menu actions - skins via the set_the... | done |
| T-027 | 2026-11-28 | story | [implementation] Implementation (O18): links - mdcore marks scheme-less hrefs, shell navigation interceptio... | done |
| T-028 | 2026-11-28 | story | [implementation] Implementation (O14+O15): zoom (CSS zoom 50-300%, browser chords) + infinite/A4 layout (CS... | done |
| T-029 | 2026-11-28 | story | [implementation] Implementation (O19): syntax highlighting - highlight.js UMD asset, frontend post-pass ove... | done |
| T-030 | 2026-11-28 | story | [implementation] Implementation (O16+O17): print stylesheet + reload with the retry state (state.rs units r... | done |
| T-031 | 2026-11-28 | bug | [implementation] Tools: retarget or retire measure-skins.mjs - it drives the REMOVED button row over CDP (T... | done |
| T-032 | 2026-11-28 | bug | [implementation] Bug (owner-run outcome (c)): drag-drop accepted but content never swaps - T-024's (a)-verd... | done |
| T-033 | 2026-11-28 | bug | [implementation] Bug (owner-run): Ctrl+P and Ctrl+R chords fire nothing live - T-030's never-live-tested ke... | done |
| T-034 | 2026-11-28 | story | [design] Design round (O20-O22): the layout-menu crossing, persistence mechanism, Ctrl+O keyboard route pro... | done |
| T-035 | 2026-11-28 | bug | [implementation] Fix (T-032's D3): move the drop handler to the channel that actually delivers - on_window_... | done |
| T-036 | 2026-11-28 | story | [implementation] Implementation (O22 labels): menu entries display their chords as label text - File menu P... | done |
| T-037 | 2026-11-28 | story | [implementation] Implementation (O20): the View menu layout entries - DS-020 render-shape extension, Infini... | done |
| T-038 | 2026-11-28 | story | [implementation] Implementation (O21): persistence - shell settings record (skin+layout marks before first ... | done |
| T-039 | 2026-11-28 | story | [architecture] Architecture amendment (AR-1 grant): the fifth WebviewToShell variant OpenDialog - Interface... | done |
| T-040 | 2026-11-28 | bug | [requirements] Requirements sync (post-AR-1): the live four-message counts + stale fifth-ordinals -> grante... | done |
| T-041 | 2026-11-28 | story | [implementation] Implementation (AR-1 granted): the OpenDialog fifth variant + the Ctrl+O chord - contract/... | done |
| T-042 | 2026-11-28 | story | [test-requirements] test-requirements: the FINAL acceptance sweep (AC-001..AC-030 over the finished arc) + ... | done |
| T-043 | 2026-11-28 | story | [design] Design round (O23-O25): the submenu arrangement, the fullscreen mark decision, the zoom menu mecha... | done |
| T-044 | 2026-11-28 | story | [design] Design delta (O26+O27 mechanics): the three-mode geometry + window-width infinite + LayoutMode wid... | done |
| T-045 | 2026-11-28 | story | [implementation] Implementation (O26 + the zoom field): THE ONE coordinated round - LayoutMode widening + D... | done |
| T-046 | 2026-11-28 | story | [implementation] Implementation (O23+O24+O27): the View menu restructure, the fullscreen plain-action, Help... | done |
| T-047 | 2026-11-28 | story | [test-requirements] test-requirements: the O23-O27 DELTA acceptance (AC-031..033 + the cross-doc re-count) ... | done |
| T-048 | 2026-11-28 | bug | [implementation] Bug (owner-run): fullscreen is only PARTLY fullscreen - the text does not use the whole sc... | done |
| T-049 | 2026-11-28 | bug | [implementation] Bug (owner-run): DIN A4 mode - page starts/ends must be CLEARLY visible (the separator is ... | done |
| T-050 | 2026-11-28 | bug | [implementation] Bug (owner-run): the A4 separator line strikes THROUGH text - page edges must not cross th... | done |
| T-051 | 2026-11-28 | bug | [implementation] Bug (owner-run): fullscreen must work like a web browser - the MENU BAR must hide (FR-016'... | done |
| T-052 | 2026-11-28 | story | [design] Design round (O29/O30): the pagination mechanism under the print-fidelity filter + the W15 overrid... | done |
| T-053 | 2026-11-28 | story | [design] Design round (fullscreen): hide the menu bar like a browser - pick the mechanism from T-051's four... | done |
| T-054 | 2026-11-28 | story | [implementation] Implementation (O29/O30): the custom in-page splitter - true A4 pagination + the print mod... | done |
| T-055 | 2026-11-28 | story | [implementation] Implementation (fullscreen): sync_menu_bar on Resized+Moved + direct apply at both toggles... | done |
| T-056 | 2026-11-28 | bug | [implementation] Fix (review follow-ups): the paginator's stale-anchor race + mid-pass scroll restore (docu... | done |
| T-057 | 2026-11-28 | story | [test-requirements] Delta acceptance (O29/O30 pagination + O31-adjacent fullscreen menu-hide): headless leg... | done |
| T-058 | 2026-11-29 | story | [implementation] Public-share restructure A: source/docs hygiene - the hardcoded local path in shipped code... | done |
| T-059 | 2026-11-29 | story | [implementation] Public-share restructure B: LICENSE + README + tracked testdata + package metadata + the f... | done |
| T-060 | 2026-11-29 | bug | [implementation] Public-share follow-up: sync the AGENTS.md/system.md persistence staleness (post-FR-025) +... | done |
| T-061 | 2026-11-29 | bug | [implementation] Public-share follow-up: architecture.md's post-FR-025 staleness (the 'no persisted state' ... | done |
| T-062 | 2026-11-29 | bug | [implementation] Public-share truth-sync: testdata/README's checklist-path rationale went stale when the ow... | done |
| T-063 | 2026-11-29 | bug | [implementation] A4 presentation per the owner's reference: answer 'the line to the right' definitively + b... | done |
| T-064 | 2026-11-29 | story | [requirements] Requirements round O32: executables are the deliverable - remove the installer part (FR-010/... | done |
| T-065 | 2026-11-29 | story | [test-system] test-system: build + test on the owner's WSL Ubuntu (26.04) - closes AC-008's Linux [known] h... | done |
| T-066 | 2026-11-29 | bug | [implementation] Fix (T-065 F-1): Linux-only clippy failure - needless_bool in watcher/src/lib.rs:251 (the ... | done |
| T-067 | 2026-11-29 | story | [implementation] Implementation O32: the installer leaves the code/config - bundle targets+NSIS+fileAssocia... | done |
| T-068 | 2026-11-29 | story | [implementation] Docs sync O32: truth-check the installer/packaging claims across system/architecture/desig... | done |
| T-069 | 2026-11-29 | story | [test-system] test-system phase 2: the FULL Linux workspace build+test on WSL (owner installed the WebKitGT... | done |
| T-070 | 2026-11-29 | story | [implementation] Feature O33: Lean 4 syntax highlighting for lean-lang.org content - add the highlightjs-le... | done |
| T-071 | 2026-11-29 | spike | Spike O34 (rubberduck): UI/UX review of the viewer vs Acrobat's PDF viewer - menus, shortcuts, features tie... | done |
| T-072 | 2026-11-29 | task | [implementation] Feature O35: the About credits carry the author - Norbert Nopper (generator header line, r... | done |
| T-073 | 2026-11-29 | task | [test-implementation] test-implementation: pin same_path's Windows case-insensitive arm (the T-066 disclosu... | done |
| T-074 | 2026-11-29 | task | [implementation] Repo hygiene: src-tauri/gen/schemas/linux-schema.json is generated by Linux builds but nei... | done |
| T-075 | 2026-11-29 | story | [requirements] Requirements round O36: the rubberduck HAVE-TOs (1-9) + COULDs (10-26) become requirements -... | done |
| T-076 | 2026-11-29 | spike | [implementation] Spike O37: the one-file executable - measure what target/release ships, prove the embedded... | done |
| T-077 | 2026-11-29 | story | [implementation] Feature O38: command-line open (MarkdownViewer foo.md) - verify the arg path end-to-end: r... | done |
| T-078 | 2026-11-29 | story | [design] Design round O36: mechanism rows for items 1-26 (set_title, Esc priority, find-menu envelope widen... | done |
| T-079 | 2026-11-29 | story | [architecture] Architecture round: the TWO contract grants - item 13 (Alt+left back-chord = five->six?) and... | done |
| T-080 | 2026-11-29 | story | [requirements] Requirements addendum: the O37/O38/O39 trail entries + T-077's oracle gap (terminal-relative... | done |
| T-081 | 2026-11-29 | story | [implementation] Implementation wave 3a (O36): THE WIRE + CHORDS - DS-027's envelope fields (view.action/fi... | done |
| T-082 | 2026-11-29 | story | [implementation] Implementation wave 3b-shell (O36): the shell closes the contract - pipeline.rs match arms... | done |
| T-083 | 2026-11-29 | story | [implementation] Implementation wave 3b-page (O36): the page consumes - view.action handling + state:empty ... | done |
| T-084 | 2026-11-29 | story | [test-requirements] Acceptance O36: the HAVE-TO (1-9) + COULD (10-26) wave - precise-expectation sweep + th... | done |
| T-085 | 2026-11-29 | story | [implementation] Docs O40 (the O12 follow-through): replace the ASCII-art architecture with proper mermaid ... | done |
| T-086 | 2026-11-29 | story | [test-implementation] mdcore slugger unit pin - row 14(a)'s duplicate-title fixture (two 'Setup' headings -... | ready |
| T-087 | 2026-11-29 | story | [requirements] Requirements restatement (post-grant): AC-039/040/042's pre-grant negatives re-keyed to the ... | done |
| T-088 | 2026-11-30 | bug | [implementation] macOS: the watcher delivers no events in the three state tests (CI macos-latest) - diagnos... | done |
| T-089 | 2026-11-30 | bug | [implementation] macOS round 2: removal_past_the_quiet_period_reports_removed sees [Changed, Removed] - cla... | done |
| T-090 | 2026-11-30 | spike | ROADMAP (O41): tabs / multi-document - on the roadmap, NOT scheduled (owner directive 2026-11-30: do not im... | ready |
| T-091 | 2026-11-30 | bug | [implementation] macOS round 3: the SETUP-RACE class - drain the recorder before the measured phase in the ... | done |
| T-092 | 2026-11-30 | story | [requirements] O41 tabs stage 0: requirements round (FR-002 revisit + per-tab state + launch-route policy +... | done |
| T-093 | 2026-12-01 | task | [system] O41 tabs - system leg: confirm what tabs change at system level (storage session-only, envelopes n... | done |
| T-094 | 2026-12-01 | story | [test-requirements] O41 tabs acceptance verification - FR-038 + amended FR-002/015/022/031/032 against the ... | ready |
| T-095 | 2026-12-01 | task | [architecture] O41 tabs - architecture leg: grant/price the tab contract (message-set growth verdict, compo... | done |
| T-096 | 2026-12-01 | story | [test-system] O41 tabs system-leg verification - storage/envelope/watch/interface rows of system.md against... | ready |
| T-097 | 2026-12-01 | task | [design] O41 tabs - design leg: tab strip mechanism, RenderPayload tab-list fields, tab_action serde spelli... | done |
| T-098 | 2026-12-01 | story | [test-architecture] O41 tabs contract verification - AR-4's four tests, the eight-count consistency across ... | ready |
| T-099 | 2026-12-01 | story | [implementation] O41 tabs - build it: tab_action contract + mirror, ShellState tabs, strip + per-tab store,... | done |
| T-100 | 2026-12-01 | story | [test-design] O41 tabs - verification design: the tab test plan over AC-046/AC-002/AC-039/AC-040 legs (unit... | ready |
| T-101 | 2026-12-01 | story | [test-implementation] O41 tabs - verify the shipped implementation: units + pins re-run, controls re-proved... | ready |
| T-102 | 2026-12-01 | story | [requirements] O42: tab-hover tooltip shows the FILE'S FULL PATH in a popup - scope the no-path exception (... | done |
| T-103 | 2026-12-01 | task | [system] O42 tooltip - system leg: bounded restatement of the interface/storage rows (the ONE payload-path ... | done |
| T-104 | 2026-12-01 | story | [test-requirements] O42 tooltip acceptance verification - FR-039/AC-047 against the owner's word, the FR-03... | ready |
| T-105 | 2026-12-01 | task | [architecture] O42 tooltip - AR-5: GRANT the crossing's shape (the tab-list path display field) with its gu... | done |
| T-106 | 2026-12-01 | story | [test-system] O42 tooltip system-leg verification - the four dispositions + threshold/storage probes - righ... | ready |
| T-107 | 2026-12-01 | task | [design] O42 tooltip - DS-032: the title-attribute mechanism, TabInfo.path spelling (Rust + TS + samples), ... | done |
| T-108 | 2026-12-01 | story | [test-architecture] O42 grant verification - AR-5's four tests re-run, guard prose, count/no-ninth probes -... | ready |
| T-109 | 2026-12-01 | story | [implementation] O42 tooltip - build it: TabInfo.path (contract+mirror+samples 24/12/14), tab_infos fill, t... | done |
| T-110 | 2026-12-01 | story | [test-design] O42 tooltip verification design - the AC-047 leg map (owner-run hover, source pin, mirror sam... | ready |
| T-111 | 2026-12-01 | story | [test-implementation] O42 tooltip - verify the shipped code: 24/12/14 re-run, both controls re-proved, titl... | ready |
| T-112 | 2026-12-11 | story | [requirements] O43: File -> Exit is missing - FR-040 (quit the application) + AC-048, amend FR-032's 'Exit ... | done |
| T-113 | 2026-12-11 | task | [system] O43 Exit - system leg: P1 already owns process exit; external interfaces unchanged; nothing persis... | done |
| T-114 | 2026-12-11 | story | [test-requirements] O43 Exit acceptance verification - FR-040/AC-048 against O43's word, the FR-032 two-aff... | ready |
| T-115 | 2026-12-11 | task | [architecture] O43 Exit - affirm round: no new message/capability/dependency (the arm is shell-side), count... | done |
| T-116 | 2026-12-11 | story | [test-system] O43 Exit system-leg verification - the P1 amendment + affirmation lines - right-leg join of T... | ready |
| T-117 | 2026-12-11 | task | [design] O43 Exit - DS-033: the File -> Exit entry (id/label/placement/separator), the arm's exact call, al... | done |
| T-118 | 2026-12-11 | story | [test-design] O43 Exit verification design - AC-048 leg map (owner-run quit legs, menu pins, no-write probe... | ready |
| T-119 | 2026-12-11 | story | [test-design] O43 Exit verification design - the AC-048 leg map - right-leg join of T-117 | ready |
| T-120 | 2026-12-11 | story | [implementation] O43 Exit - build it: the File -> Exit leaf + MenuAction::Exit arm (app.exit(0)) + the thre... | done |
| T-121 | 2026-12-11 | story | [test-implementation] O43 Exit - verify the shipped arm: pins re-run, controls re-proved, no-crossing probe... | ready |
| T-122 | 2026-12-11 | spike | [spike] rubberduck review: the cold-start loading latency (the v0.4.0 freeze) - anatomy, reliability re-pro... | ready |
| T-123 | 2026-12-11 | story | [requirements] O44: document images render (local always; remote per a SECURITY SETTING, default block-remo... | blocked |
| T-124 | 2026-12-11 | task | [system] O44 images+security - system leg: the external-interfaces row gains the CONDITIONAL network surfac... | done |
| T-125 | 2026-12-11 | story | [test-requirements] O44 images+security acceptance verification - FR-041/FR-042/AC-049/AC-050 against O44's... | blocked |
| T-126 | 2026-12-11 | task | [architecture] O44 images+security - AR-6: GRANT the document-scoped asset route (local, read-only) AND the... | blocked |
| T-127 | 2026-12-11 | task | [architecture] O44 images+security - AR-6: GRANT the document-scoped asset route (local, read-only) AND the... | done |
| T-128 | 2026-12-11 | story | [test-system] O44 images+security system-leg verification - the conditional Network row + six-kind storage ... | ready |
| T-129 | 2026-12-11 | task | [design] O44 images+security - DS-034: the asset-route src rewrite, the fetcher's crate pick + caps' number... | done |
| T-130 | 2026-12-11 | story | [test-architecture] O44 grant verification - AR-6's tests re-run, the dependency ruling checked, guards non... | ready |
| T-131 | 2026-12-11 | story | [implementation] O44 images+security - build it: mv-asset protocol route + ureq fetcher + remote_images set... | done |
| T-132 | 2026-12-11 | story | [test-design] O44 images+security verification design - the AC-049/AC-050 leg map - right-leg join of T-129 | ready |
| T-133 | 2026-12-11 | task | [architecture] AR-6a: RULE the O44 fetch-carrier amendment - page-side enforcement replaces the shell fetch... | ready |
| T-134 | 2026-12-11 | story | [test-implementation] O44 images+security - verify the shipped code: asset-route units, the security defaul... | ready |
| T-135 | 2026-12-13 | story | [requirements] O45+O46: link affordances - hover shows the link target (FR-043/AC-051), the viewer's contex... | done |
| T-136 | 2026-12-13 | task | [architecture] AR-7: the marker channel widens (the /__mv_open_tab/ form + the fragment split) and Document... | done |
| T-137 | 2026-12-13 | task | [design] DS-035: the tooltip pass, the viewer context menu (branch B ships by decree + the link row), the t... | done |
| T-138 | 2026-12-13 | task | [implementation] O45+O46 + the anchor fix - build it: the tooltip pass, branch B + the link row, the tab-ma... | done |
| T-139 | 2026-12-13 | task | [test-design] O45/O46 + AC-053 verification design - the leg map (links.rs route units, render-surface sour... | ready |
| T-140 | 2026-12-13 | task | [test-implementation] O45/O46 + AC-053 verification - execute the leg map against the shipped build (unit +... | ready |
| T-141 | 2026-12-13 | task | [system] O45/O46 disposition - every row AFFIRMED unchanged (no network/storage/external-interface growth; ... | done |
| T-142 | 2026-12-13 | task | [test-requirements] O45/O46 acceptance verification - FR-043/FR-044 + the defect disposition against the ow... | ready |
| T-143 | 2026-12-13 | task | [test-architecture] AR-7 grant verification - the four tests re-run, the EIGHT-count + census-24/12/14 prob... | ready |
| T-144 | 2026-12-13 | task | [test-system] O45/O46 system-leg verification - the affirmed-rows ledger re-run, threshold/storage probes -... | ready |
| T-145 | 2026-12-13 | story | [requirements] O47: per-tab click history - Back AND Forward with visible buttons, the HTML browser behavio... | done |
| T-146 | 2026-12-13 | task | [architecture] AR-8: Forward granted as the NINTH field-less message + the TabInfo back/forward depth field... | done |
| T-147 | 2026-12-13 | task | [design] DS-036: per-tab stacks (TabEntry.back/forward + the pending-departure landings), the transitions t... | done |
| T-148 | 2026-12-13 | task | [implementation] O47 - build it: the Forward variant + TabInfo depths, per-tab stacks + landings, open_forw... | done |
| T-149 | 2026-12-13 | task | [test-design] O47 verification design - the leg map (the state transition walk, the route units, the mirror... | ready |
| T-150 | 2026-12-13 | task | [test-implementation] O47 verification - execute the leg map against the shipped build (the walk/units/pins... | ready |
| T-151 | 2026-12-13 | task | [test-architecture] AR-8 grant verification - the four tests re-run, the NINE-count probes, the census 25/1... | ready |
| T-152 | 2026-12-13 | task | [system] O47 disposition - the message count moves EIGHT -> NINE (Forward); TabInfo gains the depth fields ... | done |
| T-153 | 2026-12-13 | task | [test-requirements] O47 acceptance verification - FR-045 + the FR-031/FR-032 amendments against the owner's... | ready |
| T-154 | 2026-12-13 | task | [test-system] O47 system-leg verification - the NINE-count ledger re-run, storage/threshold probes - right-... | done |
| T-155 | 2026-12-19 | story | [requirements] O49: the Mermaid file formats - .mmd / .mermaid open directly (FR-046/AC-056; the accepted s... | done |
| T-156 | 2026-12-19 | task | [system] O49 disposition - every row AFFIRMED unchanged (the accepted set grows to three extensions; the as... | done |
| T-157 | 2026-12-19 | task | [architecture] AR-9: NO GRANT NEEDED, AFFIRMED - the Mermaid formats add no crossing (the accepted set is i... | done |
| T-158 | 2026-12-19 | task | [design] DS-037: the mdcore wrap (the defensive fence), the extension dispatch, the three-extension accepte... | done |
| T-159 | 2026-12-19 | task | [implementation] O49 - build it: render_mermaid_document + the open dispatch + the three-extension gate/fil... | done |
| T-160 | 2026-12-19 | task | [test-requirements] O49 acceptance verification - FR-046 + the accepted-set amendment against the owner's a... | ready |
| T-161 | 2026-12-19 | task | [test-system] O49 system-leg verification - the affirmed-rows ledger re-run - right-leg join of T-156 | ready |
| T-162 | 2026-12-19 | task | [test-architecture] AR-9 verification - the affirmation re-run (no crossing grew; EIGHT/capability/D probes... | ready |
| T-163 | 2026-12-19 | task | [test-design] O49 verification design - the AC-056 leg map (the wrap unit, the case-parity unit, the filter... | ready |
| T-164 | 2026-12-19 | task | [test-implementation] O49 verification - execute the leg map against the shipped build (owner-run: double-c... | ready |
| T-165 | 2026-12-20 | story | [requirements] O50+O51: the purpose directives - C-007 (modular for community give-back) + C-008 (purpose b... | ready |
| T-166 | 2026-12-20 | story | [requirements] P0 (roadmap): security + fidelity + speed - the link-safety gate, CSP + hostile fixture, Git... | ready |
| T-167 | 2026-12-20 | story | [requirements] P1 (roadmap): the browser experience - browser-parity keys, diagram zoom/pan + dark diagrams... | ready |
| T-168 | 2026-12-20 | story | [requirements] P2 (roadmap): the give-back PREP - the offline-embed npm-ready package, the mdcore crate + h... | ready |
