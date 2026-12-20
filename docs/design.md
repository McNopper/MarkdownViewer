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

The **O13–O19 design round** (this file's amendment pass, FR-017…FR-023 /
AC-022…AC-028) adds six decisions — **DS-014…DS-019** — and five workflows —
**W12…W16** — answering the mechanism questions requirements cited-not-solved:
the **one menu dispatch decision** that serves every menu entry (skins reach
the page through Tauri's window-theme surface into the `prefers-color-scheme`
listener **shipped with O8** — zero new messages; print through the shell-side
`Webview::print()`; reload through the existing `Render` re-emit), shell-side
**navigation interception** with source-document relative-href resolution
(DS-015), the **frontend A4 sheet presentation** (DS-016), **CSS-`zoom`
scaling** (DS-017), the **`highlight.js` pick** (DS-018), and the **print +
reload designs** — the refresh arm gains a retained retry target and
T-017's "no path held" premise retires under FR-021 (DS-019 + amended
DS-005). It adds **no contract variant, no capability entry, no eval and no
config change**: the message set stays at architecture's **four**, the floor
stays at **two entries** (`core:default` + `core:window:allow-set-fullscreen`,
main.rs:217 pin), six commands stay six, storage stays none, network stays
none. One dependency is named for **implementation** — the npm
`highlight.js` asset — whose license (BSD-3-Clause) is already on the
approved sixteen in all three mirrors, so it enters under O9's one-motion
rule with the gate still counted zero; the shell-side link opener uses
`std::process` only, **no crate at all**.

The **O20–O22 design round** (this file's mechanism pass over FR-024/FR-025 /
AC-029/AC-030, FR-017's label rule and FR-001's keyboard route) adds one
decision — **DS-020** (the layout–menu crossing, the two-store ownership and
the render-carried view state) — and one workflow — **W17** (the stored
record, the startup restore and the live switches) — and amends **DS-012,
DS-014, DS-016, DS-017** plus **W1, W3, W9, W12, W14, W15, W16**: W15 step 2's
declined View-menu entry is superseded by O20's owner word, and every
"nothing persists" / "session-only" row FR-025 reverses is rewritten (quoted
old→new in the round's evidence). Accounting for the round, stated once:
**no contract variant is added** — the message set stays at architecture's
**four** and the crate's "no fifth message" claim survives the layout pick
(DS-020's choice (a)); the `render` message's **shape** widens —
`RenderView { payload, view }`, a contract change carrying its mirrors and its
round-trip samples (consequences in DS-020 and C4), with the architecture
documentation note **AR-2** requested, not assumed; the floor stays at **two
entries**, six commands stay six, no eval, no dependency in either tree,
network stays none. Storage stops being *none-persist*: FR-025 narrows SW-007
to exactly three remembered values — one shell settings record (`skin`,
`layout`) plus the webview's own `zoom` key — nothing else persists, and the
record never carries a path or any document content (C-003). One ask is
**written, then granted (T-039)**: FR-001's Ctrl+O keyboard route needs a fifth
`WebviewToShell` variant per flag 4 — that is **AR-1**, architecture's call
(*Architecture-amendment requests* spells out what amends and what stays);
today the set is five — architecture granted AR-1 at T-039, and this
implementation round ships the variant, the chord and the count texts.

The **O23–O25 design round** (this file's menu pass over FR-016/FR-017/FR-018 /
AC-031/AC-032, committed at 093eb42) adds two decisions — **DS-021** (the
fullscreen menu entry: mark-with-update vs plain action, decided **plain** on
registry evidence about what the shell can observe) and **DS-022** (the zoom
menu reach: `ViewSettings` gains a one-shot `zoom` step field, and W14's
recorded decline is **re-examined and lifted**) — and amends **DS-014, DS-017,
DS-020** plus **W1, W10, W12, W14, W15, W17**, the C3/C4/C5 blocks and the
*Verifiability* rows. W12's build step draws FR-017's **two submenus** (skins
alone with their exclusive marks; "the rest" = Infinite, DIN A4 Portrait,
DIN A4 Landscape — O26's three-mode set, read from requirements' final text —
the fullscreen
toggle, Zoom In / Zoom Out / Reset) where this document still described T-037's
flat five-check-item row. **Concurrency, stated:** a requirements micro-round
(O26's layout modes) and a further owner input (O27 → FR-026, Help → About)
landed in `requirements.md` *while* this round ran; this pass adopts O26's
**menu enumeration** (it is FR-017's own text, AC1's subject) and flags the
rest — O26's rendering mechanics (window-width infinite, A4 geometry per
orientation, the AC-024 oracle flip, `LayoutMode`'s widened vocabulary and its
sample/record move) and O27's About mechanism — as **follow-up design touches
for the coordinator to mint**, not designed here. Accounting for the round, stated once: **no contract
variant is added** — the set stays at **five** (five since AR-1's grant, T-039)
and the crate's "no sixth message exists" claim survives untouched; the
`render` message's **shape** widens the *second* time — `ViewSettings { layout,
zoom }`, a contract change carrying its mirrors and its round-trip samples
(**nine accepts / six Node rejects / eight Rust closed-set asserts** for that
field alone, counted in DS-022 and C4 — and **re-counted to ten / seven /
nine** by this delta round's one-motion endpoint, DS-023), with architecture's documentation note **AR-2** widened in
the same wording-request; the floor stays at **two entries**
(`core:default` + `core:window:allow-set-fullscreen`, main.rs:217 pin — the
fullscreen menu route is a plain Rust call, so it grants nothing), no capability
entry, six commands stay six, no eval, no dependency in either tree, network
stays none, and **storage is unchanged**: zoom's `localStorage` key and the
shell's `StoredSettings` record both already exist (T-038/T-037) — the menu
route writes no new store and no second copy of any value (FR-025's one zoom
value stays one).

The **O26/O27 design delta round** (this file's follow-up pass over FR-019's
three-mode mechanics and FR-026's About mechanism — the two touches the
O23–O25 round flagged "for the coordinator to mint", with requirements'
O26/O27 text committed at 30461b5) adds two decisions — **DS-023** (the
three-mode geometry, the window-width base rule, the AC-024 baseline capture
and `LayoutMode`'s widened vocabulary) and **DS-024** (the About route: the
already-installed dialog plugin's message dialog over build-time credits) —
and one workflow — **W18** — and amends **DS-016, DS-022** plus **C3, C4, C8,
W1, W12, W15, W17**, the *Files* table and the *Verifiability* rows.
Accounting for the round, stated once: **no contract variant is added** — the
set stays at **five** (five since AR-1's grant, T-039) and the crate's "no
sixth message exists" claim survives untouched; what widens is the `render`
message's **value vocabulary** (`LayoutMode` gains the orientation — the same
class as T-037's shape move: mirrors, samples and count texts with it, variant
count five) and — under FR-019 — the **base style** (the `max-width: 60rem`
cap leaves; the owner's window-width rule lands, so the default rendering
changes on purpose, which is exactly why AC-024's comparison basis restates).
The floor stays at **two entries** (the About arm is a plain Rust call over
the already-installed dialog plugin — main.rs:217's pin exact), six commands
stay six (the credits freshness check rides **inside** step 6, the
npm-inventory precedent — no seventh command), no eval, **no dependency in
either tree** (the plugin ships today; the two new tools are Node-stdlib plus
`cargo metadata`), network stays none, and **storage is unchanged**: still
exactly FR-025's three values — the credits are compile-time-embedded
(`include_str!`), the baseline is repository files, neither is runtime state.
Because both flagged designs (T-043's `zoom` field and this round's layout
vocabulary) are written before any implementation starts, they land in **one
implementation motion**: the render samples are re-pinned once, straight to
the endpoint (**ten accepts / seven Node rejects / nine Rust closed-set
asserts**, counted in DS-023 and C4) — the tree never holds the intermediate
nine/six/eight DS-022's table projects as a shipped state.

The **O29/O30 design round** (this file's true-pagination + print-fidelity
pass over FR-019's rewrite and FR-020's print-match clause — requirements'
text committed at 0d1433d, **34 ACs / 26 FRs**) adds one decision —
**DS-025** (the mechanism: an in-page custom splitter over the moved DOM,
one page model feeding screen *and* print) — and amends **DS-016, DS-017,
DS-019, DS-023** plus **C5, W15, W16**, the *Data structures*, *Files* and
*Verifiability* rows (one new **PENDING** file row: the splitter's source).
Accounting for the round, stated once: **no contract variant is added** —
the message set stays at **five** *at that pass - seven since AR-3, EIGHT
since AR-4 at T-095 (the reading rule in Components)* and the
crate's "no sixth message exists" claim survives untouched - pagination runs
in the page over the payload already there, beside the attribute flip the
mode already rides (FR-019's own contract paragraph: "it runs in the page
over the payload already there … so the set stays at five messages and the
two-entry capability floor stands untouched"); **no capability entry, no
eval, no dependency in either tree** — the chosen mechanism is frontend code
this project writes, so `package.json`, both locks, `deny.toml`,
`system.md`'s sixteen-id list, `tools/verify.mjs`'s inventory and the credits
are all untouched (O9's one-motion rule is *never triggered*; the
paged.js-class library route was verified at the license and offline gates
and **declined at the guarantees gate**, its evidence inside DS-025), six
commands stay six, network stays none, mdcore untouched (A-002's
determinism unchanged), and **no storage change** (FR-025's three values
stand). **No new number:** NFR-PERF-001/002 and NFR-MEM-001 are re-measured
with pagination ON — including a cold launch into a stored A4 mode — and
SHALL come back unchanged, the clause every rendering-touching round writes
(FR-023 set the precedent); the 10 MB fixture's pagination pass invents no
budget of its own and binds through NFR-MEM-001's responsiveness clause,
whose cost profile DS-025 states.

The **fullscreen menu-hide design round** (T-053, basis T-051's analysis
round; owner report 2026-11-28: "when going in full screen the menu bar is
still visible" / "the full screen should work like in a web browser") adds one
decision — **DS-026** (the menu bar hides in fullscreen: a stateless
`hide_menu`/`show_menu` action re-derived on `Resized` **and** `Moved`, plus
a direct apply at the menu route's toggle, with T-051's two open links weighed
from tao's actual sequence and the narrowed residual disclosed) — and amends
**DS-021** (the `Resized`-re-read row: a *mark* stays rejected, the
stateless *action* is taken) plus **C3, W10 step 4/7, the *Verifiability*
rows (the by-contract pin, the W-row and the oracle — **AC-031 gains the
menu-hide leg**) and the *Decision index*. Accounting for the round, stated
once: **no contract variant is added** — the message set stays at **five**
(five since AR-1's grant, T-039) and the crate's "no sixth message exists"
claim survives untouched (the chord route still crosses nothing); **no
capability entry** (the floor stays at the two entries), six commands stay
six, **no new number** (no timer, no interval, no budget), **no mark, no
mirror, no record** (fullscreen stays transient — FR-025's fence), **no
dependency, no eval, no network, no new file** (nothing becomes PENDING: the
mechanism lives entirely in `src-tauri/src/main.rs` - a function, two call
sites and the listener closure W10 already owns).

The **O36 design round** (this file's mechanism pass over the rubberduck
HAVE-TOs 1–9 and COULDs 10–26 that requirements committed at `a27a2f3` —
FR-027…FR-036 plus the nine amended sites; ticket **T-078**, basis T-075)
adds four decisions — **DS-027** (the envelope widening: three one-shot
`view` fields plus the `empty` payload arm), **DS-028** (the shell's identity
and memory: title at the presentation seam, the Back history, the recent
list, the inert-entry rule and the two About-pattern dialogs), **DS-029**
(the page's chrome and position layer: TOC + go-to filter, the A4 n/m control,
the zoom readout, the content-hash position store) and **DS-030** (the input
layer: Esc priority, F3/Ctrl+G, per-mode nav keys, Ctrl+wheel, selection
prefill) — and one new section, ***O36 mechanism rows (items 1–26)***, which
carries the round's per-item deliverable: 26 rows, each with mechanism, seam,
five-message accounting, pins needed and (where requirements named one) the
owner-run probe; items 6 and 24 spec'd in **both branches**, item 13 as
**conditional text only** (its build spec for the granted round — **AR-3,
T-079, granted it at `26bbdc2`, five → seven**, status recorded in row 13),
item 21's chord
half conditional in the same class (both asks were requirements' PENDING
pair; the same round granted both). It also carries this round's **staleness
sync** on record: T-077 flagged design.md's three launch pins (the `LaunchArgs`
contract lines at :653/:684-685 and the 5796 census row) as diverged from the
landed `LaunchDecision` parser — each is rewritten old → new in C3, *Data
structures*, W1/W2/W5/W11 and *Verifiability*, and a repo grep for any other
`LaunchArgs` / "no flag grammar" pin runs after the last edit (the result and
the count live in the round's evidence, not here). Accounting for the round,
stated once: **no contract variant is added** — the message set stays at
**five** (five since AR-1's grant, T-039) and the crate's "no sixth message
exists" claim survives untouched; what widens is the `render` message's
**shape**, third time after DS-020's envelope and DS-022's `zoom` field:
`ViewSettings { layout, zoom?, action?, fit_width?, drag? }` plus
`RenderPayload::Empty`, an **envelope widening carrying the contract's
mirrors and round-trip with it — explicitly not a sixth message and not a
capability** (requirements' own words, quoted in DS-027), so the round-trip
endpoint moves **10 accepts / 7 Node rejects / 9 Rust closed-set asserts →
18 / 10 / 12** in one implementation motion (DS-027's table). The floor stays
at **two entries** (every new effect is a Rust-side call or a page-side
listener — `set_title`, the dialogs, `set_enabled`, the cursor class in
branch B; the Esc exit rides the granted fullscreen entry), six commands stay
six, no eval, no config change, no new number (the wheel notch threshold, the
recent cap and the position bound are disclosed mechanism/storage figures,
not budgets), network stays none, mdcore grows only the heading slugger (A-002
determinism unchanged, D2 untouched), and **storage grows for the second
time**: FR-025's remembered set becomes **five kinds** — the shell record
gains `recent` (paths and nothing else — FR-030's own rule), the page's
`localStorage` gains `positions` (content-hash keyed — FR-025's corrected
cost), so this round re-derives, at their sites, every "three values" /
"record carries no path" claim this file made (old → new in the Scope guard,
*C3*, *Data structures*, DS-020's ownership row, W17 and the *Verifiability*
settings row). One dependency enters the tree — **`chrono`** (direct in
`src-tauri`, already in `Cargo.lock`, MIT/Apache-2.0 already on the sixteen →
O9's one motion through DS-024's credits freshness check) for item 16's
timestamp; everything else the round touches is a file that already exists
(**no new file, no PENDING row**).

**Concurrency, stated — HEAD moved under this round (`a27a2f3` → `26bbdc2`
while it ran), each parallel lane absorbed here, on the record:**

- **T-077's CLI intake** committed at **`a07da62`** (O38/O39 — the
  `LaunchDecision` parser this round's staleness sync re-points at), so the
  three flagged pins now match **shipped code**, not a pending lane; its
  requirements side landed as **FR-037 / AC-045** in T-080's addendum
  (`bdea930`), which supersedes the early note (carried in C3's intake
  bullet) that no FR/AC covered the exit codes yet.
- **T-080's requirements addendum** (**`bdea930`**) is the CLI oracles'
  round — **disjoint from O36's 26 items**; this round's subject stays
  requirements' O36 text at **`a27a2f3`** (44 ACs / 36 FRs), exactly as the
  dispatch scoped it, and no row here reads T-080's text as its ruling.
- **T-079's AR-3** (**`26bbdc2`**) **granted BOTH pending chords**: the sixth
  `Back` (wire `back`, item 13) and the seventh `CloseDocument` (wire
  `close_document`, item 21) — "The contract moves FIVE → SEVEN in this one
  round" (architecture.md's *Chord routes* section). Consequences for this
  document, stated once: every count text here that reads **five messages**
  describes (a) the contract this round's input knew it and (b) **the code as
  it still stood then** - the crate and the mirror carried four/five variants
  until AR-3's own **design-amendment round and implementation** took the
  grant up (architecture.md's own words: "design's amendment round follows" -
  both since landed: the pair shipped at `8fab1e6`, so the code carries SEVEN
  today). *Extended by AR-4 (T-095) - this document's reading rule:* texts
  reading **five** or **seven** are TIERS of this kind; the CURRENT count is
  **EIGHT** (`tab_action` granted at T-095, spelled in DS-031(c)), landing in
  code with the tabs implementation (DS-031(f)'s work order);
  **this round adds no message under either count**; rows 13 and 21 record
  the grant as **LANDED** and keep their mechanisms as that round's build
  spec (this round still ships no arm, no label text, no dialog line —
  which is what keeps their negative pins green today).
  **Architecture's own hand-off to this lane, quoted** (architecture.md,
  *Design-row activation (T-078) and handoff*): "**Row 13 is ACTIVATED.** …
  design may now write the mechanism (the bridge Alt+← arm emitting
  `"back"`, the shell dispatch arm re-running FR-031's history step, the
  `Back` label text), with the **modifier spelling and the inert-state
  handling as its calls**" — both calls are written in row 13 (the modifier =
  exactly Alt held, no Ctrl/Cmd/Shift; the inert state = DS-028 (4)'s
  disabled entry) — and "**Row (21+23) gains its chord half — flagged to the
  design lane** … with item 21 GRANTED, the Ctrl+W arm emitting
  `"close_document"` joins that row" — written in row 21. The same section
  defers the rest: *"design's own count texts (the ~35 sites …), its
  Verifiability round-trip row and its W-rows follow at design's next touch,
  in AR-1's precedent"* — **taken here as scoped-but-recorded**: T-079's own
  grep counted **44** `five`-count matches in this file (44 broad / 25 narrow
  in its review's reconciliation), each one a statement about code that still
  has five, and AR-1's precedent is that the count moved *with the
  implementation ticket* — so the flip belongs to AR-3's design-amendment and
  implementation round, whose input this document hands over exactly (the
  **18 / 10 / 12** endpoint plus the two field-less accepts that round adds).

- **Kind:** design definition (V-pipeline stage 4), artifact for
  **T-004** (basis: T-003, architecture DONE); the **O13–O19 round** of this
  document lands under **T-025** (T-001's design division, basis T-001); the
  **O20–O22 round** (this file's layout/persistence/keyboard/labels pass) lands
  under **T-034** (T-001's design division, basis T-001); the **O23–O25 round**
  (this file's submenu/fullscreen-mark/zoom-reach pass) lands under **T-043**
  (T-001's design division, basis T-001); the **O26/O27 delta round** (this
  file's three-mode/window-width/vocabulary + About-mechanism pass) lands
  under **T-044** (T-001's design division, basis T-001); the **O29/O30
  round** (this file's true-pagination/print-fidelity pass — the mechanism,
  the print path and the W15 override) lands under **T-052** (T-001's
  design division, basis T-001); the **fullscreen menu-hide round** (this
  file's W10 menu-bar pass — the mechanism, the two-link edge ruling and the
  disclosure) lands under **T-053** (T-001's design division, basis T-001,
  from T-051's analysis round); the **O36 mechanism-rows round** (this file's
  items 1–26 pass — DS-027…DS-030 plus the *O36 mechanism rows* section)
  lands under **T-078** (T-075's design division, basis T-075, requirements
  committed at `a27a2f3`).
- **Read by:** the **implementation** stage (it writes code to these
  contracts, creates any file this document marks **PENDING** — since the
  O26/O27 delta round that is its four artifacts: the two new tools, the
  credits file and the committed baseline, exactly as the Files table and
  *Landed vs pending* list them — **plus, since the O29/O30 round, the one
  new PENDING file `frontend/render-surface/paginator.ts` (DS-025)**, five
  PENDING items in all; before this round part 2 had landed every
  file the earlier blocks listed — and finishes
  what the landed files marked **exists** still lack), the **test-design**
  stage (the component-test split in *Verifiability* is the skeleton it turns
  into cases — nothing here is a test), and the **owner** (DS-001, DS-002,
  DS-009…DS-013 and — since the O13–O19 round — DS-014…DS-019 are decisions
  with owner-visible effect: how the payload crosses, the configuration that
  keeps the webview walled off, where copy/search/theme live inside the
  surface, how the two watch items are called, how a menu selection reaches
  the view, how links are routed and resolved, how zoom/A4/print/reload
  behave — and, since the O20–O22 round, **DS-020** is in that set too: where
  the three remembered values live, which side owns each one, and which
  message carries the layout selection) — and, since the O23–O25 round,
  **DS-021** and **DS-022** are in that set too: the fullscreen menu entry
  carries **no check mark** (and why — what the shell can and cannot observe
  about a chord-driven fullscreen change), and the View menu's zoom entries
  reach the page on a `view.zoom` step field while the stored scale stays the
  page's own single `localStorage` value — and, since the O26/O27 delta round,
  **DS-023** and **DS-024** are in that set too: the three-mode sheet geometry
  and the window-width base rule the default render now follows (with the
  AC-024 baseline capture that pins it, and the legacy `"a4"` record's restore
  rule), and where the About credits come from and how they reach the
  screen — and, since the O29/O30 round, **DS-025** is in that set too: how
  the A4 modes split content into real sheets at runtime, why no pagination
  library enters the tree, and how the screen's page boxes become the
  printed pages — and, since the T-053 round, **DS-026** is in that set too:
  the menu bar hides when the window goes fullscreen and comes back on exit,
  what the shell observes to know that, and the one corner where it may not
  know (disclosed, probed by the owner-run step) — and, since the O36 round
  (T-078), **DS-027…DS-030** are in that set too: which shell→page commands
  ride the envelope instead of a new message (and which rejected candidates
  refused to), where the window title / Back history / recent list / inert
  menu entries live shell-side, which page-side chrome surfaces exist (TOC,
  n/m control, zoom readout) and how the reading position is keyed, and which
  seam decides Esc / F3 / the nav keys / Ctrl+wheel — the rows in *O36
  mechanism rows (items 1–26)* carry the per-item detail, with item 13's
  chord written as conditional text only (the grant itself landed at
  AR-3 / T-079 — row 13 records it, and this round ships no arm).
- **Input:** `docs/architecture.md` - the boundaries this document must
  **satisfy and never redraw** (components C1–C8, dependency rules D1–D7 with
  their default-deny direction, the conformance table, AD-001…AD-009);
  `docs/system.md` (stack verdict SW-001…SW-012, the confirmed envelope, the
  six-command gate, the external-interface table); `docs/requirements.md`
  (at **093eb42**: 32 ACs / 25 FRs — requirements' own line "(AC-001…AC-032
  below, mapping onto FR-001…FR-025 and the five NFRs)" — including FR-010 association,
  FR-011 path-launch, O8's FR-012 search / FR-013 copy / FR-014 skins, O9's
  C-005, O11's FR-016 fullscreen, O13–O19's FR-017 menu skins / FR-018
  zoom / FR-019 layout / FR-020 print / FR-021 reload / FR-022 links /
  FR-023 highlighting with AC-022…AC-028, and — since the O20–O22 round
  committed at 55aa92a — FR-024's View-menu layout entries / FR-025's
  remembered view settings with AC-029/AC-030, plus FR-001's Ctrl+O keyboard
  route and FR-017's shortcut-label rule as amended there — and, since the
  O23–O25 round committed at 093eb42 — FR-017's two-submenu grouping, FR-016's
  menu toggle with its mark-vs-action flag, FR-018's menu zoom entries with the
  W14-decline re-examination flag, and AC-031/AC-032) — **plus the O26/O27
  micro-round, committed at 30461b5 while the O23–O25 round ran** (now
  **33 ACs / 26 FRs** in requirements' final text — "AC-001…AC-033 below,
  mapping onto FR-001…FR-026 and the five NFRs": FR-019's
  three modes and window-width rule, FR-017's widened enumeration, which that
  round's menu drawing adopts; FR-026 Help → About with AC-033, which it
  flagged but did not design — the follow-up touch in the About block) — and
  **this delta round (T-044) takes both as its subject**: FR-019's mechanics
  (the per-orientation geometry, the window-width base rule, the oracle flip,
  `LayoutMode`'s widened vocabulary and its sample/record move) → **DS-023**,
  and FR-026's mechanism (route + credits generation + AC-033's pin) →
  **DS-024** / **W18**. **The O29/O30 round (T-052) then takes FR-019's
  rewrite as its subject** — requirements committed at 0d1433d (**34 ACs /
  26 FRs** in that text: FR-019's true-pagination bullets, its five
  guarantee judgments, its mechanism space with the three gates and the W15
  constraint override; FR-020's "in an A4 mode, the printed pages SHALL
  MATCH the on-screen sheets" clause; AC-034's scenario) → **DS-025** plus
  the W15/W16 supersessions. **The O36 round (T-078) then takes the
  rubberduck pick as its subject** — requirements committed at `a27a2f3`
  (**44 ACs / 36 FRs** in that text — requirements' own line: "AC-001…AC-044
  below, mapping onto FR-001…FR-036 and the five NFRs"): the ten new
  FR-027…FR-036 **plus the nine amended sites** (FR-012's repeat/prefill,
  FR-013(i)'s context-menu guarantee and FR-013(ii)'s source-copy flip,
  FR-015's drag-over bullet, FR-016's Esc block, FR-017's widened bar set /
  Edit home / mnemonics, FR-018's wheel bullet and readout bullet, FR-019's
  page-position bullet, FR-025's five-kind widening) → **DS-027…DS-030**
  plus the 26 rows of *O36 mechanism rows*; requirements' **rulings are
  fixed** and this round derives mechanisms **within** them — every row
  quotes the ruling it obeys). Requirement ids (`FR-…`, `NFR-…`,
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
application state beyond **exactly the five records FR-025 authorizes since
O36** — the claim this file carried until that round read "**the three values
FR-025 itself authorizes**", quoted old → new because the O36 widening made
it stale: *old* "three values … everything else stays session state" → *new*
five kinds (skin, layout, recent-paths in the shell record; zoom,
content-hash positions in the page's `localStorage`), with **everything else**
still session state — the window state (FR-016 starts windowed), the find
bar, FR-035's fit-width flag, the Back history, the inert-entry enable flags
and every other piece of session state (SW-007 is
narrowed by the owner's requirement, not deleted - requirements' own words), no network capability (Q-003), read-only file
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
The **O13–O19 round** adds none either: W12–W16 build FR-017…FR-023 with **no
new contract message** (skins reach the page through Tauri's window-theme
surface into O8's existing `prefers-color-scheme` listener, print through the
shell-side `Webview::print()`, reload through the existing `Render` re-emit,
links through a shell-side navigation hook), **no capability entry** — every
menu action is a Rust-side call, so the floor stays exactly
`["core:default", "core:window:allow-set-fullscreen"]` — no eval, no config
change, **six commands stay six**, storage stays none-persist, the network
stays none. The one dependency named for **implementation** is the npm
`highlight.js` asset (FR-023): its BSD-3-Clause license is already on all
three sixteen-id mirrors — system.md's recorded list, `deny.toml`'s
`[licenses] allow` and `tools/verify.mjs`'s `APPROVED_LICENSES` — so O9's
one-motion entry lands with the gate still counted zero; the shell-side
external-link opener is `std::process` only (no crate, no license row).
The **O20–O22 round** adds no new contract *variant* and no capability either:
FR-024's two View-menu entries and FR-025's restore ride **one shape change**
on the existing `render` message (`RenderView { payload, view }` — DS-020's
choice (a); the four-message claim and its crate doc survive it), every menu
action stays a Rust-side call so the floor stays exactly
`["core:default", "core:window:allow-set-fullscreen"]`, no eval, no config
change, **six commands stay six**, no dependency enters either tree and the
network stays none — while **storage changes for the first time**, exactly as
FR-025 authorizes: one shell settings record under the app config dir
(`skin`, `layout` — written shell-side, C3/DS-002: the frontend holds no
`fs:*`) plus the webview's own `localStorage` key `zoom` (frontend-applied,
no crossing), three enum-valued keys in total, never a path and never any
document content (C-003), and nothing beyond them persists.
The **O23–O25 round** adds no new contract *variant*, no capability, no
command, no dependency and no store either: FR-017's two submenus are shell-side
menu structure (the same CheckMenuItem machinery T-026 exercised), FR-016's menu
toggle is a shell-side window call (read `is_fullscreen` → `set_fullscreen`, the
same API the chord's capability-gated command runs — DS-021, whose mark verdict
is *no mark*), and FR-018's menu route rides **one more field on the same `view`
payload** (`ViewSettings { layout, zoom }` — DS-022): the count stays **five**
(five since AR-1's grant, T-039), the floor stays exactly
`["core:default", "core:window:allow-set-fullscreen"]`, six commands stay six,
no eval, no config change, no dependency — while zoom's store stays the
`localStorage` key T-038 already ships and the settings record keeps its two
keys, so the menu route writes no second copy of any value (FR-025: one zoom
value, one writer).
The **O26/O27 delta round** adds no new contract *variant*, no capability, no
command, no dependency, no store and no network either: the three-mode
geometry is CSS over the same nodes (DS-016's rule, figures widened —
DS-023), the window-width base rule is one style line (FR-019's owner word),
the widened `LayoutMode` moves **values inside one field** (five messages
stand at that pass - eight since AR-4, T-095), and Help → About runs shell-side on the **already-installed** dialog
plugin (DS-024: no crate, no capability — DS-006's dialog-in-shell rule
extends to its message sibling) with the credits compiled in (`include_str!` —
repository/build-plane files, not runtime state) — while the base rule's
**intentional default-render change** is the one thing this round does change
that a user can see, and it is fenced by AC-024's restated basis plus the
baseline capture DS-023 specifies.
File markers in this document read: **exists** = landed in the tree (checked on
disk this round), **PENDING** = genuinely not created yet — part 2 left no
marker reading PENDING (it landed every file one listed — see *Landed vs
pending* in the Overview), and the **O26/O27 delta round's two new rows read
PENDING by design**: `tools/gen-credits.mjs` + `src-tauri/credits.txt` and
`tools/capture-baseline.mjs` + `fixtures/baseline/*`, created by that round's
implementation.

## Overview — inherited boundaries, chosen internals

Architecture fixed *where the lines are*; this stage decides *what sits
inside them*. Nothing below moves a line: mdcore still knows nothing of
Tauri (D2), the contract still carries serde types only (D6), the bridge
stays the sole frontend importer of Tauri APIs (D5), and the runtime still
writes nothing except the three view values FR-025 names (SW-007 narrowed,
not deleted). The two tensions are resolved as **DS-001**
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

The **O13–O19 round** breaks that "adds no decision id" pattern on purpose:
it answers genuine mechanism questions over five new requirements
(FR-017…FR-023), so it adds **DS-014…DS-019** and **W12…W16** — while
still moving no line: no contract variant (the set stays four, restated in
C4), no capability entry (every menu action it designs is a Rust-side call),
no eval, no config change, no Rust dependency, same six commands, same
no-persistence and no-network scope.

The **O20–O22 round** adds **DS-020** and **W17** for FR-024/FR-025 (plus
FR-001's chord and FR-017's labels) and again moves no line: no contract
variant (**the set stays four** — layout rides a shape change on the existing
`render`, not a fifth message, so the crate's "no fifth message" claim
survives), no capability entry, no eval, no config change, no Rust
dependency, same six commands. What *does* change is the one thing FR-025
makes it change — **storage**: the runtime persists exactly three enum-valued
settings (SW-007 narrowed by requirement), split into the two stores DS-020
derives (shell record for the menu-marked pair, webview `localStorage` for
zoom) because the two sides cannot read each other's storage. FR-001's
Ctrl+O keyboard route is designed here too — and since flag 4 says it needs
a fifth message or a capability, that half arrived as an **explicit
architecture-amendment request (AR-1), not as an implementation**: architecture
GRANTED AR-1 at T-039, so the set is five and the chord ships with this round;
before that grant the set was four, the chord shipped nowhere, and
`File → Open…`'s mouse route carried the requirement alone.

The **O23–O25 round** adds **DS-021** and **DS-022** and amends **DS-014,
DS-017, DS-020** (plus W1, W10, W12, W14, W15, W17) for FR-016's menu route,
FR-017's two-submenu grouping and FR-018's menu zoom entries — and again moves
no line: **no contract variant** (the set stays **five** — the `view` payload
simply gains a second optional field, so the crate's "no sixth message"
claim stands untouched), **no capability entry** (the menu's fullscreen route is
a plain Rust call — `is_fullscreen`/`set_fullscreen` invoked from the shell,
where the ACL does not apply; the chord's frontend call keeps the one granted
entry, so the floor stays exactly as pinned), no eval, no config change, no Rust dependency, same
six commands, **no storage change** (zoom already owns the `localStorage` key
T-038 shipped; the shell record keeps `skin` + `layout`), same no-network
scope. What the round *does* move is the `render` **shape**, second time:
`ViewSettings { layout, zoom }`, counted in DS-022 and C4 (nine accepts / six
Node rejects / eight Rust closed-set asserts for that delta alone — the
O26/O27 delta below re-pins both widenings in ONE motion, so the shipped
endpoint is ten / seven / nine, DS-023). Two decisions are *declines of
a different kind*: DS-021 **refuses a mark** on evidence (nothing observes a
chord-driven fullscreen change), and DS-022 **lifts** W14's old decline after
re-examining it — the owner's O25 ask ("also, where is the zoom?") sits on
record, so lifting is the verdict the store should read.

The **O26/O27 delta round** adds **DS-023** and **DS-024** plus **W18** and
amends **DS-016, DS-022** (plus C3, C4, C8, W1, W12, W15, W17) for FR-019's
three-mode mechanics and FR-026's About — and again moves no line: **no
contract variant** (the set stays **five** — the layout *vocabulary* widens
inside `ViewSettings`, which is a value set, not a variant, so the crate's
"no sixth message exists" claim stands untouched), **no capability entry**
(Help → About is a plain Rust call over the dialog plugin the shell already
initializes — main.rs:217's two-entry pin exact), no eval, no config change,
no Rust dependency (the plugin is already a direct dependency), same six
commands (the credits freshness check is an in-step check inside step 6, the
npm-inventory precedent), **no storage change** (the record keeps `skin` +
`layout` — the `layout` value's *vocabulary* widens, the key set does not —
and neither the embedded credits nor the committed baseline is runtime
state), same no-network scope. What the round *does* move is visible in two
places: the `render` message's **value vocabulary** (`LayoutMode = Infinite |
A4Portrait | A4Landscape`) and the **default render itself** — the base rule
loses its `60rem` cap by O26's own word ("infinite uses the size of the
window"), which is why FR-019 restates AC-024's basis and this design pins
the new default with the baseline capture (both in DS-023). The samples are
re-pinned **once**, in the same single implementation motion as DS-022's
field, straight to **ten accepts / seven Node rejects / nine Rust closed-set
asserts** (DS-023's table) — five variants throughout.

The **O29/O30 round** adds **DS-025** and amends **DS-016, DS-017, DS-019,
DS-023** (plus C5, W15, W16) for FR-019's true-pagination rewrite and
FR-020's print-match clause — and again moves no line: **no contract
variant** (the set stays **five** — pagination is page-side code over the
payload already there), **no capability entry, no eval, no config change,
no dependency in either tree** (the mechanism is this project's own frontend
code; the paged.js-class library route was verified at the license and
offline gates and declined at the guarantees gate — DS-025), same six
commands, **no storage change**, same no-network scope, mdcore untouched
(A-002 unchanged). What the round *does* move is the A4 presentation itself:
continuous flow under painted bands becomes real page containers (runtime,
A4-only), W15's "no wrapper elements / no DOM mutation" constraint is
overridden on FR-024's recorded precedent with both anti-creep edges intact
(one DOM copy stands absolutely; infinite stays untouched), and print stops
deriving its own breaks — the screen's page boxes are what paper gets (O30's
goal line: "the goal is, when it is dina4, that i can properly print it!").

The **T-053 fullscreen menu-hide round** adds **DS-026** and amends
**DS-021** (plus C3 and W10's steps 4/4a/7) for the owner's report "when
going in full screen the menu bar is still visible" under FR-016's existing
"text - and again moves no line: **no contract variant** (the set stays
**five**; the chord route still crosses nothing), **no capability entry**
(the floor stays the two entries), **no eval, no config change, no
dependency**, same six commands, **no storage change** (no mark, no record),
same no-network scope, **no new number** (a timer stays rejected), no new
file. What the round *does* move is one workflow detail: the **menu bar's
visibility now follows the window state** - a stateless re-derive on
`Resized`/`Moved` plus a direct apply at the menu route's toggle - with the
monitor-sized edge narrowed and **disclosed** rather than assumed either way
(DS-026 (a) and (d)).

The **O36 mechanism-rows round (T-078)** breaks no line either — and says so
row by row, because requirements' O36 text fixes rulings this round must be
measured against: **no contract variant** (the set stays **five** — what
widens is the `render` **shape**, third time: three one-shot `view` fields
plus the `empty` payload arm — **envelope widening, never a sixth message**,
DS-027, with the round-trip endpoint moved to **18 accepts / 10 Node rejects
/ 12 Rust closed-set asserts** in one motion), **no capability entry** (the
new effects are Rust-side calls — `set_title`, the two dialogs, `set_enabled`
— plus page-side listeners; the Esc exit rides the granted fullscreen entry),
no eval, no config change, same six commands, network stays none, mdcore
gains only the heading slugger (A-002/D2 untouched), and **storage grows for
the second time** (FR-025's set: three → **five** — `recent` shell-side,
`positions` page-side). One dependency enters the shell (`chrono`, already in
the lock, license ids on the sixteen — O9's one motion through DS-024's
credits check), and **no file becomes PENDING**: every mechanism this round
designs lives in a file that already exists (`main.rs`, `pipeline.rs`,
`state.rs`, `settings.rs`, `render-surface.ts`, `bridge.ts`, `index.html`,
`messages.ts`, `ipc-contract/src/lib.rs`, `mdcore/src/lib.rs`). Four
decisions are added — **DS-027…DS-030** — plus the section *O36 mechanism
rows (items 1–26)*, whose 26 rows are this round's per-item contract
(mechanism, seam, accounting, pins, probe); items 6 and 24 carry **both**
branches, item 13 carries **conditional text only** — its grant was
architecture's to make and record, and **AR-3 (T-079, `26bbdc2`) made it while
this round ran** (five → seven; row 13 records the landed grant, and this
round still ships no arm).

Physical layout - organization only; components are responsibilities, and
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
                           build-frontend.mjs — exists since part 2, 2f7aaa5;
                           gen-credits.mjs, capture-baseline.mjs — designed
                           here, this round — T-044)
  fixtures/                generated test inputs (gitignored) + the committed
                           `baseline/` golden manifest + PNG (un-ignored via a
                           `!` exception — DS-023)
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
**PENDING** — the four artifacts the O26/O27 delta round (T-044) designs and
does not create: `tools/gen-credits.mjs`, `tools/capture-baseline.mjs`,
`src-tauri/credits.txt`, `fixtures/baseline/*` (Files table's two *PENDING*
rows — implementation creates them) **plus, since the O29/O30 round (T-052),
`frontend/render-surface/paginator.ts` — DS-025's one new file, created by
the pagination implementation**; nothing else. Part 2 landed every entry
these blocks once listed as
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
// O36/T-077 sync — OLD (this line until T-077's round): `shell::LaunchArgs::parse<I>(args) -> LaunchArgs` /
// `LaunchArgs { path: Option<PathBuf> }   // first argument only; no flag grammar in v1`
shell::decide<I: IntoIterator<Item: Into<OsString>>>(args: I) -> LaunchDecision   // pure: argv in, decision out (T-077)
enum LaunchDecision {                                        // O39's four arms — the parser that landed
    Help,                                                    // --help / -h / -? / /? / /help / ?  -> text_command, exit 0
    Version,                                                 // --version / -v                     -> text_command, exit 0
    Open(Vec<PathBuf>),                                      // no switch anywhere; file args in command order
    UsageError { argument: String },         // an unrecognized switch -> TWO stderr lines (error + `Try … --help` hint), exit 2, NO window
}
shell::text_command(d: &LaunchDecision, out, err) -> Option<i32>   // None = the GUI path continues
shell::resolve(path: PathBuf, cwd: &Path) -> PathBuf               // O38: relative -> the LAUNCHING process's cwd
shell::select_document(paths: Vec<PathBuf>, err) -> Option<PathBuf> // FR-002 first-wins; extras NAMED on stderr

shell::open_path(path: &Path) -> Result<RenderedDocument, ReadError>
shell::to_payload(result: Result<RenderedDocument, ReadError>) -> RenderPayload   // DS-001

shell::drop_intake(paths: Vec<PathBuf>) -> Result<PathBuf, ReadError>   // FR-015 gate: one .md file (W11)

shell::view_settings(app: &AppHandle) -> StoredSettings     // W17 step 1: read the record at setup (absent/unreadable/corrupt → launch defaults)
shell::store_view_settings(app: &AppHandle, s: StoredSettings) -> Result<(), SettingsError>   // write-on-change — skin/layout/recent only — never document content (C-003)
shell::title(state: &ViewerState) -> String                 // O36 item 1: "{file_name} - MarkdownViewer" | APP_TITLE (DS-028 — shell-side, nothing crosses)

struct StoredSettings { skin: Skin, layout: LayoutMode, recent: Vec<String> }   // DS-020 + O36's widening: THREE keys since item 11 — paths only, never content (FR-030)
enum ViewerState {                          // the shell's state machine
    Empty,
    Document { path: PathBuf, watch: Option<WatchHandle>, block_errors: Vec<BlockError> },
    Unreadable { error: ReadError, retry: Option<UnreadableRetry> },   // DS-019: path retention for FR-021
}
// O36 (DS-028) — session memory that never crosses and never persists:
//   history: Vec<PathBuf>            // Back's stack (FR-031) — pushed by note_departure, popped by open_back
//   recent  = settings' session copy // FR-030's list (the record's `recent` key is its persistence half)

enum UnreadableRetry {                      // WHAT a reload retries (DS-019):
    Open(PathBuf),                          // an open-path failure → re-run the open path
    Gated(PathBuf),                         // a drop-gate rejection → re-run the gate (kind stays stable)
}
// `None` only where no single document was ever named (multi-item drop): a
// reload then re-presents the recorded error — there is no "that document"
// to try again (FR-021's matrix is about a document that could not be read).
```

- **The argv intake, OLD → NEW (T-077's staleness, synced here).** *Old
  (this bullet until T-077's round):* "`LaunchArgs::parse` is generic over
  `Into<OsString>` because both intake routes feed it: `std::env::args_os()`
  at cold start (OsString — never the UTF-8-panicking `args()`), and the
  single-instance plugin's forwarded `Vec<String>` (architecture's argv flow).
  Zero arguments ⇒ `path: None` — the empty viewer, PERF-003's oracle. More
  than one argument: the first wins, the rest are ignored; there is no flag
  grammar in v1 (architecture: "No flags are consumed"). No extension filter
  either — the association decides which files arrive, and a filter would
  invent a rejection path (Q-006)." *New (from here on):* `launch::decide`
  keeps **both intake routes, the `Into<OsString>` generic, the element-0 skip
  and OsString end to end** (classification runs on the lossy view, the path
  keeps its original bytes), and it decides **before any window exists**:
  no switch anywhere ⇒ `LaunchDecision::Open(paths)` (empty ⇒ the empty
  viewer, PERF-003's oracle — unchanged), the **first switch token** decides
  (`--help`/`-h`/`-?`/`/?`/`/help`/`?` ⇒ usage on stdout + exit 0;
  `--version`/`-v` ⇒ one line on stdout + exit 0; an unrecognized switch ⇒
  **two lines on stderr** — the `unknown switch '…'` line naming it, then
  `Try 'MarkdownViewer --help' for usage.` — plus `EXIT_USAGE` = 2 and **no
  window**), and
  `select_document` applies FR-002's first-wins while **naming the extras on
  stderr** (v1's silent drop is gone) with `resolve` folding relative paths
  onto the **launching** process's directory (the warm leg consumes the
  plugin's forwarded cwd).

  **Three disclosures carried forward for this intake (the dispatch's
  hand-offs — T-080's review follow-ups 2–4 — recorded, never
  strengthened):** **(2)** the usage-error shape above is the **shipped
  two-line** form (`text_command` writes the error line *and* the
  `Try '… --help' …` hint line), stated here as the intended reading of
  FR-037's "one line naming that switch plus a usage hint" — the wording
  ambiguity itself is T-080's follow-up 2, and design does **not** collapse
  the two lines into one; **(3)** the **focus-only forward** sub-clause (a
  second launch with no file focuses the running instance) is the one
  SHALL-bearing sentence of that passage **without an owner round** behind it
  (T-080's follow-up 3) — carried exactly as written, with nothing designed
  on top of it; **(4)** on the **warm leg** the `ignoring additional file
  arguments: …` line may print **twice** — the launching shell's own
  `select_document` and the receiving instance's each apply the policy they
  act on (T-077's L4 disclosure, T-080's follow-up 4) — requirements does not
  pin the count at AC-002's altitude, so test-design reads the duplication as
  **accepted** (each line individually is the required report), never a
  defect to paper over. So the old "no flag grammar in v1" line is
  superseded by O39's owner requirement — switch-shaped tokens are classified,
  everything else stays a file argument, and **the extension filter stays
  absent**: no switch, no gate — "a filter would invent a rejection path
  (Q-006)" stands, and a non-`-`/`/` argument still reaches `open_path`,
  where FR-006's error path owns its fate (T-077's F4). Requirements'
  coverage for the CLI half was disclosed on T-077 and has since **landed as
  FR-037 / AC-045** (T-080's addendum, `bdea930` — a separate ticket's
  subject, cited here only so this intake description and that requirement
  agree about what the parser does).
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
  re-reads, `Unreadable` re-runs its recorded retry entry (DS-019 — FR-021's
  matrix; `retry: None` re-presents the recorded reason), only `Empty` is a
  no-op (nothing to present) — since the
  first-render fix, whose `Refresh` arm answers state, not F5 alone;
  every successful open replaces state wholesale, so FR-002's
  "replace, never merge" holds at the state level as well as in the DOM.
- `view_settings` / `store_view_settings` are the W17 pair (FR-025; this
  round's first storage): one read at setup — a missing, unreadable or
  malformed record is **not** an error surface, it is the launch default
  (skin system, layout infinite) with a log line — and one write **at the
  moment a marked value changes** (never a quit hook: a killed process loses
  nothing). The record is JSON under the app config dir
  (`tauri path::desktop.rs:239`: "Returns the path to the suggested directory
  for your app's config files … `config_dir()/${bundle_identifier}`"
  [measured]) and — **OLD (this sentence until the O36 round):** "holds two
  enum strings — `skin`, `layout` — and nothing else: no path, no window
  geometry, no document content (C-003's fence; FR-025's 'beyond these three
  values, nothing persists' — the third value, zoom, lives webview-side,
  DS-020)" — **NEW (from here on):** holds **three keys** — `skin`,
  `layout`, and since item 11 the `recent` path list — and still nothing
  else: **no document content, no window geometry, no window state**
  (C-003's fence by FR-030's own words: recents store "paths and nothing
  else … no document content, no file bytes"), while FR-025's sentence now
  reads the five-kind version quoted in DS-028 (the record is the page-side
  `zoom` key's sibling, not its container — DS-020's two-store split
  unchanged). Both enums are plain and are declared
  where they are used (shell `StoredSettings`, contract `LayoutMode`/`Skin`
  mirrors, menu vocabulary) the way `BlockKind` already is — identity does
  not cross D2/D6, so a mapping test pins them variant-for-variant (DS-001's
  precedent).

**Dialog and menu.** The native open dialog is shell-owned (architecture C3)
and is triggered by the app's own **File → Open…** menu item, built by the
shell at setup. The item's **label** carries its route as text —
`Open…\tCtrl+O` per FR-017's label rule (the text informs, the chord acts;
T-023: a declared native accelerator does not dispatch while the page holds
focus, so the previously declared `CmdOrCtrl+O` activator **retires to
label-only** — it double-drew the platform's own accelerator column and
promised a key it could not deliver). FR-001 now *demands* that key: the
keyboard route is designed as **Ctrl+O in the bridge's keydown handler → the
field-less `WebviewToShell::OpenDialog` request → the shell's existing
dialog**, which is flag 4's option (iii) — no capability (it rides the event
channel the other three webview→shell messages already ride), no path
crossing (the pick stays shell-side), no dependency — and exactly one axis of
growth: the variant count 4→5, **written as the architecture-amendment
request AR-1 — GRANTED at T-039, and taken up by this round** (before that
grant the set was four and the mouse route carried FR-001 alone — W3 states
both legs). That is a
deliberate choice (DS-006): the dialog trigger stays on the Rust side, so
opening a file adds **no** crossing message of its own - the set is
architecture's (render payload, refresh trigger, block-error, the O8
clipboard write, and since AR-1's grant the field-less `open_dialog`; `back`
and `close_document` since AR-3; `tab_action` since AR-4 - opens use none of
them), and a
webview "Open" *button* would have been a fifth crossing message before that
grant (a sixth since) *and* a
dialog permission the capability floor already denies (DS-002). The dialog
filters `*.md` (FR-001); cancelling it changes nothing.

**The bar since the O36 round (T-078) — four menus, one build seam.**
`build_open_menu` draws **File, Edit, View, Help** (FR-017's widened
enumeration — Edit is the O36 addition, item 5/22) with the four top-level
labels built **with their mnemonic markers** (`&File`, `&Edit`, `&View`,
`&Help` — item 4, verified through muda's source in the rows section), and
File gains **Back, Close, Properties** plus the **recent tail** (items 12/23/
16/11), Help gains **Keyboard Shortcuts** (item 17), View's Display submenu
gains **Fit Width** (item 18). The bar's *state-bearing* entries (Back, Close,
Properties) are built **disabled-or-enabled from `ViewerState`** by
`sync_file_menu` — the same seam as the title (DS-028), so the menu reads
true by construction; About keeps its DS-024 arm, and the two new dialogs
(Properties, Keyboard Shortcuts) are DS-024 siblings — shell-side, crossing
nothing. All of it is drawn in W12 step 1's amended block; the dispatch map
and its every-id unit grow with the ids.

**Menu dispatch — the O13–O19 crossing decision (FR-017/020/021, DS-014;
amended by FR-024 → DS-020; amended again by FR-016/FR-017/FR-018 → DS-021,
DS-022).**
The O13–O19 round's menu grew the shell-built menu from one item to two
submenus — **File → Open…/Print/Reload** and **View → Dark/Bright/System** —
and FR-024 grows the View submenu again: this round's text used to read
"grows the View submenu again, to five entries: the three skins **plus
Infinite and DIN A4** (O20: "layout also goes to the menu"), with the header's
`#mv-layout` toggle retired" — **O23's grouping supersedes that flat row**: the
View menu now holds **two submenus** of its own (FR-017), the skins alone with
their marks and "the rest" together — `Infinite`, `DIN A4 Portrait`, `DIN A4 Landscape`, the **fullscreen
toggle**, `Zoom In / Zoom Out / Reset` — with the header's `#mv-layout` toggle
retired as before (the **eleven** leaf entries — three layout checks since O26's
mode set, **+ Fit Width since O36** — are drawn in W12 step 1). The menu
**bar** itself gains its **Help** menu in that round (its third menu *then*;
the bar carries **four** since O36's Edit home):
**Help → About** (O27 → DS-024 — W12 step 1 draws it, W18's
workflow carries the arm) **and, since O36, Help → Keyboard Shortcuts**.
The one
question stays *how a menu
selection reaches the view*, and the new items make it four selections with
three different carriers: the skins have a **platform channel** (the chosen row
below — no message), while **layout and zoom have none** — `data-layout` and the
scale are pure frontend state and there is no `prefers-color-scheme` equivalent
for either (FR-024 states this as the cited question; requirements quotes design's own
W15 decline and lets O20's owner word override it; FR-018 re-opens the same
question for zoom with a re-examination flag — DS-022 answers it), while the
fullscreen toggle needs no carrier at all: it is a shell-side window call
(DS-021). **Since the O36 round the same table carries four more menu selections
(here come Find, Select All and Copy — items 5/22 — plus Fit Width, item
18) and one non-menu state (the drag acknowledgment, item 24)** — and they
all take the *reopen*
row below (the payload extension): one-shot fields on the same `view`
envelope, **the variant set untouched** (DS-027), while Close, Back,
Properties, the recents and the two dialogs need **no carrier at all** —
shell-side window/menu/dialog calls like the toggle (DS-028). Candidates were verified
in the local registry, not recalled; the table below is the disposition
(layout's pick is DS-020's decision, spelled out there):

| Candidate surface | Registry quote | Disposition |
|---|---|---|
| `Webview::eval` | `tauri-2.12.7/src/webview/mod.rs:2173` `pub fn eval(&self, js: …)` | **Rejected** — eval is the banned class (this ticket's constraint; T-003's rejected relay): app data pushed through JS is exactly the hack the five-message set exists to prevent |
| A fifth `ShellToWebview` variant (e.g. `Menu(…)`) | contract test pins `ipc-contract/src/lib.rs:174-175` `UNKNOWN_FIFTH_MESSAGE = r#"{"open":null}"#`, `:267` "four out-of-contract payloads must be rejected" | **Rejected without the amendment** — the closed-set test would reject it today; growing the enum is architecture's, not this round's (AC1's rule: no fifth message without the amendment) |
| Payload extension of `Render` | requirements FR-022 mechanism (c): "extending an existing message's payload … is the same count problem in a different shape — not a way around it"; FR-024 (O20 round) re-lists it as a candidate "for design": "the same message with a changed shape, which is a contract change carrying its mirrors and the round-trip test"; the closed-set pin `ipc-contract/src/lib.rs:174-175, :267` counts **variants**, and this row changes none | **Reopened by FR-024, then chosen for layout's view state (DS-020's (a))** — the O13–O19 rejection held for *crossing content the set excludes* (a path / an intent — FR-022(c)'s exact objection, and it still governs `Refresh`); FR-024's candidate carries **two enum-valued fields at most, stated openly** as a contract change: both mirrors and the round-trip samples move, the variant count stayed four at that round (the crate's "no fifth message" claim survived it — AR-1's grant, T-039, later moved both), and architecture gets the note request **AR-2** — "not a way around it" is honored by asking, not by assuming — and the O23–O25 round spends exactly that headroom: the second enum-valued field is DS-022's one-shot `zoom` (`layout` + `zoom`, still two fields, still one variant) — and the **O36 round (T-078) spends it to its end**: `action`, `fit_width` and `drag` join as one-shot fields and `RenderPayload` gains the `empty` arm, **still one variant, still five messages** (DS-027 — "at most two enum-valued fields" was this row's own estimate, widened openly twice more, each time with mirrors + samples + the AR-2 note attached) |
| Frontend-invoked `plugin:window\|set_theme` | `tauri-2.12.7/src/window/plugin.rs:102,296` + permission `core:window:allow-set-theme` (auto-generated reference.md:1795), absent from the floor (main.rs:217 pin) | **Rejected** — wrong direction (the menu event originates *shell*-side; the frontend cannot know the user clicked) and it would grow the capability floor |
| Frontend-built menus via `@tauri-apps/api/menu` | `node_modules/@tauri-apps/api/menu.js:19` "Menus live on the Rust side, the frontend only holds handles"; `core:menu:default` ∈ `core:default` (acl-manifests measured — capability is **not** the blocker); the pinned API *does* wire the click back to the frontend: `menu/base.js:14-18` `const handler = new Channel(); handler.onmessage = i.action` (same in `newMenu`, `base.js:51-57`), registered shell-side (`tauri-2.12.7/src/menu/plugin.rs:137,161-168`, `handler: Channel<MenuId>` at `:364-365,464`) and fed by the click (`plugin.rs:903-913` `if let RunEvent::MenuEvent(e) = e { … channel.send(e.id.clone()) }`) | **Rejected** — that Channel is a shell→webview delivery of app data **outside the closed event channel**: the five-message set counts only `core:event:default`'s two directions, so the click's answer rides a path the contract does not count — the T-003 rejected-relay / FR-022(c) fifth-crossing class wearing a plugin Channel instead of a fifth variant |
| **`Window::set_theme` (Rust-side) → theme → media query → O8's listener** | `tauri-2.12.7/src/window/mod.rs:1996` `pub fn set_theme(&self, theme: Option<Theme>)`; Windows chain: `tao-0.37.3/platform_impl/windows/window.rs:945` `set_theme` → `CHANGE_THEME_MSG` (`event_loop.rs:621,2211`) → `update_theme` → `WindowEvent::ThemeChanged` (`event_loop.rs:2249`) → `tauri-runtime-wry-2.12.5/lib.rs:4243-4254` (cfg windows) `webview.set_theme(theme)` → `wry-0.57.4/webview2/mod.rs:2053-2061` `COREWEBVIEW2_PREFERRED_COLOR_SCHEME_{DARK,LIGHT,AUTO}`; wry's own doc `wry-0.57.4/lib.rs:1816` "This affects things like `prefers-color-scheme`"; macOS: `tao macos/window_delegate.rs:360` `set_ns_theme` → `NSAppearanceNameDarkAqua/Aqua` on `NSApplication` (app-wide: `tauri webview_window.rs:2420` "Linux / macOS: Theme is app-wide"); Linux: `tao linux/event_loop.rs:976-985` `set_gtk_application_prefer_dark_theme`, "None means *follow the system*" | **Chosen** — zero messages, zero capability (a plain Rust call — capabilities gate frontend IPC only), no eval; the receiving end is **already shipped**: `frontend/render-surface/render-surface.ts:874` `matchMedia("(prefers-color-scheme: dark)").addEventListener("change", onSystemColorSchemeChange)` (W9 step 2) |

So the **one decision**: *menu actions execute shell-side; the
shell→view effects they need are carried by the surfaces that fit
them — the skin rides Tauri's window-theme surface into the media query the
frontend already observes (no message), and layout and the zoom step both ride the `render`
message's `view` field (DS-020's choice (a) — same message, changed
shape, **no fifth variant**: layout as the settled state it always was, zoom as
DS-022's one-shot step); fullscreen toggles the window through Tauri's own
getter/setter pair with no push of any kind (DS-021 — and *no mark*, because
nothing publishes a fullscreen change to the shell); print and reload complete in the shell without
any view-facing message at all.*
Concretely, the dispatch in `on_menu_event` (the `build_open_menu` pattern,
main.rs:92) routes by id: **skin ids** update the menu mark
(`CheckMenuItem::set_checked`, `tauri menu/check.rs:126`; items built with
`check.rs:49 with_id` — no radio type exists in this Tauri's menu module, so
mutual exclusion is three checks the handler keeps exclusive) and then calls
`Window::set_theme` — `Some(Dark)` / `Some(Light)` / `None` (system = follow
OS, the Linux handler's own wording); **layout ids** update the same kind of
mark over the layout `CheckMenuItem`s (one per mode — the pair FR-024 opened,
widened to O26's three-mode set), persist the choice through
`store_view_settings` (W17 step 4) and emit a **view-only** `Render`
(`RenderView { payload: None, view }`) so the page flips `data-layout` with
the anchor rule — no file read, no parse, no `present` of a document that did
not change; **the fullscreen id** is a plain `MenuItem` (no check — DS-021) whose
arm reads `Window::is_fullscreen()` (`tauri window/mod.rs:1599`) and calls
`Window::set_fullscreen(!current)` (`:2216`) shell-side — no mark written, no
record written, no message; **the three zoom ids** are plain `MenuItem`s (no
checks — DS-022) whose arm emits a **view-only** `Render` carrying DS-022's
one-shot field: `RenderView { payload: None, view: { layout: <record layout>,
zoom: In|Out|Reset } }` — the shell knows no scale and stores no zoom, so it
relays the *step* and the page runs the very `stepZoom` / `resetZoom` its
chords run (persisting to the same `localStorage` key in the same motion);
**print** calls
`WebviewWindow::print()` (`webview_window.rs:2430-2435`, a plain Rust action
— registry note: wry implements it per backend as
`webview2/mod.rs:1932-1937` (in-page `window.print()`), `webkitgtk/mod.rs:781`
(GTK `PrintOperation::run_dialog`) and `wkwebview/mod.rs:949`
(`printOperationWithPrintInfo`) — the *design* calls Tauri's API, not eval);
**reload** re-runs the pipeline shell-side and re-emits the **existing**
`Render` (FR-021's own words: "re-read entirely shell-side, with no crossing
at all"); the **about** id runs W18's arm — `app.dialog().message(<credits>)`
over the already-installed plugin — a native dialog, not a message: it crosses
nothing at all. **The O36 ids join the map (item rows 5/11/12/16/17/18/21/22/23):**
`find` / `select-all` / `copy` / `fit-width` ⇒ `pipeline::menu_view_action`,
a **view-only** `Render` carrying DS-027's one-shot field (the same emit path
the zoom step rides); `back` ⇒ `pipeline::open_back` (the history pop, DS-028
(2)); `close` ⇒ `pipeline::close_document` (the `empty` re-present, DS-028
(4) + DS-027); `properties` / `shortcuts` ⇒ the two DS-024-pattern dialogs;
`recent-{i}` ⇒ `run_open` on the session list's i-th entry (bounds-checked —
an unknown id is ignored, the existing rule). None of them adds a variant, a
capability or a store key of its own; `find`/`select-all`/`copy`/`fit-width`
are the four that ride the envelope, and their accounting is DS-027's.
The contract stays closed at five (five since AR-1's grant, T-039 —
C4's note restates the accounting — the
`render` *shape* widens, the *variant set* does not), the
floor stays at two entries, and `tauri.conf.json` carries **no `theme` key**
(measured), so a launch with an empty or absent record starts at OS-default =
**system** — while a launch *with* a stored pin applies it through the same
`set_theme` call at startup (W1 step 3, W17 step 2): FR-014's "the choice is
not remembered" is the pre-FR-025 wording requirements itself retired ("restored
when remembered, system when not"), and `set_theme` remains runtime window
state — never a config key (SW-007 narrowed to the record, not to the config).

**Why the theme chain satisfies FR-014's rules without a message (measured).**
The media query becomes the *single* effective-skin signal the frontend reads;
the shell owns the *choice* (menu mark + pin): (a) *immediate* —
`PreferredColorScheme` changes the page's `prefers-color-scheme` evaluation,
the existing change listener fires, `data-skin` swaps, variables restyle
(a style recalc — no `present`, no parse, no envelope re-armed); (b) *explicit
wins over the OS flip* — Windows returns early on `WM_SETTINGCHANGE` while a
preference is pinned: `tao event_loop.rs:2239-2241`
`if from_settings_change_event && preferred_theme.is_some() { return; }`;
macOS pins `NSApplication`'s appearance; Linux pins the GTK prefer-dark flag —
(c) *system follows the OS live* — unpinned, the same flip events re-drive the
chain (Linux `None means follow the system`, quoted above); (d) *mark* —
shell-side `set_checked`, no crossing; (e) *relaunch = the stored pin, or
system when the record is absent/empty* — FR-025's rewrite of "relaunch =
system" (the pin is read and re-applied at setup, W17 step 2; storing
`system` and storing nothing are the same outcome by construction, since
`None` *is* the system pin — no stored value can lie about the menu). Platform honesty: the Windows chain is registry-verified
end-to-end; the macOS/Linux webview-media steps are app-wide platform
behavior (`set_ns_theme` / GTK flag measured, propagation to WebKit's media
query = [known] vendor behavior) — flagged for the **owner-run leg AC-022**
on the reference machine and the FR-008 matrix legs elsewhere. One deliberate
**side effect to disclose, not hide**: on Windows the same call refreshes the
native title bar (`tao-0.37.3/platform_impl/windows/dark_mode.rs` —
`try_window_theme` `:118`, `refresh_titlebar_theme_color` called `:134`,
defined `:165`) and the menu bar
(`tauri window/mod.rs:2007` `menu.inner().set_theme_for_hwnd(…)`), and it
re-skins the page's **native scrollbars and form controls** — they ride
`prefers-color-scheme` with the content, arguably inside FR-014's stated
"controls" scope — so the native chrome follows the session skin where the
platform allows it — *more* of FR-014's stated "title bar/chrome" scope,
delivered with **no
capability** (DS-013's declined `allow-set-theme` stays declined — this is a
Rust-side call, not the frontend command it declined); platforms where it
does not propagate keep DS-013's recorded boundary unchanged.

**T-023's family, folded in (the accelerator record this round must honor).**
Menu items are **mouse-reachable**: T-023 evidenced the popup opening on
click, but its single item-click attempt was confounded by an external actor,
so *item-dispatch was never cleanly observed* — **AC-022's owner-run step
verifies that leg end-to-end** (step 1 of T-023's mapping; step 2, the
title-bar-focus discriminator, stays carried to T-020). **Both sub-causes of
the accelerator gap stay live** in this design's record: (i) *child-HWND
refusal* — the win32u rule T-023 quoted verbatim delivers a matched
`WM_COMMAND` to `msg.hwnd`, the WebView2 child, which ignores it, with muda
subclassing only the top-level hwnd
(`muda-0.20.0/mod.rs:278,305` `attach_menu_subclass_for_hwnd`, accel tables
registered for the subtree at `mod.rs:811`), and (ii) *empty-at-runtime
`HACCEL`* — the tauri hook itself is a best-effort scan,
`tauri-2.12.7/src/app.rs:2471-2473` `TranslateAcceleratorW((*msg).hwnd,
HACCEL(menu.inner().haccel() as _), msg)` returning 0 when no table matches.
Neither is chosen here (T-023's required stop), because **no menu feature in
this round depends on an accelerator**: the shortcut rule is the
**frontend-chord class** per O18's browser-typical directive — Ctrl+R/F5 →
the existing `Refresh`, Ctrl+P → in-page print, Ctrl++/Ctrl+-/Ctrl+0 → zoom
(DS-017), and now Ctrl+O → the field-less `OpenDialog` request (W3) — exactly
the class find (Ctrl+F) and fullscreen (F11) already ride.
`File → Open…`'s declared Ctrl+O/Cmd+O accelerator **retires to a label**
this round: FR-001 demands the chord, FR-017's label rule says "the text is a
label, never an accelerator", and T-023's record shows the declared activator
is platform-uncertain under webview focus (its own double sub-causes) while
the platform also renders it as an *active* accelerator column — so the item
keeps the **visibility** (title text `Open…\tCtrl+O`) and loses the false
promise; the acting chord is the frontend one, whose one axis of growth (the
fifth variant) is **AR-1 — written for architecture, GRANTED at T-039 and
taken up by this round**
(flag 4's option (iii); the two other options are judged in *Architecture-
amendment requests*). The mouse route stays guaranteed throughout.
A menu feature whose view effect cannot ride the surfaces above (a
zoom menu entry is the named example — DS-017 declines it) still is the point
to write an **explicit architecture-amendment request** — never a fifth
message without it, never capability growth without the decision. Layout
reached exactly that point in this round (W15's declined View entry) and was
resolved *without* a fifth message — by FR-024's own candidate (a), the
`render` shape change DS-020 picks — which is why the count discipline
survives intact and only the note AR-2 goes to architecture.

**Drag-and-drop intake (FR-015, architecture AD-009).** The native drop
events arrive Rust-side: the shell registers the runtime listener
(`Builder::on_window_event` matching `tauri::WindowEvent::DragDrop` — and,
   since DS-026, the same closure also matches `WindowEvent::Resized(_)` and
   `WindowEvent::Moved(_)` for the menu-hide sync (W10 step 4a; the drop's
   own delivery path is unchanged) — the
delivery path T-032 double-verified headlessly: `tauri-runtime-wry-2.12.5`
routes the drag from a window's own `WindowContent` webview as
`SynthesizedWindowEvent` → `WindowEvent::DragDrop` → `window_event_listeners`
(`lib.rs:4812-4816` for the kind switch, `:1411-1415` for the conversion), a
set **disjoint** from `webview_event_listeners`; the `Builder::on_webview_event`
callback this design first named — read off Tauri's own docs example — **never
fires for the normal stable window**, that example matching only
`WindowChild`/unstable webviews (T-032's review-confirmed chain, 2026-11-28;
the callback move itself lands in T-035, along with architecture.md's
same-shaped cite — this document corrects only its own lines)) where
`open_path` already lives, so the drop joins argv and the dialog as intake
owned by C3 — `dragDropEnabled` stays at its default `true` and no config
key exists to touch. `drop_intake` is the **count check**, and it runs
*here, before any open*: the `paths: Vec<PathBuf>` payload is first held in
this callback (D1 — the shell is the only component that may touch Tauri,
and the webview receives no path at all, since relaying one would be the
fifth crossing message — a sixth since AR-1's grant, T-039), file access is shell-owned (C3; DS-002's no
frontend `fs:*` floor), and a render-side check would need a path it can
never hold. Its rejection kind is the existing `NotTextFile` — "not a single
accepted document" — so the contract, its mirror and the round-trip sample
set grow **nothing** for the drop (architecture measured the `Unreadable`
surface as AC-020's error and says design amends no enum for it). W11 walks
the gesture, the gate and the rejected-drop path in order.

**Presentation gate.** Tauri events are not replayed to late listeners
[known: Tauri event semantics], and the first payload can finish before the
webview has subscribed. The shell therefore holds
`pending: Option<RenderView>` and flushes it from the page-load hook — the
gate holds the message *as it now stands*, view field included (DS-020: the
`render` shape widening adds **no second gate and no second pending slot**,
because the view state travels inside the same single message);
after page load, emits go straight out — and because the flush alone can
still race the subscription (the defect record below), the gate has a
second half: once the bridge's `listen()` subscription resolves, the bridge
emits the existing `WebviewToShell.Refresh` as a **startup request**, which
the shell's `Refresh` arm answers by re-deriving the presentation from
state — `Document` ⇒ re-run the one open pipeline (W2 steps 4–6),
`Unreadable` ⇒ re-run the arm's **retry rule** (DS-019: re-run the recorded
entry — `Open(path)` / `Gated(path)` — so a still-broken file re-presents
the same `RenderPayload::Unreadable` and a file that became readable in the
interim replaces it, the Document leg's "newer read wins" idiom applied
uniformly; `retry: None` ⇒ re-present the recorded error, no document to
name), `Empty` ⇒ silent no-op (nothing was ever held). **T-017's "no path is
held, so no re-read" retires here**: its premise (path-less `Unreadable`)
was removed by FR-021's mandated retention — the delivery guarantee T-017
bought is untouched, because every branch above still *emits* whenever the
state holds a presentation. Startup and manual reload ride **one**
state-derived rule because they *cannot* be told apart within the closed set
— `Refresh` carries no fields, and extending its payload is the same count
problem requirements already rejected (FR-022 mechanism (c)) — a rejection
that still stands for *intent*, and that requirements re-opened for one
specific field only: FR-024 lists the `render` payload extension as its own
candidate for layout view state (DS-020 picks it, openly, with the mirrors,
the round-trip samples and the AR-2 note attached) — and one rule
serves both intents: at startup the retry re-derives what state says, under
a manual reload it is exactly FR-021's retry. The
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
closed message set constrains the space: no capability, no fs, **FOUR
stays FOUR** (that pass's count — five since AR-1's grant, T-039). Candidates judged: **(b)** a subscription-ready signal is a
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
W-rows and the risk rows carry. *(The O13–O19 round widens the trigger set
once more — Ctrl+R and the File→Reload menu item — and retires the
"path-less `Unreadable`" premise this record's arm carried, under FR-021's
mandated retry retention: DS-019 and the amended rows above.)*

**Single instance** (architecture AD-003): the shell registers
`tauri-plugin-single-instance` at setup [known]; its callback re-enters the
**same argv intake** on the already-running instance — `launch::decide(argv)` →
FR-002's `select_document` → `resolve(path, cwd)` over the **second process's
forwarded working directory** (T-077's landed shape: the plugin's third
callback value; a text decision cannot arrive there, since the second process
decides at the top of its own `main` and exits) — and re-enters the open
pipeline: never a second window, never a dialog (FR-011).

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

**The message set — closed, one channel per direction; FIVE since AR-1's
grant (T-039) — four from O8's copy round until that grant, and O20–O22 added
none (DS-020 widens the `render` *shape*, not the variant
set)** — and **SEVEN since AR-3's grant (T-079, `26bbdc2`)**: the sixth `back`
and the seventh `close_document`, both field-less, both granted *after* this
round's input (`a27a2f3`) was frozen; **the shipped code still carries the
five** (four variants on the webview→shell channel), C4's picture and its
round-trip counts are restated by **AR-3's own design-amendment round**
("design's amendment round follows") — that AR-3 tier's "the shipped code
still carries the five" line is itself stale since `8fab1e6` shipped the
pair: the code carries SEVEN today — and **EIGHT since AR-4's grant
(T-095, O41's tab contract)**: the eighth `tab_action`
(`{ action: "activate" | "close", tab: <ordinal> }`, spelled in
DS-031(c)), whose tier the tabs implementation lands (DS-031(f)'s count
ledger), and **the O36 round counted in this
document adds no variant under either count**:

```text
// event channel "shell-to-webview" — payload:
enum ShellToWebview { Render(RenderView) }   // ONE variant, as before — the shape below is what widened (DS-020)

RenderView {                                 // O20–O22's contract change (FR-024/FR-025); widened once more by O23–O25 (FR-018 → DS-022):
    payload: Option<RenderPayload>,          // Some = present a document/error exactly as before; None = view-only update, no DOM swap
    view: ViewSettings,                      // applied by the surface with every render
}
ViewSettings {                               // the two enum-valued fields FR-024's row called "at most" — spent now, then widened openly twice more:
    layout: LayoutMode,                      // shell-owned, menu-marked settled state (W17) — replayed on every render
    #[serde(default, skip_serializing_if = "Option::is_none")]
    zoom: Option<ZoomCommand>,               // DS-022's ONE-SHOT step (wire "in"|"out"|"reset") — set only on the menu click that asked for it, absent on every state delivery, never stored shell-side
    // O36 (T-078) — DS-027's three ONE-SHOT fields, same invariants as `zoom` (absent on every
    // state delivery, written only by their own emitter, never replayed by a re-render):
    #[serde(default, skip_serializing_if = "Option::is_none")]
    action: Option<ViewAction>,              // wire "open_find"|"select_all"|"copy" — the Edit menu's reach (FR-017's widening: ENVELOPE, not a message)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fit_width: Option<FitCommand>,           // wire "on"|"off" — View → Fit Width (FR-035; the page applies the CSS, the shell keeps the mark's session copy)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    drag: Option<DragCommand>,               // wire "enter"|"leave" — item 24's branch A acknowledgment (FR-015)
}
ViewAction   = OpenFind | SelectAll | Copy   // wire: "open_find" | "select_all" | "copy"
FitCommand   = On | Off                      // wire: "on" | "off"      (explicit — see DS-027)
DragCommand  = Enter | Leave                 // wire: "enter" | "leave"
LayoutMode  = Infinite | A4Portrait | A4Landscape   // wire: "infinite" | "a4_portrait" | "a4_landscape" — O26's widened value set (DECIDED → DS-023): explicit #[serde(rename)] per variant (the wire is this design's pin, not derived luck), pinned by the round-trip samples on both mirrors; the LEGACY string "a4" is off the wire — only the settings record reads it (DS-023 (d))
ZoomCommand = In | Out | Reset               // wire: "in" | "out" | "reset" — FR-018's three View-menu entries; a STEP the page applies, never the scale (the shell never learns the scale)

// event channel "webview-to-shell" — payload: (O20–O22 added NO variant; AR-1 adds ONE — the field-less fifth below, T-039)
enum WebviewToShell {
    Refresh,                                // explicit re-open (SW-004, Q-002) — F5 or the startup request (C3's gate fix, W2 step 9)
    BlockError(BlockError),                 // FR-007 reporting
    WriteClipboard(ClipboardWrite),         // O8's fourth message — FR-013(ii)/(iii)
    OpenDialog,                             // AR-1's fifth (T-039) — field-less: the bridge's Ctrl+O/Cmd+O arm, wire "open_dialog" (FR-001, W3 step 1)
}

ClipboardWrite =                           // architecture's tagged `text | image-png` payload
    | Text(String)                         // FR-013(iii): math markup, delimiters as written
    | ImagePng(Vec<u8>)                    // FR-013(ii): PNG bytes of one rendered diagram
```

Serde externally tagged (serde's default JSON form): `{"render": …}`,
`"refresh"`, `{"block_error": …}`, the fourth being
`{"write_clipboard": {"text": …}}` / `{"write_clipboard": {"image_png": […b]}}`,
and — since AR-1's grant (T-039) — the fifth, `"open_dialog"` (a bare string
like `refresh`)
— the variant names *are* the contract, and the TypeScript mirror parses the
same JSON. **Wire spelling — this stage's handoff from architecture, stated
once:** architecture names the message `write-clipboard` and the payload
`image-png` at its interface level; the wire form follows the convention the
set already uses — snake_case, exactly like `block_error` — so the strings
are `write_clipboard` and `image_png`, pinned by the round-trip test. One
channel per direction makes each direction enum the **closed** message set:
a new crossing message would be a new variant that both sides must then
handle, and today that set is exactly architecture's **five** messages
(render payload, refresh trigger, block-error, write-clipboard,
open-dialog —
architecture's C4 row and copy section; three before O8's copy round, four
until AR-1's grant (T-039) — no
other O8/O9 item adds a fifth, and the first-render fix adds none either, it
*reuses* `Refresh`). The **O13–O19 round adds no variant either** (DS-014's
candidate table): menu effects ride the window-theme surface, the shell-side
`Webview::print()` and the existing `Render` re-emit; links ride a
shell-side navigation hook (DS-015); A4 and highlighting are frontend
presentation, and zoom's *chords* are too (its **menu** route joins the view
field only since O23–O25 — DS-022). **The O20–O22 round adds no variant either (DS-020's choice
(a)):** FR-024's layout selection and FR-025's restore ride the `render`
message's widened shape — `RenderView { payload: Option<RenderPayload>, view
}`, wire `{"render":{"payload":<RenderPayload>|null,"view":{"layout":…}}}`
(both forms pinned as samples; `payload: None` is the view-only update the
layout menu click emits) — so that round left the count at four, and AR-1's
grant (T-039) moved it to **five**: the crate's doc claim now reads "Closed
set: five messages, no sixth message exists" (`ipc-contract/src/lib.rs`, on
`WebviewToShell`). **The O23–O25 round adds no variant either (DS-022's
extension of that same field list):** FR-018's three menu entries ride
`ViewSettings`' new optional `zoom` field, so the view-only wire becomes
`{"render":{"payload":null,"view":{"layout":…,"zoom":"in"|"out"|"reset"}}}`
on the click that asks for a step and stays byte-identical to the line above
whenever no step was asked for (`skip_serializing_if` keeps `zoom` off the
wire on every state delivery, so the three pre-existing render samples do not
move a byte) — count unchanged at **five**, one variant, two mirrors. The closed set is *tested*, not just stated — the
round-trip test pins every accept sample of all five messages (nine accepts
since O23–O25's zoom field — eight after AR-1's grant, seven after DS-020's shape change — and **ten at the O26/O27 delta's combined
endpoint, one motion (DS-023)**: the widened vocabulary adds the landscape
view-only accept `{"render":{"payload":null,"view":{"layout":"a4_landscape"}}}`
so every layout value crosses byte-exactly; the sample set is
enumerated in the Verifiability
round-trip row) and rejects unknown payloads:
`ipc-contract/src/lib.rs:174-175` pins `"open"` and `{"open":null}` as
out-of-contract, `:267` "four out-of-contract payloads must be rejected" —
a count text that moved to **five** with DS-020's rejects (the two
re-shaped plus the new `view.layout` one; implementation's same-file motion,
per the review hand-off) and stands at five through AR-1's grant ("AR-1
touches neither reject") — and moves once more with O23–O25's `zoom`
vocabulary reject: **six Node rejects / eight Rust closed-set asserts**
(`{"render":{"payload":null,"view":{"layout":"infinite","zoom":"nonsense"}}}`
fails on the zoom string with layout valid, so it can never be misread as a
layout fault — same-file motion again, counted in DS-022) — and a last time
with O26's widened layout vocabulary (**DS-023**: **seven Node rejects / nine
Rust closed-set asserts** — the legacy `{"render":{"payload":null,"view":{"layout":"a4"}}}`
fails on the layout vocabulary on BOTH mirrors: the wire refuses the old
string while the settings record reads it as A4Portrait — DS-023 (d), same-file
motion again) — and **once more with the O36 round (T-078, DS-027)**: the
three one-shot fields and the `empty` payload arm add **eight accepts**
(`action` ×3, `fit_width` ×2, `drag` ×2, `{"state":"empty"}` ×1 — every value
crosses byte-exactly once, DS-023 (c)'s discipline) and **three vocabulary
rejects** (`action: "nonsense"`, `fit_width: "toggle_now"`, `drag: "hover"` —
each fails on its own string with `layout` valid) = **18 accepts / 10 Node
rejects / 12 Rust closed-set asserts**, five variants and **five messages**
throughout, every constant re-pinned in **one** implementation motion (the
tree never holds an intermediate) — and either way so a sixth message could not land
silently even if one were attempted
without the amendment. `Refresh` is webview→shell because it carries the
explicit re-open — the user's F5 (and since W4's FR-021 widening, Ctrl+R),
and since the first-render fix the
bridge's post-subscription startup request (C3, W2 step 9), all answered
by the same state-derived arm; the trigger widening adds no variant and no
spelling, so the set's count is unchanged (five since AR-1's grant). The file-watch trigger never crosses — it
lives watcher→shell in-process (D3).

```text
RenderPayload =                          // serde-tagged on "state"
    | Document(DocumentPayload)           // present the document
    | Unreadable(ReadError)               // FR-006's visible, non-fatal error (DS-004)
    | Empty                               // O36 item 23 (T-078, DS-027): the close arm's EMPTY re-present — wire {"state":"empty"}, no fields; one message, one present entry, as before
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
  **up** (the five-message set is architecture's; this file owns only the
  spelling) — never a silent redesign at implementation time.
- **`WriteClipboard` crosses on user action only** — no shell state change,
  no `ViewerState` transition (W8), and the shell side is write-only: the
  plugin's read APIs are named nowhere in this design (architecture's
  interface rule).
- The **round-trip test** (gate command 4, architecture's conformance table)
  is unchanged by DS-001: its subject is these contract types — sample JSON
  parses on the Rust side and against the TypeScript mirror, and drift on
  either side fails the test. Since O8 the sample set it pins has covered
  every message — **all five** since AR-1's grant (T-039), it was all four
  from O8 until that grant —
  both `ClipboardWrite` variants included (architecture's C4
  conformance row).

### C5 — render-surface

Responsibility (architecture C5, part P3): hold the single DOM copy of the
document, run bundled offline mermaid.js and KaTeX on the placeholders
(SW-003), draw per-block error badges (FR-007), present by replacement —
never merge (FR-002) — and, since O8, host the reading affordances
**inside this boundary**: the find bar (FR-012)
and the per-block copy controls with their canvas rasterization (FR-013),
all contract-free except the single copy message the bridge forwards. The
O13–O19 round adds no control and no contract: it makes this surface the
home of the **highlight post-pass** (FR-023), the **zoom scale** (FR-018,
W14), the **A4 attribute + anchor re-scroll** (FR-019, W15) and the
`@media print` stylesheet's chrome list (FR-020, W16) — four presentation
concerns, each frontend-local: no message, no capability, no dependency.
**Since O29/O30 the surface hosts a fifth such concern: the pagination pass
(DS-025)** — the A4 page containers built, rebuilt and removed over the
presented DOM by `frontend/render-surface/paginator.ts` (a new file in this
boundary, **PENDING** in the Files table), frontend-local like the other
four: no message, no capability, no dependency, and it never runs outside an
A4 mode.
The skin *control* left this boundary under FR-017 (the `#mv-skins` row
moved into the native View menu — W12 owns selection; this surface only
derives `data-skin` from the media query — W9).

**Contract (type-level):**

```text
present(view: RenderView): void            // DS-020: payload: Option<RenderPayload> + view.layout
```

- **Applies `view` first, then presents** (O20–O22; O23–O25 adds the zoom
  arm): `view.layout` sets or
  clears `data-layout` on the container — with W15 step 4's anchor record when
  the DOM is kept, i.e. on the **view-only** form (`payload: None`: attribute
  flip + re-scroll, **no swap, no block resolution, no highlight pass**) —
  and then, only when `payload` is `Some`, the swap below runs as it always
  did. The zoom half used to read "**Zoom is deliberately not in `view`** (the
  shell never learns the scale — DS-020): the surface's zoom comes from
  `localStorage` and its chords, never from a message" — **DS-022 supersedes
  it**: what the shell never learns (and still never learns) is the *scale*;
  the **step** now rides `view.zoom` when — and only when — a View-menu zoom
  entry clicked, and the arm that consumes it is the same code the chords use:
  `zoom: In` ⇒ `stepZoom(+1)`, `zoom: Out` ⇒ `stepZoom(-1)`, `zoom: Reset` ⇒
  `resetZoom()` (`render-surface.ts:961,976`) — each applying, then persisting
  to the `localStorage` key in the same motion. `view.layout` is compared,
  not blindly re-applied, so a zoom delivery reflows the scale and nothing
  else (no attribute write, no anchor re-scroll); a delivery with `view.zoom`
  absent does exactly what it did before this round.
- Synchronously replaces the document DOM — the `Document` arm swaps `html`
  in one operation (single DOM copy, NFR-MEM-001; replace-never-merge,
  FR-002/AC-002) — then resolves placeholders per block: KaTeX over the math
  sources, mermaid.run over the diagram sources, each block independent; and
  — **since FR-023** — runs the highlight post-pass (DS-018): for each
  `pre > code[class^="language-"]` whose tag `hljs.getLanguage` knows,
  wrap its tokens in the engine's spans; an unknown or absent tag leaves the
  block plain (no badge — FR-023's rule). Highlighting joins the
  blocks-after phase, so paint-first still holds — architecture QA-001: one
  layout pass, blocks resolve on their own — and the first frame never
  waits on it (PERF-001's structural support extends; PERF-001/002 re-measure
  with the feature ON — FR-023's non-regression). The swap also
  **invalidates the find state**:
  `FindState` clears and `FindIndex` drops — O(1), no text re-walk inside
  NFR-PERF-002's 300 ms window (system.md's mandate 2, carried structurally
  in W7).
- **Since O29/O30 — the pipeline re-derivation (FR-019's judgment, DS-025).**
  "One layout pass" in the bullet above (architecture QA-001's phrase) now
  names the **default mode's steady state**; a paginating mode adds the
  acknowledged **measurement pass**, scheduled *after* this first paint —
  post-swap, post-blocks-after, A4-only, coalesced and slice-yielding — so
  paint-first still holds literally (the first frame never waits on it), the
  swap and its O(1) find invalidation above are untouched, and nothing else
  in this contract moves: one parse, one payload, one whole-document swap,
  no second file read, no mdcore call (A-002 unchanged). This is the exact
  placement requirements delegated: "Where that measurement runs — after
  `present()`, during layout, incrementally — is design's half of the
  mechanism space below." — answered *after `present()`, after the first
  frame, incrementally* (DS-025's workflow).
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
  controls — the find bar and the per-block copy
  affordances — and every one of them stays inside the surface: controls
  either change local state only (find — contract-free, exactly
  architecture's search section; skin derivation is passive observation of
  the media query, W9) or dispatch a DOM CustomEvent the
  **bridge** forwards (`mv:write-clipboard`, the DS-007 pattern applied a
  second time). No control reaches the shell except through the bridge —
  architecture C5's rule stands: its "only shell-bound emission … sent
  through the bridge". The FR-018/FR-019/FR-020/FR-023 additions change
  *presentation only* — a style property, an attribute, stylesheet rules and
  token spans over existing classes — so this import list and D4's denial
  stand untouched.

**The O8 surface — controls, one mounting rule:**

- **Mounting:** render-surface's module *self-mounts* — it registers its
  document-level keydown (Ctrl/Cmd+F, FR-012's platform-standard shortcut;
  since FR-018/FR-020 the same handler also owns the zoom chords
  Ctrl/Cmd+`+`/`=`/`-`/`0` and Ctrl/Cmd+P — W14/W16, all view-local, all
  `preventDefault()`ed) and a delegated click handler for its controls at module load. The entry
  script imports bridge, bridge imports `present`, and that import is what
  loads the module — so **no second export appears** on render-surface and
  D5's edge stays literally the `present` entry, while the chrome (and the
  launch-default skin derivation, W9) exists before any document does (W1).
- **Find bar** (W7): a chrome strip across the top of the document viewport —
  query input, match count, previous/next, close — owning `FindState`
  (Data structures). It never crosses the boundary.
- **Skin control — removed this round (FR-017):** the `#mv-skins` row left
  the header; the native View menu is the selector of record (W12/DS-014),
  and this surface holds no skin control and no session skin — it derives
  `data-skin` from `prefers-color-scheme` only (W9 step 2). The row's
  absence from the markup is AC-022's headless source check.
- **Layout control — removed this round (FR-024 supersedes the original
  bullet):** this used to prescribe "**a small header control** switching
  `data-layout` between infinite and A4 — frontend-local state, no crossing".
  O20's owner word moves the selector into the native **View** menu
  (Infinite, DIN A4 Portrait, DIN A4 Landscape — O26's three-mode set, one entry per mode — W12 step 1) and retires the header's `#mv-layout`
  button — "the control leaves the header and the menu becomes the layout
  selector of record" (FR-024). This surface keeps no layout control and no
  layout store: it applies `view.layout` from the incoming `render` with the
  anchor rule (W15 step 2/4, DS-020). The button's absence from the markup
  is **AC-029's** headless source check (the `#mv-skins` row's absence stays
  AC-022's).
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

**The O36 additions (T-078) — five surfaces, four new seams, still
contract-free except through the pipes that exist.** (i) *Chrome* (static
markup + the `mountFindChrome` mounting pattern): the **TOC pane** with its
toggle and go-to filter (DS-029 (1)/(2)), the **A4 page-position control**
(DS-029 (3)), the **zoom readout** (DS-029 (4)) — all inside `#mv-chrome` or
an `<aside>` beside it, print-hidden by W16's existing hide-list (one
selector joins it for the pane); (ii) *heading controls*: a `#` corner button
per heading with **empty text content and a CSS `::before` glyph** (item 14 —
so selection-copy never picks up the control's label), attached in `present`'s
post-swap phase beside `highlightCodeBlocks`; (iii) *a second diagram
control* for the mermaid **source copy** (item 26), riding the existing
`mv:write-clipboard` pipe with the fence line reconstructed from
`data-mv-source` + the kind constant; (iv) *three input seams* in the
existing `onDocumentKeyDown` (Esc-first dispatch as `mv:escape`, F3/Ctrl+G,
the per-mode nav keys — DS-030 (1)–(3)) plus a `{passive:false}` `wheel`
listener (DS-030 (4)); (v) *the `state: "empty"` payload arm* (item 23):
re-clone the module-load snapshot of the initial children, re-add `mv-empty`,
close find — zoom/layout/fit untouched (the reasons are the row's). Three
more `view` consumers join the view-first arm (`applyViewAction`,
`applyFitWidth`, `applyDrag` — DS-027), and the scroll-listener chain grows
two jobs (the n/m derivation and the position write's dirty flag — DS-029
(3)/(5)). Accounting per surface is the rows' — nothing here imports anything
new (D4), nothing crosses except the events the bridge already forwards
(`mv:write-clipboard` for the two copy controls, `mv:escape` as DS-007's third
use), and **`present` stays the one export** (D5).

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

DOM:      window keydown → F5 / Ctrl+R (explicit refresh)        // SW-004 / Q-002, FR-021
          window keydown → F11 / Ctrl+Cmd+F (fullscreen chord, since O11)  // FR-016 → W10
          window keydown → Ctrl+O / Cmd+O → emit OpenDialog      // FR-001's route — AR-1 GRANTED (T-039): SHIPS NOW (W3 step 1; no keydown matches two handlers: `o` is unclaimed elsewhere)
          document listener for "mv:block-error"        // C5's CustomEvent — not a module edge
          document listener for "mv:write-clipboard"    // C5's copy CustomEvent — not a module edge
          document listener for "mv:escape"             // O36 item 2 (T-078): the Esc reflex render-surface did not consume -> isFullscreen()-gated setFullscreen(false) — DS-007's pattern, third use (DS-030 (1))
```

(The `present` entry's *signature* widens with DS-020 — it takes the whole
`RenderView` and applies `view` — but it stays the **one** entry D5 names:
no second export appears on render-surface.)

- `start()` subscribes the `shell-to-webview` channel and routes
  `ShellToWebview.Render` to `present(view)` — no interpretation, no
  conversion (DS-001 puts conversion on the Rust side; the mirror type is
  the same type on both sides). **Since the first-render fix**, once that
  subscription promise resolves the bridge also emits
  `WebviewToShell.Refresh` — the startup request C3's presentation gate
  replays through (W2 step 9) — and a rejected `listen` is logged
  console-local with no retry loop (Q-006: a page no listener can reach
  cannot be told anything).
- F5 **or Ctrl+R** emits `WebviewToShell.Refresh` (the user's trigger —
  Ctrl+R joins F5 in the same listener since FR-021, browser-typical per
  O18, same message and spelling: no variant of its own — five messages
  since AR-1's grant, T-039 — the startup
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
  unchanged at that pass (five since AR-1's grant, T-039; no fullscreen type anywhere in the contract or its mirror).
- It may not: be imported by render-surface (D4's direction), export
  anything to it, contain parse or presentation logic, or open dialogs — the
  window holds no dialog permission at all (DS-002's capability), so the
  crossing inventory cannot grow sideways. Its imports grew by exactly one
  line in O11 — `@tauri-apps/api/window`, which D4/D5 cover exactly as they
  cover today's imports (architecture's Sec-Fullscreen: their rows read true
  unchanged); three entries stood through O8, four stand now, and the
  plugin's JS package stays out.

### C7 — bundle-config (build plane)

Responsibility (architecture C7): the `tauri.conf.json` app/window config
and the bundle section reduced to what feeds the exe's icon (O32 — no
installer is built; `bundle.fileAssociations` and the NSIS-only Windows
target left the config with T-067's cut, AD-002 superseded), the FR-009
artifact names — plus the repo-owned registration files, the only
association material (FR-010). Nothing at
runtime (D7): the running app never reads or edits any of it.

Design adds no second source of anything: the registration scripts are the
only registration material — no declarative bundler declaration exists any
more (architecture's association table).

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
- **(since the O26/O27 delta round) the credits-freshness check inside step
  6** (DS-024): `tools/verify.mjs` regenerates the About credits in memory
  (the same manifests + locks `tools/gen-credits.mjs` reads) and compares
  them with the committed `src-tauri/credits.txt` — stale or mismatched ⇒ a
  counted error beside the npm license inventory, remedy named. It is an
  **in-step check, not a seventh command** (the npm-inventory precedent), and
  `tools/gen-credits.mjs` + `tools/capture-baseline.mjs` are C8's two new
  tools (the baseline tool is test-stage-only — DS-023 (b)); system.md's
  step-6 description gains this check's mention at its next sync — **flagged
  verbatim here, `docs/system.md` not edited this round.**

Everything else about the gate (six steps, counted zero/zero, order, exit
semantics) is system.md's and unchanged here.

## Design patterns used

- **Observer** — the runtime is one observation chain: the watcher observes
  the file and notifies the shell; the shell notifies the webview over the
  contract; the bridge observes the contract channel and the surface's
  `mv:block-error` / `mv:write-clipboard` events — and, since O36, the
  surface's `mv:escape` (the same pattern a third time: the DOM is the
  reverse path, a CustomEvent is not a module edge — D4/D5 stay literal; the
  second use since O8 is the first pattern reused verbatim). Every hop is a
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
variant-for-variant (the round-trip test's subject — **all five messages**
since AR-1's grant (T-039); it was all four from O8's copy round until that
grant). `ClipboardWrite` joins the same set: `Text` is a `String`
(UTF-8-safe by construction), `ImagePng` is `Vec<u8>` (number-array-safe on
every JSON path) — still no path, no handle and no image *type* crossing.

**`watcher::WatchEvent` / `WatchHandle`** — defined in C2. Invariants:
events only for the watched path; `Changed` only after 100 ms of quiet;
exactly one live handle per presented document (drop disarms).

**`shell::LaunchDecision` — the argv intake (O36/T-077 sync; OLD: `shell::LaunchArgs`
— "the path-launch argument … `path` is the first argument only; `None` for
zero arguments; parse never panics, OsString end to end")** — defined in C3.
Invariants (new): `decide` is **pure** (no I/O, no cwd, no exit), element 0 is
never a user argument, the **first switch token** decides (precedence is
positional), a path keeps its **original bytes** (classification runs on the
lossy view), `Open([])` ⇒ the empty viewer, a text decision never reaches the
window builder, and `select_document` never silently drops an extra file
(it names it on stderr). OsString end to end and "parse never panics" are
carried over unchanged.

**`shell::ViewerState`** — defined in C3. Invariants: at most one
`WatchHandle`, held only in `Document` (`None` there exactly when
registration failed); `block_errors` accumulates only for the currently
presented document and is discarded on every replacement — in memory only,
nothing persisted (SW-007); since FR-021 (DS-019) `Unreadable` also carries
`retry: Option<UnreadableRetry>` — `Some` exactly when a single document
path was named at failure, the entry kind (`Open` | `Gated`) preserved so a
retry re-yields the same `ReadErrorKind`, `None` only for the multi-item
drop; the retry path never crosses (C4's no-path rule covers the payload,
which is unchanged) and is never persisted either (SW-007).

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

**`render-surface::SkinState` (O8 skins — C5-internal; amended by FR-017):**

```text
SkinState { skin: Skin },   Skin = Dark | Bright | System   // exactly FR-014's three
effective = Dark | Bright                                   // derived: System resolves via prefers-color-scheme
```

Invariants (**FR-025 rewrite of the original invariant**): the launch value
used to be pinned to `System` — "nothing is read at startup (SW-007; FR-014's
not-remembered rule)" — and requirements itself now narrows that sentence to
**"read at launch for these three values"** *(quoted from requirements' pre-O36
text — since O36 the remembered set is FIVE kinds, DS-028; the skin rule
below is unchanged by that widening)*: the shell reads the record's
`skin` and applies it via `set_theme` at setup (W17 step 2), so launch is
*the stored pin, or System when the record is absent/empty*. What is
unchanged: the frontend's copy of this state is one enum in
memory, never written by the page (the *record* is the shell's), and the diagram figure's canvas
(`--mv-figure-canvas`) is deliberately **outside** the skin variable set, so
switching skins can never move figure contrast (FR-014's content fence —
DS-012, watch item (a)).
**Since FR-017 (DS-014/W9):** the *session* half of this state moved
shell-side — the View menu mark and the `set_theme` pin hold the choice;
what remains frontend-side is the derivation only (`data-skin` from
`prefers-color-scheme`, the listener now unconditional) — the explicit-choice
branch and the header control are removed with the `#mv-skins` row. The
three-value `Skin` shape above stays as the *requirement's* vocabulary
(menu items, oracles); the DOM carries the derived effective skin. Nothing
crosses for it (DS-014); persistence is exactly the record's `skin` key and
nothing else (FR-025; DS-020 — this line previously read "nothing persists
(unchanged)").

**`render-surface` view scalars (since FR-018/FR-019 — two numbers/flags; the
FR-025 rewrite of "both session-only"):** `zoom: number` (the CSS `zoom` value on `#mv-document`; clamp
50–300 %, steps of 10 %, reset exactly to 1 — DS-017) and
`layout: "infinite" | "a4_portrait" | "a4_landscape"` (the `data-layout` attribute value — DS-016 as amended by O26 → DS-023; the pre-O26 pair `"infinite" | "a4"` is superseded, and the attribute is absent for infinite either way). Both are
frontend module state, but **neither is stored there**: `zoom` is restored
from and written to `localStorage`'s `zoom` key (the page owns it — only the
page sees the chords), while `layout` is *derived* from the shell-owned
`view.layout` field on every `render` (the shell owns it — the menu mark
needs it), so the page holds **no layout store at all** (DS-020's
one-source-of-truth rows; this block used to read "both session-only (SW-007 —
relaunch = zoom 1 + infinite), neither ever crosses" — layout now crosses on
every render, zoom's *scale* never crosses (neither before nor since O23–O25:
the shell has never seen a percent), and a relaunch restores both). **Since
O23–O25 (DS-022):** the shell→view direction additionally carries the one-shot
`view.zoom` **step** on a menu click — it is an instruction to this module's
existing `stepZoom` / `resetZoom`, not a value this module stores or reports:
`zoom` the *state* stays exactly what it was (page-owned, `localStorage`-backed,
written by the apply step), so the two-source rows above are untouched. The anchor
record for a mode switch (topmost
block + offset) is transient, live only across the re-scroll. **Since O36
(T-078)** the module gains two session flags — `fitWidth: boolean`
(written only by `view.fit_width`'s one-shot, applied as
`#mv-document[data-fit]`, never persisted, never reported — the shell's
session copy is what its menu mark reads) and the transient
drag-acknowledgment flag (written only by `view.drag`) — plus the
**`positions` store** of DS-029 (5): digest-keyed records
`{offset, max, layout}`, bounded at 20, written rAF-coalesced on scroll.
The page's `localStorage` therefore holds **exactly two keys** (`zoom` and
`positions`) — FR-025's five-kind set with its two page-side members, nothing
else (SW-007's narrowing).

**`render-surface::PaginatorState` (since O29/O30 — C5-internal, no
contract type; exists only while an A4 mode is active):**

```text
PaginatorState { mode: "a4_portrait" | "a4_landscape",  // mirrors data-layout; absent ⇒ no state at all
                 pages: Vec<Element>,                   // the container's direct .mv-page children, document order
                 blockPage: Map<Node, usize>,           // top-level block → its page index (anchor + find re-derivation)
                 epoch: u64,                            // bumped on every pass; the overlay redraw keys off it
                 scheduled: bool }                      // coalescing flag (one trailing pass per settle burst)
```

Invariants: **move-only** — a pass relocates nodes (`appendChild` /
`insertBefore`) and never `cloneNode`s them, so exactly ONE copy of the
content exists before, during and after any pass (FR-019's one-DOM-copy
invariant made source-pin-able: `cloneNode` absent from the pagination
source); at most one container layer (pages are direct children of
`#mv-document`, never nested); a page exists only if it holds ≥ 1 block
(the empty-tail rule by construction); `pages` order equals the original
children order, so the flatten (`unpaginate`) restores the continuous
column node-for-node — nothing lost, nothing duplicated (FR-019's
round-trip sentence); the state holds no document text (like `FindIndex` —
MEM-001's single-copy rule) and nothing persisted (SW-007's family); and
`epoch` keeps `FindState.epoch`'s discipline — any pass invalidates drawn
rectangles, so a stale indication cannot outlive a reflow.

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
message set all still match architecture's own (five messages since AR-1's
grant, T-039 — seven since AR-3 at T-079, **EIGHT since AR-4 at T-095** —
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
  `core:default` stays the app capability (the event surface the five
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
either as one of the contract messages (five since AR-1's grant, seven since
AR-3, **eight since AR-4**) or - since O11 - as the single
capability-gated core command `set_fullscreen` (W10), which adds no contract
type at all. The message set therefore stays closed at architecture's set
(five since AR-1's grant, T-039; seven since AR-3 at T-079; **eight since
AR-4 at T-095**):
O8's `WriteClipboard` rides the same event surface (`core:default` unchanged
by that round), O11's fullscreen rides Tauri's own IPC — not an extra
event (architecture measured the contract and its mirror free of any
fullscreen type), and AR-1's field-less `open_dialog` rides that same
surface with no capability entry.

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
round-trip pins all five messages *of that pass* (five since AR-1's grant, T-039; the set reads eight since AR-4); the bridge forwards it from C5's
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

**Amended by O36 (T-078, items 14 and 26):** two controls join this
placement family and nothing else moves. **(14) The heading-link button** —
one `#` corner control per `h1..h6`, hover-revealed and focus-persistent like
its siblings, but with **empty text content and a CSS `::before` glyph**: a
labelled button inside a heading would be picked up by
`Selection.toString()` and pollute FR-013(i)'s selection-copy payload, so the
glyph lives in a pseudo-element where no selection can reach it. Its payload
is `"#" + heading.id` — the anchor reference itself (FR-036) — and the id
comes from mdcore's slugger (item 14's row pins the duplicate-title unit).
**(26) The mermaid source-copy button** — a second corner control on the
diagram figure beside the image copy, payload = the fence line
reconstructed as ` ```mermaid ` + `data-mv-source` + ` ``` ` (the tag *is*
the block kind — the constant, so this stays inside `present`'s output as the
rule above demands) dispatched through the same `mv:write-clipboard` pipe.
Both controls join `.mv-copy-corner`/`.mv-copy-chip`'s print hide-list with
one selector line, both ride the existing clipboard message (**zero new
message, zero capability** — FR-036's and FR-013(ii)'s own accounting), and
the rejected list above is unchanged: still no global toolbar control, still
no copy buttons on ordinary text.

## DS-011 - search: `FindState` + a lazy, single-copy index (W7's internals, decided)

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

## DS-012 — skins: `SkinState` over CSS variables (persistence amended by FR-025 → DS-020); watch item (a) DECIDED

**Decision (FR-014):** `Skin = Dark | Bright | System` as a `SkinState`
inside render-surface, applied through a `data-skin` attribute whose CSS
custom-property sets swap document background, text, chrome, controls and
find bar; `System` resolves through `prefers-color-scheme` with a
`matchMedia` change listener so a live OS flip restyles the window; the
launch value is `System` and nothing is ever persisted (SW-007 — requirements
made the no-memory rule a *requirement*, so this is compliance, not a gap —
**as written before O21: FR-025 now supersedes both halves, see the
O20–O22 amendment below**).
No contract message, no capability, no dependency (architecture's skins
section).

**Amended by the O13–O19 round (FR-017 → DS-014):** the *choice* moved
shell-side — the native View menu is the selector of record, the shell pins
it with `set_theme`, and the media query carries it — so `SkinState`'s
explicit-choice branch and the header control are gone (C5's removed-control
bullet); what remains here is exactly the part this decision always owned:
the **variable sets**, the `data-skin` attribute driven **unconditionally**
by the `matchMedia` listener (the old "only while `skin == System`" gate
retires with the frontend-held choice), the launch-is-system rule, and
nothing-persisted. Watch item (a)'s figure canvas is untouched. The
crossing accounting is DS-014's; this decision's CSS mechanism and its
"no contract message, no capability, no dependency" line stand unchanged.

**Amended by the O20–O22 round (FR-025 → DS-020):** "launch is System" and
"nothing-persisted" both narrow — launch applies the shell record's stored
`skin` pin (or System when the record is absent/empty), the record is written
by the menu selection handler, and *this surface still persists nothing of
its own* (its input remains the media query alone — W9 steps 1–2). The CSS
mechanism, the figure canvas and the "no contract message, no capability, no
dependency" line are untouched: the pin rides the platform channel, the marks
ride the shell's own menu.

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
- *Nothing escalates:* the fence stays as written - architecture's watch
  text routes escalation only if the fence itself would have to move, and it
  does not.

**Superseded in part (P1 item 2, 2026-12-20 - the owner's roadmap row,
FR-047):** the "fixed canvas" call stays the rule for the LIGHT skins, but
the dark skin now re-themes the diagrams with mermaid's own dark theme AND
pairs them with a matching dark canvas ("dark diagrams ... dark skin
becomes consistent" is the stated outcome, and FR-014's diagram-pixels
fence is amended for dark only). The live capture proved the pairing is
not cosmetic: a dark theme's pale edges vanish on a light ground - exactly
this item's own "cost with no fix" trap, reversed. The mechanism grows
from this stage's own family: the surface reads the effective skin at
render time (mermaid's `theme: "dark"` / `default` - the established
solution, the engine ships it), a skin flip re-renders the filled figures
through the one fill path, and `--mv-figure-canvas` joins the dark palette
(print re-forces it bright with the rest, the anti-drift pin intact). The
same round adds the diagram viewer (zoom/pan - the established lightbox
pattern), FR-047's first clause; both are page-side, nothing crosses.

## DS-013 - native title-bar theming: watch item (b) DECIDED - deferred, with reason

**The call: out of scope this round; deferred to the owner with its costs
named.** In the order it resolves:

1. **What the oracle can see.** AC-019 observes the *document surface's*
   computed colors, and FR-014's mechanism (system.md's fixed choice) is the
   CSS variable set — the surface the session skin controls end to end. The
   native OS title bar is platform chrome CSS cannot reach (architecture's
   honest boundary, final).
2. **Route 1 — shell-side theme set — failed at O9 on its *signal* half;
   FR-017 dissolves both halves (amended by DS-014).** As recorded, the
   route faced two blockers: the *frontend-invoked* `set_theme` command
   needs `core:window:allow-set-theme`,
   which `core:window:default` does not grant **[measured: the scaffold's
   `src-tauri/gen/schemas/acl-manifests.json` — the default set carries the
   window getters, `allow-theme` among them, plus
   `allow-internal-toggle-maximize`, and not `allow-set-theme`]** — that
   half still holds for a *frontend* invoke (ACL gates IPC; a plain
   Rust-side `Window::set_theme` call needs no permission — the same
   Rust-side-vs-capability split the clipboard plugin runs on, DS-009 and
   main.rs's own manifest comment); and **the load-bearing half**: the
   shell cannot learn the *session* skin without a signal — the OS
   preference alone cannot distinguish "the user chose bright while the OS
   says dark". That signal would be a fifth crossing message at that pass — a sixth since AR-1's grant (T-039) — and architecture's
   count then was four), and the count discipline still forbids exactly that; capability growth *for the skin*
   is what architecture declined to authorize (FR-014's boundary — the
   asymmetry is stated once, in DS-002). **O13 changed the premise: the
   selector moved into the shell's own menu (FR-017), so the menu event *is*
   the signal** — no crossing, no capability — which is exactly DS-014's
   chosen mechanism (W12).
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
   sees inside the window), and the **native** title bar stays outside the
   *designed* deliverable: it follows the platform preference, which is
   platform behavior, unless the incidental propagation DS-014 discloses
   moves it (W12 step 5: the skin's `set_theme` refreshes the Windows title
   bar, menu bar and the page's native scrollbars/form controls as a
    *side effect*, macOS/Linux follow app-wide
   appearance — disclosed, not designed, no oracle rests on it). If the
   owner reads FR-014 as *demanding* the native bar track the skin on every
   platform, that is a requirements-round
   decision with the two routes' costs above on the table — an escalation,
   never a hidden capability bolted on during implementation.

Closed here so the watch item carries a decision instead of drifting.
The O13–O19 amendment to route 1 does not reopen the item: it supplies the
signal FR-014 lacked *without* a message or a capability (DS-014), leaves
route 2 declined unchanged, and leaves the deliverable-deferred call above
intact — the watch carries its decision and this round's side-effect
disclosure instead of drifting.

## DS-014 — menu dispatch: shell-side actions, theme as the one shell→view signal (O13/O16/O17, decided; amended by FR-024 → DS-020, and by FR-016/017/018 → DS-021, DS-022)

**The tension.** FR-017 puts the skin selector in a native **View** menu
(shell-built, muda) while the skins live in the webview's CSS — so a menu
selection must reach the view, inside architecture's closed set of **five**
crossing messages and the **two-entry** capability floor (main.rs:217 pins
`["core:default", "core:window:allow-set-fullscreen"]`; the contract test
pins `{"open":null}` out-of-contract — `ipc-contract/src/lib.rs:174-175`,
`:267` "four out-of-contract payloads must be rejected"). FR-020/FR-021 add
optional File→Print and File→Reload entries to the same question.

**Decision: every menu action executes shell-side; the one shell→view state
push they need (the skin) rides Tauri's window-theme surface into the
`prefers-color-scheme` media query the frontend already listens to; print
completes shell-side via `Webview::print()`; reload re-runs the pipeline and
re-emits the existing `Render`. Zero new messages, zero capability entries,
no eval.** The candidate surfaces were verified in the local registry, not
recalled — the full quote table is C3's *Menu dispatch* block; the
dispositions in one line each:

- **`Webview::eval`** (`tauri webview/mod.rs:2173`) — rejected: eval is this
  round's banned class (T-003's rejected relay is the same shape — app data
  pushed through JavaScript around the contract).
- **A fifth `ShellToWebview` variant** — rejected without an architecture
  amendment: the closed-set test (`ipc-contract lib.rs:174-175, :267`) would
  reject it today, and growing the enum is architecture's call, not this
  round's (requirements FR-022 mechanism (c) rejects the sibling shape —
  payload extension — as "the same count problem in a different shape").
- **Frontend-invoked `plugin:window|set_theme`** (`window/plugin.rs:102,296`;
  `allow-set-theme` in the auto-generated permissions, absent from the floor)
  — rejected twice: wrong direction (the menu event originates shell-side;
  the frontend cannot know a click happened) and floor growth.
- **Frontend-built menus** (`@tauri-apps/api/menu.js:19` "Menus live on the
  Rust side, the frontend only holds handles") — rejected on the **crossing
  class**, not on capability: `core:menu:default` already ∈ `core:default`
  [measured acl-manifests], so the permission floor would not move — but
  the pinned API *does* wire the click back to the frontend:
  `menu/base.js:14-18` (`const handler = new Channel(); handler.onmessage =
  i.action`; `:51-57` the same inside `newMenu`), registered shell-side
  (`menu/plugin.rs:137,161-168`, `handler: Channel<MenuId>` at `:364-365,464`)
  and fed by the click itself (`menu/plugin.rs:903-913` —
  `if let RunEvent::MenuEvent(e) = e { … channel.send(e.id.clone()) }`).
  That Channel is a **shell→webview delivery of app data outside the closed
  event channel** — the five-message set counts only `core:event:default`'s
  two directions — i.e. the T-003 rejected relay / FR-022(c) fifth-crossing
  class riding a plugin Channel instead of a fifth variant (and acting on
  that click frontend-side would then invoke `plugin:window|set_theme`, the
  capability-growth rejection above). Requirements states the placement
  plainly: "the menu lives in the shell while the skins live in the
  webview's CSS".
- **Chosen — `Window::set_theme` (Rust-side)** (`window/mod.rs:1996`;
  `WebviewWindow::set_theme` `webview_window.rs:2422`; no capability: ACL
  gates frontend IPC, this is a plain method call): the Windows chain is
  registry-verified end-to-end — `tao windows/window.rs:945` →
  `CHANGE_THEME_MSG` (`event_loop.rs:621,2211`) → `update_theme` →
  `WindowEvent::ThemeChanged` (`event_loop.rs:2249`) →
  `tauri-runtime-wry/lib.rs:4243-4254` → `wry webview2/mod.rs:2053-2061`
  `COREWEBVIEW2_PREFERRED_COLOR_SCHEME`, whose own doc says it "affects
  things like `prefers-color-scheme`" (`wry lib.rs:1816`) — landing on
  **O8's already-shipped listener** (`render-surface.ts:874`). macOS pins
  `NSApplication` appearance (`tao macos/window_delegate.rs:360`
  `set_ns_theme` → `NSAppearanceNameDarkAqua/Aqua`), Linux pins the GTK
  prefer-dark flag (`tao linux/event_loop.rs:976-985`, "None means *follow
  the system*"); both are app-wide by Tauri's own doc
  (`webview_window.rs:2420`).

**Why the choice satisfies FR-014 without a crossing:** the shell owns the
*choice* (menu mark via `CheckMenuItem::set_checked` — `tauri menu/check.rs:49,126`;
this Tauri ships no radio type, so the handler keeps the three checks
exclusive), the media query carries the *effective* skin, and the frontend
keeps **no session state of its own** (W9 step 3; DS-012 amended): explicit
choice wins because a pinned theme short-circuits OS flips
(`tao windows/event_loop.rs:2239-2241` — `if from_settings_change_event &&
preferred_theme.is_some() { return; }`); system follows the OS because
unpinned flips re-drive the chain; **launch applies the record's pin, or
follows the OS when the record is absent/empty** — `tauri.conf.json` still
carries no `theme` key [measured] and `set_theme` remains runtime window
state, never a config key (**FR-025 supersedes this decision's original
"launch is system … never written (SW-007)" tail**: the settings record's
`skin` key is written by the selection handler and read once at setup —
requirements' restatement: "restored when remembered, system when not";
SW-007 is narrowed to exactly FR-025's records — three values then, five
since O36 — DS-020, DS-028).

**Amended by FR-024 → DS-020:** the same dispatch table gains the two
layout ids, whose effect is the *second* shell→view push — the `render`
message's `view.layout` field (payload `None` = view-only) — so "the single
shell→view state push they need" (this decision's original wording) becomes
**the two pushes these two surfaces fit**, with the variant count still four at that round (five since AR-1's grant, T-039)
and this decision's three rejections (eval, fifth variant, capability) still
standing for every other menu effect.

**Amended by FR-016/FR-017/FR-018 → DS-021, DS-022 (O23–O25):** the build
grows to FR-017's **two submenus** (W12 step 1 draws the exact enumeration) and
the table gains **four more ids**: the **fullscreen** id — a plain `MenuItem`
toggling `Window::is_fullscreen` → `set_fullscreen`, no mark, no record write,
no push (**DS-021**, including why *no mark can be kept true*: nothing
publishes a fullscreen change back to the shell) — and the three **zoom** ids,
plain `MenuItem`s emitting the same view-only `Render` with DS-022's one-shot
`view.zoom` field. So "the two pushes these two surfaces fit" becomes **the two
pushes these two surfaces fit, one of them now carrying two things** (layout as
settled state, zoom as a one-shot step — same message, same variant count **five**),
while fullscreen joins print and reload as the *no-push* actions. This
decision's three rejections (eval, fifth variant, capability) stand unchanged
for every menu effect — the new ids each ride a surface already chosen above.

**Costs and side effects, stated:** the same call refreshes the native title
bar (`tao windows/dark_mode.rs` — `try_window_theme` `:118`,
`refresh_titlebar_theme_color` called `:134`, defined `:165`) and
menu bar (`tauri window/mod.rs:2007`) where the platform propagates it, and
it re-skins the page's **native scrollbars and form controls** (UA styles
ride `prefers-color-scheme` with the content — arguably inside FR-014's
"controls" scope) — *more* of FR-014's stated "title bar/chrome" scope for
free, with **no capability** (DS-013's declined frontend `allow-set-theme`
stays declined - this is a shell-side Rust call, a different surface);
platforms that don't propagate keep DS-013's recorded boundary untouched.
The Windows chain is registry-verified; macOS/Linux propagation into
WebKit's media query is app-wide platform behavior [known] - **owner-run
AC-022** on the reference machine, FR-008 matrix legs elsewhere. **Print** rides
`WebviewWindow::print()` (`webview_window.rs:2430-2435`; wry per backend:
`webview2/mod.rs:1932`, `webkitgtk/mod.rs:781`, `wkwebview/mod.rs:949`) — a
first-class Tauri API, not design-side eval (the Windows backend's internal
implementation evaluates `window.print()` — wry's own code, no application
data crosses it). **Reload** rides the shell running W4 step 5's arm
directly — FR-021's own words: "with no crossing at all".

**Rejected future path, recorded:** a menu feature whose view effect cannot
ride these surfaces — a **zoom menu entry** was the named example (W14 step
6) — would require a message beyond the closed set (a fifth then, a sixth since AR-1's grant, T-039) or a capability entry; the rule this
round leaves behind: *never a message beyond the closed set without an explicit
architecture-amendment request, never capability growth without the
decision, never eval.* **Superseded in part by O23–O25 (the example, not the
rule):** the zoom entry the owner asked for (O25) did **not** take that path —
FR-018's own headless leg requires the chosen mechanism to "stay inside the
closed message set", so DS-022 extends the *existing* view field instead (one
variant, zero capability, no eval): the shape change this paragraph treated as
the last resort is the sanctioned candidate (a) FR-024 already reopened, and it
is *why* the fallback rule above still stands untouched for anything that would
need a real sixth message. `File → Open…` keeps its declared accelerator
untouched (T-023's both-sub-causes record stands; no menu feature depends on
an accelerator — the shortcut class is the frontend chord per O18). **Since O36 (T-078 →
W12 step 3f, DS-027/DS-028)** this dispatch map additionally routes the
Edit trio (`find` / `select-all` / `copy` ⇒ the view-only `Render` with
`view.action`), `fit-width` (session flag + `set_checked` + `view.fit_width`),
`back` (`open_back`), `close` (`close_document` → the `empty` payload),
`properties` and `shortcuts` (the two DS-024 dialogs) and `recent-{i}`
(bounds-checked `run_open`) — the ruling itself ("menu actions execute
shell-side; the shell→view effects ride the surfaces that fit them") is
applied unchanged: four of the new ids take the sanctioned envelope field,
the rest cross nothing at all, and **no variant, no capability and no eval
enter with them** (the table above's three rejections still stand).

## DS-015 — links: shell-side navigation interception + source-dir resolution (O18/FR-022, decided)

**The tension.** FR-022 routes link clicks by kind (local → viewer, http →
default browser, `#` → routing only, other scheme → external default) while
the page's origin is the *application's*, so a raw relative href resolves
against the app — not the source document (requirements' own page-origin
problem, FR-022 mechanism note) — and mechanism (b), a frontend click relay,
is T-003's rejected class (path-carrying crossing), rejected by reference.

**Decision: one shell-side navigation handler decides every navigation, fed
by mdcore's render-time href marking and resolved against the source
document's directory from shell state.**

- **Surface (registry-verified):** an inline Tauri plugin with
  `on_navigation` — `tauri plugin.rs:442-463`, whose own example is the
  allow-rule pattern ("Returning false cancels the navigation"; the example
  quotes `url.scheme() == "tauri" || (cfg!(dev) && …localhost)`). The manager
  installs the wrapper on **every** webview regardless of creation path —
  `manager/webview.rs:601-629` (builder handler first, then plugin hooks) —
  so the config-created main window is covered without rebuilding it.
  Tauri's builder surfaces are quoted alongside:
  `WebviewBuilder::on_navigation` (`webview/mod.rs:535`,
  `F: Fn(&Url) -> bool + Send + 'static`) and
  `WebviewWindowBuilder::on_navigation` (`webview_window.rs:266`); wry backs
  all three platforms: `with_navigation_handler` (`wry lib.rs:1309-1315`),
  `add_NavigationStarting` → `SetCancel(!allow)` (`webview2/mod.rs:790,803`),
  `connect_decide_policy` (`webkitgtk/mod.rs:562-565`), the WKWebView
  navigation policy delegate (`wkwebview/mod.rs:642`). Requirements'
  mechanism (a) verified in the registry, not assumed; the frontend-relay
  fallback (b) stays archived as T-003's rejected class with its
  architecture flag — it was never needed, and it stays rejected.
- **Marking happens at render (mdcore), resolution happens at activation
  (shell).** The AC's mdcore-vs-shell question splits along the boundary
  that matters: mdcore classifies and marks — every href with **no scheme**
  that is **not fragment-only** and **not protocol-relative** (leading `/`
  included: requirements folds it into "local hrefs … resolved against the
  source document's directory") becomes
  `"/__mv_open/?h=" + encodeURIComponent(raw_href)`; `http(s):`, other
  schemes and `#…` pass through byte-identical (AC-027's headless legs are
  exactly this triple). Reasons it is not the other way round: (1) mdcore is
  `&str`-pure (C1/D2 — no path enters the parse core, so it *cannot* join a
  source directory; a base-path parameter would put filesystem knowledge in
  the pure core for nothing); (2) the shell post-process alternative would
  mean string surgery over emitted HTML in C3 — a second owner of link
  emission mdcore already has, and fragile against escaping; (3) **the
  page-origin problem** decides the marker's *form*: left raw, the browser
  resolves the href against the app origin (`wry lib.rs:1824-1830`
  `with_https_scheme` doc: `http://<scheme>.path` on Windows,
  `<scheme>://path` on macOS/Linux) and clamps `..` against the *origin*
  root — the source-relative meaning is destroyed before any shell code sees
  it; a marker URL sidesteps resolution entirely (query strings are not
  dot-segment-normalized), so the author's raw href arrives intact.
- **Resolution and routing (shell, at click):** percent-decode the raw href,
  join it onto `ViewerState::Document.path`'s parent directory — the one
  place both the path and the activation exist — then gate the target like
  W11's drop (is a file, `.md`) → pass: `run_open` re-entry (the same
  pipeline; old watch released, new watched — FR-022's watch-switch rule);
  fail: cancel + external default. `http/https` → cancel + default browser;
  fragment → cancel; any other scheme → cancel + system handler; the app's
  own document URL → allow; **everything else is decided** - the page never
  navigates away. C4's no-path rule holds throughout THIS route: the payload
  carries only the author's own link text; the filesystem path never leaves
  shell state (and since O42/AR-5 the render TAB LIST alone carries each
  tab's path as FR-039's display string - link data stays pathless).
- **External open enters with no dependency:** `std::process` per OS —
  Windows `rundll32 url.dll,FileProtocolHandler <target>`, macOS `open`,
  Linux `xdg-open` — argument-array spawn, no shell string (a
  document-authored URL cannot inject commands). No crate enters either
  tree, so the gate's mirrors don't move — and architecture's **D1 is an
  enumerated allow-list** ("shell may depend on mdcore, watcher,
  ipc-contract, serde_json, Tauri APIs, and the three Tauri plugin crates",
  architecture.md:215), so *any* direct edge would be an architecture
  change this arc cannot make (architecture is closed); `std` is not an
  edge. Requirements mechanism (a)'s
  one-motion sentence is recorded as the standing rule *if* implementation
  ever swaps in a helper crate (the local registry carries no
  `open`/`webbrowser` crate to verify offline anyway — Q-003 posture kept).

## DS-016 — layout modes: frontend CSS sheets over the same nodes (O15/FR-019, decided; the figures and the base width rule amended by O26 → DS-023)

**Decision: mode is frontend state (`data-layout` on the document
container); infinite is the untouched default; A4 is CSS over the identical
DOM — 210 mm column (the figure of record), a visible separator every
297 mm, continuous flow — with a content-anchor re-scroll on every switch.**

**O26 amendment (decided in DS-023, this document's delta round):** the
*figures* above were portrait-only when this decision was written — DS-023
widens them to the three-mode set (portrait 210 mm / 297 mm pitch,
landscape 297 mm / 210 mm pitch — two `data-layout` **values** on this same
one attribute, geometry parameterized over both) and amends the *default*
half: infinite's base rule loses its `max-width: 60rem` cap so the document
width follows the window (FR-019/O26's owner word). Everything else in this
decision stands as written: frontend application (never mdcore), CSS bands
over the same nodes, no wrapper elements, one DOM copy, `content-visibility`
untouched, the anchor re-scroll.

- **Why frontend, not mdcore:** the payload must stay mode-independent —
  sheets in the html would put A4 structures into the *default* markup
  (FR-019's zero-regression sentence forbids exactly that) or demand a
  second payload for the second mode (two DOM copies — MEM-001's single-copy
  rule breaks; plus a mode field would be contract growth — and note the
  distinction: *sheets* in mdcore's html is still forbidden, while the *view
  state* the shell carries alongside the payload is DS-020's FR-024 candidate
  and adds nothing to mdcore). Mode **application** is frontend state
  (`data-layout`); its *value* is shell-owned and persisted (FR-025), and the
  live switch crosses exactly one widened message — `RenderView { payload:
  None, view }` — with **no variant, no capability** (this bullet's original
  "session-only runtime state (SW-007), the switch crosses nothing" is
  superseded: the count is unchanged by the switch (five since AR-1's grant, T-039), the crossing is a shape change), and
  A-002's determinism is untouched: same input
  ⇒ same payload, in either mode.
- **Why CSS bands, not JS chunking:** measured against this round's other
  mandates — chunking re-runs whenever async block resolution changes
  heights (mermaid/katex settle post-present), needs a maintenance
  measurement pass, and puts wrapper elements into the markup that AC-024's
  static leg must then keep excluding. The CSS form needs none of it: the
  presented DOM is byte-identical across modes (one copy,
  replace-never-merge untouched), `content-visibility` keeps culling
  off-screen blocks unchanged (bands are backgrounds — no contain
  boundaries to fight), and nothing *can* clip at a sheet edge because no
  box fences the content — FR-019's "flows across the sheets … nothing
  clipped" holds by construction. mdcore-side sheets are rejected with DS-016's
  first paragraph.
  **O29/O30 supersession (DS-025):** this bullet's verdict — *Why CSS bands,
  not JS chunking* — is superseded for the A4 modes. Requirements rewrote the
  bullet's subject: content must now *end* at the sheet's bottom edge and
  resume on the next sheet ("instead of flowing continuously under painted
  separator bands"), so CSS bands are no longer the mechanism and W15's
  wrapper prohibition is overridden on FR-024's precedent (the override write
  is in W15's supersession block). The JS-chunking decline itself is quoted
  then re-examined inside DS-025 — the *premise* changed (the wrapper is now
  demanded, the static legs re-derive, requirements hands the settling and
  measurement problems to this stage), the *reasons* survive as costs DS-025
  manages. What of this bullet still stands, stated so nothing is lost: the
  mdcore rejection, the one-copy argument ("the presented DOM is
  byte-identical across modes") and the anchor rule — all untouched; what
  does not stand is "CSS bands" as the A4 mechanism and the *no edge that can
  clip* construction it rested on ("nothing *can* clip … because no box
  fences the content") — clip-prevention moves to DS-025's binning guarantee
  (content never crosses a page end; never silently clipped).
- **Anchoring:** record the topmost visible block + pixel offset before the
  attribute flips; re-scroll to that block after layout settles — the round
  trip lands on the same content region (FR-019's sentence), nothing lost,
  nothing duplicated (the same nodes through one reflow).

## DS-017 — zoom: the CSS `zoom` property on the content root (O14/O18/FR-018, decided; the "no zoom menu entry" tail superseded by O25 → DS-022)

**Decision: `#mv-document` scales with the CSS `zoom` property; range
50%–300% in 10% steps (this stage's numbers — FR-018 delegates them);
clamp at the bounds; Ctrl/Cmd+0 restores `zoom: 1` exactly; remembered
across relaunch in `localStorage` since FR-025 (this decision's original
"session-only" is superseded — W14 step 4, DS-020's ownership row);
chords are frontend keydown; no zoom menu entry — **this tail is superseded
by O25: the three View-menu entries exist as of the O23–O25 round, reaching
the page on DS-022's one-shot `view.zoom` step field (the decline is
re-examined and lifted there; W14 step 6 quotes what it used to read).**

- **Mechanism, judged against the three named candidates:** `transform:
  scale` — rejected: layout does not reflow, so scroll extents and the find
  overlay's document coordinates desynchronize from the scaled paint, and
  print paginates the unscaled layout. Root font-size scaling — rejected:
  mermaid SVGs carry fixed pixel geometry, so diagrams (FR-018 names them)
  would not scale; a `zoom`-driven layout scales replaced SVG content with
  the box and keeps text reflowing, keeps find rects in one visual space
  with the overlay (the index holds node refs, untouched), and keeps print
  consistent — the print stylesheet pins `zoom: 1` under `@media print`
  (DS-019), so screen scale never leaks into pagination. Selection and copy
  are unaffected (FR-013 rides on unchanged). Chrome and the native
  menu sit outside `#mv-document` — FR-018's scope sentence, structurally.
- **Chords:** the browser-typical class (O18) in render-surface's existing
  keydown handler — Ctrl/Cmd + `+`/`=` (both zoom in, as browsers do), `-`,
  `0` — `preventDefault()`ed; modifier composition with W7/W10/C6 handlers
  is in W14 step 1 (no keydown matches two handlers). Page keydowns arrive
  despite WebView2's default browser accelerator keys (`wry lib.rs:1772`
  `browser_accelerator_keys: true`) — measured in this repo: F5's chord
  works today (`bridge.ts:78-84`) and T-023's capture saw page keydowns
  under focus; and native zoom hotkeys are off at their defaults (wry
  `lib.rs:876` `zoom_hotkeys_enabled: false`, Tauri config default `false`
  at `config.rs:2456`, no key in `tauri.conf.json` [measured]) — the
  frontend chords are the only **keyboard** zoom trigger (no native hotkey, no
menu accelerator — T-023), and since the O23–O25 round the View menu's three
entries are the mouse route into the very same step functions (DS-022).
- **No zoom menu entry — the recorded decline, superseded by O25 → DS-022
  (quoted then replaced, per this file's convention).** What this bullet used
  to read: "**No zoom menu entry:** FR-018 *may* offer one riding FR-017's
  mechanism — declined with reason: the theme surface carries a color scheme,
  not a scale; a menu-driven zoom needs a shell→view signal these surfaces
  lack, i.e. exactly the fifth message DS-014 refuses absent an architecture
  amendment (a fifth at that pass, a sixth since AR-1's grant, T-039). The
  required chords stand without it." **Replaced:** O25 — "also, where is the
  zoom?" — exercises FR-018's option and overrides the verdict (the same
  override pattern O20 applied to W15), and the *reason* is re-examined rather
  than inherited: the first clause still describes the theme surface truthfully
  but is no longer binding (a second shell→view surface exists since DS-020
  shipped at T-037), and the second clause's conclusion does not follow once
  the field carries the **step** instead of a scale (the shell needs no
  report, so nothing grows: one variant, no capability). **DS-022 holds the
  full re-examination, the mechanism and the sample consequences**; the
  required chords stand unchanged either way — they remain the keyboard route.
- **Compose:** zoom × mode (independent state; sheets scale with it —
  FR-019's own sentence — and mode switches never re-scale), zoom × find
  (overlay rects and highlight boxes share the scaled visual space; the
  index holds node references, which zoom cannot invalidate — DS-011's
  invariant), zoom × mermaid (resolved SVG scales as replaced content, no
  re-run; the copy control rides along),
  **and — since O29/O30 (DS-025) — zoom × pagination:** the zoom still
  applies to `#mv-document`, which in an A4 mode *is* the sheet stack, so one
  uniform scale moves sheets and their content together (the sheets keep
  their A4 proportions — FR-019's own sentence — and nothing can desync the
  boxes from what they hold). **Answering the composition question directly:
  zoom scales the SHEET WITH ITS CONTENT inside it — one element, one scale —
  never a content-only reflow inside a fixed box** (that is DS-017's own
  semantics carried over: `zoom` reflows layout at the scaled geometry, which
  is why `transform: scale` was rejected back then — boxes, rects and print
  all stay in one visual space). The split is MEASURED in the active zoom's
  geometry (`getBoundingClientRect` after zoom scales box and content alike),
  which is literally FR-019's "at every zoom level the page breaks are
  derived for the scaled geometry"; a zoom step invalidates the pass with
  W15 step 4's anchor applied, and `@media print`'s `zoom: 1` (unchanged,
  DS-017's print-interaction judgment) prints exactly the same block set per
  sheet — a uniform scale cannot change which block fits which sheet, so the
  printed N and breaks equal the screen's at any screen zoom (O30's goal).
**Since O36 (T-078, item 7 → W14 step 5b / DS-030 (4))** the scale gains a
third trigger: the `{passive:false}` `wheel` listener steps the very
`stepZoom`/`resetZoom` this decision defines, so the clamp, the exact reset
and the `localStorage` write are shared by chord, wheel and menu alike — and
the one-system half of that ruling rests on this decision's own native-hotkey
quote (`zoom_hotkeys_enabled: false` ⇒ `SetIsZoomControlEnabled(false)` ⇒ no
Ctrl+wheel zoom in WebView2 on Windows). The readout (item 19) hangs off
`applyZoom` beside it and reports nothing shell-side, so DS-017's "the scale
never leaves the page" line needs no re-derivation.

## DS-018 — highlight engine: frontend `highlight.js` post-pass (O19/FR-023, decided)

**Decision: highlight.js, bundled as a pinned npm UMD asset like
mermaid/katex, applied frontend-side in `present()`'s blocks-after phase as
a post-pass over the `language-*` classes pulldown-cmark already emits.**

- **The pick, with evidence:** BSD-3-Clause — **already on all three
  sixteen-id mirrors**: system.md's gate-section list, quoted verbatim —
  "`MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`, `BSD-3-Clause`,
  `0BSD`, `Zlib`, `Unicode-3.0`, `MPL-2.0`, `CC0-1.0`, `MIT-0`, `Unlicense`,
  `ISC`, `BSD-2-Clause`, `Python-2.0`, `BSL-1.0`, `BlueOak-1.0.0` — sixteen
  ids" (system.md, O9's approved list); `deny.toml:35` `"BSD-3-Clause"`;
  and `tools/verify.mjs`'s `APPROVED_LICENSES` (measured — same sixteen as
  system.md's list); requirements FR-023 recorded the evidence this design
  relies on ("BSD-3-Clause (an approved free/open license id under the
  gate), a UMD asset bundled offline exactly like the mermaid and KaTeX
  bundles"). The UMD join point is `tools/build-frontend.mjs:91-99` — its
  npm-dist copy list gains `highlight.min.js` beside `mermaid.min.js` and
  `katex.*` (same pinned-asset pattern: `package.json` + lock, offline at
  runtime — Q-003's answer for this engine is the same answer as for the
  other two bundled assets). **O9's one motion:** package.json/lock entry +
  the copy line; no license id moves (BSD-3-Clause is pre-approved in all
  three mirrors), so `deny.toml` (Cargo side — untouched, no Rust dep) and
  `verify.mjs`'s inventory (it walks `package-lock.json` and reads the
  license field — measured `npmLicenseInventory`) need no list change —
  system.md's asset sentence updates at the system lane's next touch (handoff
  recorded here, the repo's standing pattern) — gate re-runs counted zero.
- **Frontend-side, with the crossing-audit consequence stated:**
  post-processing the *already-emitted* `language-x` class
  (pulldown-cmark 0.13.6 emits `<pre><code class="language-…">` — html.rs:265
  [measured in the local registry]; mdcore's own test already pins that
  mermaid fences do *not* carry it — `mdcore/src/lib.rs:602`) means **no
  `BlockKind` growth** — `BlockKind = Mermaid | MathInline | MathDisplay`
  is untouched, the contract is untouched, the round-trip sample set is
  untouched, mdcore's D2 manifest is untouched, and the crossing audit
  lands at zero: no message, no capability, no eval (the five-message set
  restated, C4). **syntect is rejected on the record**: it is a Rust
  dependency *inside mdcore* — amending C1's pure-parse-core boundary and
  D2's manifest (architecture territory, flagged not taken — requirements
  FR-023's own words: "it amends design's pure-parse-core boundary (C1) —
  flagged here as a consequence, not decided"); it grows the binary and
  adds render CPU inside NFR-PERF-001/002's envelopes (requirements'
  quote); its one real advantage — a headless Rust unit could assert token
  colors — is honest but does not outweigh an architecture amendment plus
  envelope risk for a presentation feature; and it is absent from the local
  registry (nothing in the tree pulls it), so its license could not even be
  verified offline under this trial's Q-003 posture. **shiki** (wasm +
  oniguruma, async pipeline) and **prism** (ecosystem churn, no advantage)
  stay rejected with requirements' recorded reasons.
- **The pass:** for each `pre > code[class^="language-"]`, if
  `hljs.getLanguage(tag)` knows the tag → highlight; otherwise leave the
  block plain — **unknown language = plain pre, no badge** (FR-023's rule:
  an unrecognized tag is not a rendering failure, so FR-007's visible
  indication stays reserved; auto-detection stays off so "unknown" never
  silently colors). Runs inside `present()`'s blocks-after phase — paint
  first, blocks after (PERF-001's structural support extends: the first
  frame never waits on highlighting); re-runs on every `present` (the swap
  invalidates the old DOM). **NFR hand-off, flagged verbatim, not edited:**
  architecture.md's QA rows currently read "**no JS syntax-highlighting
  engine in v1** (system.md's carried trade-off 1 — CSS styles the code
  blocks)" (architecture.md:383, the 2.0 s row) and "One DOM copy,
  `content-visibility` (or equivalent) for off-screen subtrees, **no
  highlighter** (system.md trade-off 1)" (architecture.md:386, the 1,600
  MiB row) — **both rows rewrite when this feature lands; architecture.md
  is closed this arc and is not touched here** — the hand-off stands
  flagged for that stage's next touch, exactly like the earlier zlib and
  doc-status handoffs. **PERF re-measure, restated:** NFR-PERF-001 (≤ 2.0 s)
  and NFR-PERF-002 (≤ 300 ms) SHALL be re-measured with highlighting ON and
  SHALL hold as stated (FR-023's "no new numbers" rule; the engine moves no
  envelope by design — blocks-after paint, frontend-only), and NFR-MEM-001's
  bound applies with the feature present (the UMD asset joins the bundled
  ones the memory composition already counts).
- **Skin-aware theme (DS-012's method):** token colors live as CSS custom
  properties inside the three skin sets — the theme is the surface's own
  CSS following `data-skin` like everything else (FR-023: highlighted tokens
  are viewer CSS, diagrams/formulas stay content — the fence unchanged);
  legibility is judged by DS-012's measured method — contrast is the
  observable, no new number. **Copy stays correct by construction:**
  selecting a highlighted block's text copies exactly the code text (token
  spans are styling, not payload — FR-013(i)), and the diagram/formula copy
  controls are untouched (they live on other block kinds).

## DS-019 — print stylesheet + routes, and the reload retry state (O16/O17/O18/FR-020/FR-021, decided)

**Print — routes first.** The chord is the required zero-crossing route
(FR-020): Ctrl/Cmd+P → `preventDefault()` → the page's own `window.print()`
(W16). Availability, split honestly by evidence: **WebView2's in-page entry
is proven from wry's own source** — wry's Windows shell print *is*
`self.eval("window.print()", …)` (`webview2/mod.rs:1932-1937` [measured]),
and Tauri's doc asserts the cross-platform claim
(`webview/mod.rs:1623-1626`: "`window.print()` works on all platforms"
[known]); **WebKitGTK's in-page entry cannot be verified headlessly from
this machine** — no WebKit source exists in the local registry, and wry's
GTK path deliberately uses the native `PrintOperation::run_dialog` instead
(`webkitgtk/mod.rs:781-784` [measured]) — so FR-020's named unknown stays
open *as an in-page question* and is **flagged for owner-run
design-verification** (written, never executed here). The fallback FR-020
prescribes — the File→Print menu entry — is registry-solid on exactly that
backend: `WebviewWindow::print()` (`webview_window.rs:2430-2435`) routes
per-platform (`webview2/mod.rs:1932`, `webkitgtk/mod.rs:781` **native GTK
dialog, independent of the in-page entry**, `wkwebview/mod.rs:949`), it
rides DS-014's menu mechanism ("still no fifth crossing" — it needs none),
and it works whether or not the in-page entry turns out available on
WebKitGTK.

**Print — the stylesheet** (frontend, `@media print`; the hide-list is
FR-020's enumeration): hide `#mv-chrome` as a whole (covers the find bar
`#mv-find` with `#mv-find-query`, `#mv-find-count`, Previous/Next/Close, and
the skin row `#mv-skins` — kept as a selector for the printed-surface check
even though FR-017 moved the row into the native menu, which never prints
anyway), hide `#mv-find-overlay`, hide `.mv-copy-corner` and
`.mv-copy-chip`, keep `#mv-document` shown. **Color rule (judged):** print
forces the **bright surface** — white background, dark text, that skin's
content colors — whatever `data-skin` the screen shows, with
`print-color-adjust: exact` so backgrounds print explicitly instead of
relying on the browser's background-printing option (FR-020's stated
reasoning: paper is a light medium, most printers drop fills, dark-skin
output would print illegibly; pinning the light surface makes output
identical on every platform). The screen skin is unaffected
(print rules are media-scoped). Pagination is the browser's natural
fragmentation — no fixed print heights, no `break-inside` invention
(Q-006 discipline); the W15 screen bands are screen-scoped and do not
double-print; printing writes no file (C-003 — this is print, not Q-006's
export-to-PDF).

**O29/O30 supersession (DS-025, FR-020's print-match clause).** In an A4
mode the browser's natural fragmentation is superseded: the screen's page
boxes ARE the printed pages (the same-model route — W16 step 5's new text),
so paper gets `break-after: page` between boxes and an injected,
mode-scoped `@page { size: A4 <orientation>; margin: 0 }` instead of a
second, print-only derivation of breaks. What of this decision survives
verbatim: the hide-list, the bright-surface rule and `print-color-adjust`
(AC-025's pins), "no `break-inside` invention" (a `break-after` between
whole boxes invents no fragmentation — and no box ever needs to break),
Q-006's fence, `zoom: 1` (DS-017's judgment, now also the reason the
printed N equals the screen N), `#mv-document` shown with
`content-visibility: visible` for print, and C-003 — no file is written.
Outside an A4 mode nothing changes at all (FR-020: "Outside an A4 mode
nothing changes"), because the injection and the boxes exist only while
`data-layout` does.

**Reload — state retention (FR-021's cited-not-solved).** The refresh arm
needs to recover *which document failed*, so `ViewerState::Unreadable`
gains `retry: Option<UnreadableRetry>` — `Open(PathBuf)` for an open-path
failure, `Gated(PathBuf)` for a single-item drop-gate rejection, `None`
only where no single document was ever named (multi-item drop: there is no
"that document" to try, so reload re-presents the recorded error — the
matrix cell honestly). The *entry* is recorded, not just the path, because
the retry must re-run the same gate that produced the error to keep the
visible kind stable (`Gated` re-yields the deterministic `NotTextFile`,
`Open` re-yields its own `ReadErrorKind` — no message flips kind across
retries). The payload is unchanged: the path lives in shell state and never
crosses (C4's no-path rule is about the payload - it holds for this payload
and every payload except FR-039's tab-path display field, AR-5's bounded
grant). **T-017's
startup re-present retires as a *premise*, not as a guarantee:** its rule
said "no path is held, so no re-read" — FR-021 removes the path-less state,
so the arm's `Unreadable` branch becomes the retry; the delivery guarantee
T-017 bought is untouched because every branch still emits whenever state
holds a presentation. **No distinguishable intent, deliberately:** startup
replay and manual reload are the same `Refresh` with no fields — carrying
an intent would mean a payload extension, which requirements already
rejected as the same count problem (FR-022 mechanism (c)) — so one
state-derived rule serves both, and it serves them correctly: at startup the
retry re-derives from state (the Document leg's "same bytes unless the file
changed mid-flight, where the newer read wins" idiom, applied uniformly),
under a manual reload it is exactly FR-021's retry. Triggers: F5 (existing
bridge listener), Ctrl+R (joined into it — browser-typical, same message,
no variant), and File→Reload (DS-014 step 7, shell-direct, zero crossing).

## DS-020 — view settings: the layout–menu crossing and the two stores (O20–O22 / FR-024 / FR-025, decided; extended by FR-018 → DS-022)

**The tension.** O20 moves the layout selector into the native **View** menu
("layout also goes to the menu. layout - Infinite or Dina4.") and O21 asks the
three view values to survive a relaunch — against two facts design must not
paper over. (1) **Layout has no platform channel**: `data-layout` is pure
frontend state, and the skins' `Window::set_theme` trick carries *a color
scheme*, not a layout flag (FR-024's cited question; requirements quotes this
document's own W15 step-2 decline verbatim — "a View-menu A4 entry is
declined for the reason DS-017 records … menu entries live shell-side" — and
records that **O20's owner word overrides it**, so W15's header toggle is out
and the two View entries are in). (2) **The marks are shell-side**: the View
menu is the selector of record, so the shell must know both values *at
startup*, while the page is what applies them — and the two sides cannot read
each other's storage (DS-002: no frontend `fs:*`; the shell's only route into
the webview is the counted channel — `Webview::eval` is the banned class).

**Decision (one pick, stated decisively): layout rides candidate (a) — the
`render` payload extension.** `ShellToWebview::Render` keeps its **single
variant**; its payload widens to `RenderView { payload: Option<RenderPayload>,
view: ViewSettings }` (C4 carries the wire form:
`{"render":{"payload":<…>|null,"view":{"layout":"infinite"|"a4"}}}`). The
`payload: None` form is the **view-only update**: a layout menu click emits it
and the surface flips the attribute with W15's anchor rule — no file read, no
parse, no `present` of a document that did not change, and it works in
`Empty`/`Unreadable` states too (no shell-side payload retention needed,
no identity-skip trick in `present`). Every document render carries `view`
with it, so **any paint produced by a render already has the stored layout**.
**Extended by FR-018 → DS-022 (O23–O25):** the same pick, one field wider —
`ViewSettings { layout, zoom: Option<ZoomCommand> }`, wire
`{"render":{"payload":<…>|null,"view":{"layout":…[,"zoom":"in"|"out"|"reset"]}}}`
— the *first* field unchanged (settled shell-owned state, replayed on every
delivery) and the new one one-shot (set only by the menu click that asked for a
step, absent everywhere else, never persisted shell-side). Candidates (b) and
(c) are re-rejected there for zoom with this section's own quotes, so the
variant count, the floor and the "no sixth message" claim all stand.

- **Why (a), with the registry quotes.** The closed set counts **variants**,
  not fields: `ipc-contract/src/lib.rs:174-175` pins `{"open":null}` as
  out-of-contract and `:267` "four out-of-contract payloads must be rejected"
  — neither test's *subject* moves (still one shell→webview variant): only the
  render **samples** are re-pinned to the new wire — three accepts (both
  `RenderPayload` arms plus the view-only form) — and `:267`'s count text
  follows the rejects (four → five: two re-shaped, one new `view.layout`;
  implementation's same-file motion). The crate's own doc claim "Closed set: no fifth
  message exists" survives verbatim — until AR-1's grant (T-039), when that doc line moved with the implementation ticket. Architecture fixes the *count* and
  delegates the shape: "design's amendment round amends its enums to exactly
  these four **(the precise type and serde spelling is design's)**"
  (architecture.md:175) — so the field is design's to add. Requirements
  *names* this candidate for design (FR-024: "the same message with a changed
  shape, which is a contract change carrying its mirrors and the round-trip
  test"), which re-opens FR-022(c)'s rejection **for this field only** — that
  rejection still governs paths and intent (`Refresh` stays field-less), and
  is honored here by asking, not assuming: the one architecture text that
  would read stale — "shell → webview `render(payload)` **(initial paint and
  every replacement)**" (architecture.md:167) — gets the note request **AR-2**
  (*Architecture-amendment requests*).
- **Candidate (b), the fifth message — not chosen, and not needed.** A
  `ShellToWebview::ViewState` variant would be semantically the same delivery
  and cost exactly the thing AC1 guards: the count 4→5, the crate doc, the
  closed-set test, architecture's Interfaces bullet and every restatement in
  this file. Layout does not need it — (a) delivers the same bytes inside the
  message that already reaches the page at every presentation — so no count
  growth is requested for layout. (The one growth this round's design *does*
  request is Ctrl+O's, a **webview→shell** need: AR-1.)
- **Candidate (c), DS-014's plugin Channel — rejected again, with the same
  quotes.** Layout differs from a menu click in *nothing* that matters: the
  event still originates shell-side, and the Channel is still "a shell→webview
  delivery of app data **outside the closed event channel**" —
  `menu/base.js:14-18` `const handler = new Channel(); handler.onmessage =
  i.action`, fed shell-side by `plugin.rs:903-913` — i.e. T-003's rejected
  relay / FR-022(c)'s fifth-crossing class riding a plugin Channel instead of a
  fifth variant, while `@tauri-apps/api/menu.js:19` ("Menus live on the Rust
  side, the frontend only holds handles") would also move menu ownership
  against FR-017's shell-built menu — and acting frontend-side on that click
  needs the capability growth DS-014 already declined. Re-rejected unchanged.

**Ownership — one source of truth per value, two stores, no split brain
(AC2's coupling, resolved).** A *single* store is impossible without paying a
second crossing, so each value goes to the one side that both *sees* it and
*needs* it:

| Value | Store (the single source of truth) | Who applies it at launch | Why this side |
|---|---|---|---|
| `skin` | **shell settings record** (`StoredSettings.skin`) | shell: `set_theme(pin)` at setup → the media query's first evaluation (W9/W17) | the explicit-vs-system distinction exists **only** shell-side (the pin; DS-014: "the frontend keeps no session state of its own"), and the mark is shell-side |
| `layout` | **shell settings record** (`StoredSettings.layout`) | shell marks the menu at setup; the page applies `view.layout` with the first render (and on every menu click) | O20 coupling: the mark is shell-side. The frontend keeps **no** layout store — its module value is *derived* from `view`, single writer (the shell) ⇒ split-brain is structurally impossible |
| `zoom` | **webview `localStorage`** (`zoom`) | page, at module load, before any content exists | only the page ever sees the chords; the three menu entries carry **no mark** (DS-022: the scale is never reported shell-side, so a mark could not be kept true — same observability wall as DS-021's fullscreen entry), and a shell-side copy of the *scale* would cost a *webview→shell* variant beyond the closed set (a fifth then, a sixth since AR-1's grant, T-039) for a reader that must not exist — which is why O23–O25's menu route relays the **step** shell→view instead: the store, the writer and this row are unchanged by DS-022 |
| `recent` (**since O36 → DS-028**) | **shell settings record** (`StoredSettings.recent`, paths only) | shell: the session copy is seeded at setup and the File menu's recent tail is rebuilt from it (item 11) | FR-030 fixes it: "shell-side end to end — the File menu is the shell's and the paths are the shell's"; paths never cross and never leave the shell's own storage |
| `positions` (**since O36 → DS-029 (5)**) | **webview `localStorage`** (`positions`, digest-keyed) | page: written on scroll, read once in `present`'s document arm | the corrected cost FR-025 quotes — "CONTENT-HASH KEYED (not the path) or it becomes a flagged crossing": only the page ever sees the presented content, and it never learns which path produced it |

Neither store is a mirror of the other: **no value is written twice**, every
mark is rebuilt from the record the page is also served from, and — **OLD
(this clause until the O36 round):** "the record holds two enum strings only —
no path, no geometry, no document content (C-003; FR-025: 'beyond these three
values, nothing persists')" — **NEW:** the record holds `skin`, `layout` and
the `recent` **path list**, and still **no document content, no geometry, no
window state** (FR-030: paths "and nothing else … no document content, no file
bytes"; the five-kind sentence FR-025 now carries is quoted in DS-028), while
the page's storage is `zoom` + `positions`. FR-025's "one stored record … keys
for skin, zoom and layout" lands as *the record* (shell, now three keys) plus
*the webview's own storage* (zoom, and since O36 positions) — the split is
forced by the fs boundary (C3 owns the filesystem; the frontend cannot read
it, the shell cannot read `localStorage` short of eval), and requirements
leaves the location to this stage ("WHERE the values live is design's
decision").

**Startup ordering — verified against the local registry, not recalled
(AC2's pre-first-paint question).**
1. **Windows first, then setup:** tauri `app.rs:2688-2697` —
   `for window_config in … { WebviewWindowBuilder::from_config(…)?.build()?; }`
   runs *before* `if let Some(setup) = app.setup.take() { (setup)(app) … }`,
   and the whole `setup()` is called from the event loop's `Ready` arm
   (`app.rs:1443`), i.e. **before any further event is dispatched** — no frame
   can paint while setup is still running.
2. **The webview exists when setup runs:** wry's Windows build blocks on
   `webview2_com::wait_with_pump(rx)?` for both the environment and the
   controller (`webview2/mod.rs:412,470`) and issues `Navigate` at `:641`, so
   `Window::set_theme` is callable the moment setup starts.
3. **What setup does, in order:** `view_settings()` reads the record
   (absent/unreadable/corrupt ⇒ launch defaults + a log line, never an error
   surface) → the menu is built **with both mark sets from it** (three skins +
   Infinite/DIN A4-Portrait/DIN A4-Landscape) → the stored pin is applied via `set_theme`. Marks are
   therefore correct before the event loop can paint or dispatch: **the menu
   reads true before the owner can look**, by construction.
4. **`set_theme` needs no subscription — it is state, not a replayed event.**
   wry calls `SetPreferredColorScheme(COREWEBVIEW2_PREFERRED_COLOR_SCHEME_{DARK,LIGHT,AUTO})`
   on the webview's **profile** — `webview.cast::<ICoreWebView2_13>()?`
   `.Profile()?` (`webview2/mod.rs:2053-2066`) — whose own doc says it
   "affects things like `prefers-color-scheme`" (`wry lib.rs:1816`): the
   document's **first** media-query evaluation reads whatever the property is
   at that moment. Contrast Tauri's event channel — *not* replayed to late
   listeners, the T-016/T-017 measured race (page load +717 ms vs `listen`
   +718-720 ms) — a property has no listener to miss. Timing margin: T-016's
   +717 ms load vs a setup closure that finishes within the first milliseconds.
   The residual window (property set between the page's first evaluation and
   the module's listener attach) is closed **structurally**, not by timing:
   the surface attaches the change listener **before** its initial derivation
   (W9 step 2's ordering rule — the shipped module currently derives at
   `applySkin(deriveSkin())` and attaches seven lines later), so a pin before
   the attach is read by the derivation and a pin after it fires the listener:
   no interleaving leaves the first paint unpinned.
5. **Zoom** is read from `localStorage` at module load — content can only ever
   arrive via a `render`, so every observable paint carries the stored zoom.
6. **Layout** rides the first `render` and is applied in the same `present`
   step; on an empty launch there is no content for layout to shape (the
   attribute flip is invisible), and the first document's paint is already
   DIN A4.

**Restore and live flows (per setting, complete).** *Skin:* stored pin →
`set_theme` at setup → media query → O8's shipped change listener (W9);
live menu click → mark + `store_view_settings` + `set_theme` (W12 step 3).
*Layout:* stored value → menu marks at setup; first render applies
`view.layout`; live menu click → mark + `store_view_settings` + a view-only
`Render` (payload `None`) → attribute flip with the anchor rule (W15).
*Zoom:* `localStorage` read at module load → `zoomPercent` → applied; every
clamped step writes back (W14); **and since O23–O25 a View-menu zoom click
arrives as a view-only `Render` carrying `view.zoom` → the same step function
→ the same `localStorage` write** — one value, one writer, whatever the route
(DS-022; FR-025's "one zoom value"). *Quit writes nothing* — each change was
persisted at the moment it happened (no quit hook to miss).
*Failures:* record unreadable ⇒ defaults + log; record write fails ⇒ log,
the session keeps working with correct marks, the next launch falls back to
whatever was last written; `localStorage` unavailable ⇒ default scale + log.

**Crossing accounting, restated where it touches:** **five messages** (four
webview→shell, one shell→webview - five since AR-1's grant, T-039 *at that pass; seven since AR-3; **eight since AR-4**), **two-entry floor** (no capability - the
view-only render rides the event channel the other messages already ride),
**six commands**, **no eval**, **no dependency**, **mdcore untouched** (D2 —
`to_payload` still produces `RenderPayload`; the shell wraps it), **bridge's
one entry literal** (D5 — the whole `RenderView` goes to `present`; no second
export), **round-trip samples: all five messages** — webview→shell's four
accepts are untouched and `open_dialog` joins them (AR-1's grant, T-039); shell→webview's become **three on the new wire**
(`Some(document-form)`, `Some(unreadable-form)` — both `RenderPayload` arms,
the crate's lib.rs:156-159/:226-228 rule intact — and the `payload: None`
view-only form: **eight accepts** in total *as of DS-020 — DS-022's `zoom`
field takes the same row to nine, stated in the paragraph below*), and the reject side is
**re-shaped, not left alone**: the cross-channel sample re-cast to the new
wire (fails on direction), `BAD_DIAGNOSTIC_KIND` and the unknown-state sample
re-cut so each still fails for its *intended* fault, plus one new
`view.layout` reject — **five Node rejects / seven Rust closed-set asserts**
— with the crate's "six accepts … four out-of-contract payloads" count text
moving in the same implementation motion (its same-file shape texts, per the
review hand-off; the Verifiability round-trip row quotes the sample set).
**Since the O23–O25 round (DS-022's field, same accounting discipline):** the
message set is still **five** (four webview→shell, one shell→webview) and the
floor still two — only `ViewSettings` widened, so shell→webview's accepts grow
**three → four** (the three above, byte-identical because `skip_serializing_if`
keeps `zoom` off every state delivery, plus the zoom-carrying view-only form)
= **nine accepts** in total; the reject side grows **one** —
`{"render":{"payload":null,"view":{"layout":"infinite","zoom":"nonsense"}}}`
failing on the `zoom` vocabulary with `layout` valid — = **six Node rejects /
eight Rust closed-set asserts**, with the crate's count and canonical-payload
texts moving in the same implementation motion (same-file shape texts again).
**Since the O26/O27 delta (DS-023's widened `LayoutMode`, landing with that
field in ONE implementation motion — DS-023 (e)):** the message set is still
**five** and the floor still two — only the *layout value set* widened
(`Infinite | A4Portrait | A4Landscape`), so shell→webview's accepts grow
**four → five** (the landscape view-only form joins; the four above keep their
key set, the layout strings re-pinned once) = **ten accepts** in total; the
reject side grows **one more** — the legacy
`{"render":{"payload":null,"view":{"layout":"a4"}}}` failing on the layout
vocabulary — = **seven Node rejects / nine Rust closed-set asserts**, with
the same count and canonical-payload texts moving in that single motion.

## DS-021 — the fullscreen menu entry: mark-with-update vs plain action, decided PLAIN (O24 / FR-016, decided)

**The tension (requirements' own flag, quoted).** FR-016 gained a second route
— the View menu's fullscreen toggle — and flagged one question for this stage:
"should the menu entry carry a **check mark** for "fullscreen is on", or act
as a plain toggle without one? The shell can read the window's fullscreen
state when it builds the menu, but the *chord* route changes that state
without the menu being told, so a mark could go stale and make the menu lie
about the window — a mark would have to be updated on every route's change, a
plain action never can be wrong. Design decides mark-with-update versus plain
action, states how any mark would stay true under both routes, and that
decision is cited, not solved, here." The mechanism itself is already decided
upstream and is **not** re-opened here: shell-side `set_fullscreen`, "no
message crosses for it", the two-entry floor standing (FR-016; W10).

**What the shell can OBSERVE about a chord-driven fullscreen change — verified
in the local registry this round, not recalled:**

1. **There is no window-state event for fullscreen, on either layer.**
   Tauri 2.12.7's `WindowEvent` (`tauri-2.12.7/src/app.rs:111-170`) enumerates
   exactly `Resized`, `Moved`, `CloseRequested { api }`, `Destroyed`,
   `Focused(bool)`, `ScaleFactorChanged { … }`, `DragDrop(DragDropEvent)`,
   `ThemeChanged(Theme)` plus the `#[cfg(mobile)]` `Suspended` / `Resumed` —
   **no `FullscreenChanged`** (the `From<RuntimeWindowEvent>` match at
   `app.rs:172+` forwards the same list). The layer below, tao 0.37.3
   (`tao-0.37.3/src/event.rs:271-470`), adds input/lifecycle variants
   (`Started`, `Suspended`, `Resumed`, `Stopped`, `DroppedFile`,
   `HoveredFile`, `HoveredFileCancelled`, `ReceivedImeText`, `KeyboardInput`,
   `ModifiersChanged`, cursor/mouse/touch, `ScaleFactorChanged`,
   `ThemeChanged`, `DecorationsClick`) — again **no fullscreen variant**.
   T-015's enumeration therefore still holds: fullscreen state is *readable*,
   never *published*.
2. **Nothing tells the shell "the menu is opening" either.** muda 0.20.0's
   `MenuEvent` is `{ id: MenuId }` (`muda-0.20.0/src/menu_event.rs:13-15`),
   sent on **activation** (`platform_impl/windows/mod.rs:1129,1139`
   `MenuEvent::send(MenuEvent { id })`), and a registry search for an
   about-to-show / will-open hook returns nothing — so there is no "just in
   time" moment where a mark could be refreshed before the owner reads it.
3. **A getter exists — that is all.** `Window::is_fullscreen() ->
   crate::Result<bool>` (`tauri-2.12.7/src/window/mod.rs:1599`, the same
   authoritative state W10 step 2 already trusts, the counterpart of
   `set_fullscreen` at `:2216`; the `WebviewWindow` twin is
   `webview/webview_window.rs:1848` / `:2183`; tao's own `Window::fullscreen() ->
   Option<Fullscreen>`, `tao-0.37.3/src/window.rs:1080`). A getter answers
   when asked; it does not wake anyone.

**The options, judged against that evidence:**

| Option | Why it fails / holds |
|---|---|
| **Mark updated only at menu clicks** | **Fails by construction on FR-016's own oracle.** AC-031 drives menu-in → chord-out → chord-in → menu-out: after "chord out" a menu-click-only mark still reads *on* — the menu lies, exactly what requirements predicted ("a mark could go stale and make the menu lie"). No polling, no event: nothing corrects it. |
| **Mark fed by the frontend's chord result** (the bridge knows — it computed `!current`) | Costs a **webview→shell report**: a message beyond the closed set (a sixth since AR-1's grant, T-039) — against FR-016's own words for this route: "**no message crosses for it** … this route adds no crossing and no capability". Rejected on the requirement, not on taste. |
| **Poll on a timer** (`is_fullscreen` every N ms to refresh one menu item) | A **new number** (the interval) and a background loop whose only product is chrome truth — the scope guard ("no new numbers") and Q-006 discipline rule it out; a tick would also be the only timer in the app. |
| **Re-read on `Resized`** (piggy-back: a fullscreen transition resizes, so poll in the window-event arm) | An *inference chain*: correctness now depends on every enter/exit fullscreen producing a resize **on all three OSes** — platform behavior [known], unverified on FR-008's matrix — plus on the internal state already being updated when the resize lands. It is the same "mirrored state that can only drift" pattern W10 step 2 rejected for a local boolean; here it would drift precisely where a platform does not cooperate, and the mark would lie *silently*. Not taken. **Amended by DS-026 (T-053):** what is rejected *here* is a **mark fed by a piggy-back** — the row's own subject, a *state* the menu displays. DS-026 takes the same two events for a different object: a stateless **action** (`hide_menu`/`show_menu`) that stores nothing, so the drift half of this objection cannot bite, and the inference half (the unguaranteed resize) is not assumed away but **disclosed and narrowed** — `Moved` joins `Resized`, and the corner is probed by the owner-run step. The mark rejection stands untouched. |
| **App-side hook on the chord's path** (the chord's write runs Tauri's own capability-gated `core:window\|set_fullscreen`, so the shell executes it — could app code see it?) | The core command is Tauri's, not ours: no application hook exists on it, and replacing it with an app command would grow the command set (six stays six) or the capability (the floor pin, DS-002) — two rejections to buy a checkbox. |

**Decision: the menu entry is a plain `MenuItem` — an action, NO check mark.**
The handler performs the same read-then-toggle the chord performs, shell-side:
`let current = window.is_fullscreen()?; window.set_fullscreen(!current)?` —
the getter is authoritative state (W10 step 2's own argument, now applied on
the second route), so the *action* cannot desync, and the *label* cannot lie
because there is no state in it to lie about. Both entry points are therefore
coherent under FR-016's single either-or trigger: the chord (bridge reads
`isFullscreen()` → capability-gated `setFullscreen(!current)`, W10 steps 2–3)
and the menu (shell reads `is_fullscreen()` → `set_fullscreen(!current)`)
each consult the authoritative getter immediately before writing, each toggles
the same window state in both directions, and neither carries a mirrored
boolean. Mark-vs-action is decided *plain action* with the reason recorded:
**the observation surface for a chord-driven change does not exist** (points
1–2), and every way to synthesize it costs something this round may not spend
(a crossing, a new number, an unverified platform inference, a command or
capability).

**Costs and side effects, stated:** no message, no capability, no mark, no
store (fullscreen stays transient window state — FR-025's fence, W10 step 8),
no new number, six commands stay six. What a mark would have added is the
*state* read — and fullscreen vs windowed is visible in the window itself,
while the entry's **label carries its chord as text** (`Full Screen\tF11`,
FR-017's label rule, macOS arm `Ctrl+Cmd+F`; label text, no declared
accelerator — T-023), so discoverability and the shortcut are both on the
entry without a checkbox. **Escalation path, recorded (not taken):** should the
owner ever want a true mark, the price is one of (i) a window-state event
upstream does not ship (tao/tauri would have to add `FullscreenChanged`),
(ii) a frontend report — an architecture-amendment-shaped sixth message, or
(iii) polling — a new number; that is a requirements-round ask, never a silent
choice at implementation time.

**Amended by DS-026 (T-053) → the MENU BAR, not the mark.** This decision
said the shell "has no way to learn about a chord-driven fullscreen change"
— true *at the toggle moment*, and still true: nothing tells the shell that
F11 was pressed. What T-053 adds is the shell learning it **after the fact
from two existing window events** (`Resized` + `Moved`) and acting on it
without keeping anything: DS-026's sync re-reads `is_fullscreen()` and
`is_menu_visible()` and applies the delta. None of this section's rejections
moves — no message (the set stays five), no timer, no capability, no store —
and the mark is still a lie waiting to happen, which is why the entry stays
an unmarked `MenuItem`. What changes is only that the **menu bar's
visibility** now follows the window state instead of following nobody.

**Traces:** the decision + the entry's plain form ⇒ W10 step 7 (with step 8's
no-growth accounting) and W12 step
3c; the observability evidence ⇒ this section (registry quotes); the oracle
⇒ **AC-031**, whose owner-run step asks in so many words "note whether design
gave the entry a mark or made it a plain action (FR-016's flagged question)
and whether the mark — if any — stayed true after a chord-driven change" —
the honest answer is *plain action, no mark exists to go stale* — with
AC-021's chord legs untouched.

## DS-022 — the zoom menu reach: `ViewSettings.zoom` as a one-shot step; W14's decline RE-EXAMINED and LIFTED (O25 / FR-018, decided)

**The flag, quoted.** FR-018 exercises the option this design once declined
("Design may also offer zoom in the View menu, riding FR-017's single menu
mechanism decision") and requires the decline's *reason* to be re-examined
rather than inherited: "the decline's reason was that a menu-driven zoom needs
a shell→view signal the surfaces lack ('the theme surface carries a color
scheme, not a scale'; 'DS-020's view field carries only what the shell owns
(`layout`), while zoom's steps happen page-side') — and DS-020's view-carrying
render has since **shipped** (T-037 built the layout entries on it), so that
'shell-owned, no channel' basis must be **re-examined rather than inherited**:
… whether the decline's reason still holds against it is design's judgment to
make, not this document's." The owner has also asked twice — O25 "also, where
is the zoom?" and the confirmation on T-001 "also, for zoom, of course zoom in
and zoom out." — so a *re-decline* would have been the exceptional verdict,
one that must be surfaced to the owner rather than absorbed. **The verdict here
is: LIFTED.**

### (a) The two reasons, quoted verbatim, then judged against DS-020-shipped reality

**Reason 1 — DS-017 (and W14 step 6's first clause), quoted verbatim:**
"FR-018 *may* offer one riding FR-017's mechanism — declined with reason: the
theme surface carries a color scheme, not a scale; a menu-driven zoom needs a
shell→view signal these surfaces lack, i.e. exactly the fifth message DS-014
refuses absent an architecture amendment (a fifth at that pass, a sixth since
AR-1's grant, T-039). The required chords stand without it."
*Verdict: still TRUE, no longer dispositive.* The registry chain this document
quotes for `Window::set_theme` (DS-014's table) carries `Theme` and nothing
else — a scale cannot ride it, and nothing here claims otherwise. But the
reason only ever ruled out **one** surface, and DS-020 has since built a
second: the `render` message's `view` field shipped at T-037 with the layout
entries, and every paint already carries it. A reason that says "surface A
cannot carry a scale" cannot decline a route riding surface B.

**Reason 2 — W14 step 6, quoted verbatim:** "… and DS-020's view field carries
only what the **shell** owns (`layout`), while zoom's steps happen page-side: a
menu-driven zoom
would need a webview→shell report *and* a shell→view push, i.e. exactly the
count growth DS-014 refuses without an architecture amendment, paid twice."
*Verdict: the FACT stands, the CONCLUSION is superseded.* Splitting it honestly:

- *"the view field carries only what the shell owns (`layout`)"* — a
  **description of the shape T-037 shipped**, not a rule design is bound by:
  architecture delegates exactly this axis — "the precise type and serde
  spelling is design's" (architecture.md:175) — and DS-020's own candidate
  table settles the counting rule: "**The closed set counts variants, not
  fields**." One field more on the same struct costs no variant, no capability
  and no amendment.
- *"zoom's steps happen page-side"* — **TRUE, and it *shapes* the field
  instead of killing the route.** Because the scale lives in the page
  (`localStorage`, the chords, `stepZoom`) and is never reported shell-side,
  the shell can never know an *absolute* level to send — so the field must
  carry the **step the user asked for** (`in | out | reset`), never a percent.
  Under that shape the reason's conclusion ("a webview→shell report *and* a
  shell→view push … paid twice") does not follow: **no report is needed** (the
  shell has nothing to compute from and stores nothing) and the **push reuses
  the existing variant**. "Paid twice" was true only of the absolute-level
  reading — which is in fact unattainable inside the closed set for the very
  reasons this reason gives: the shell cannot read `localStorage` (DS-002: no
  frontend `fs:*`; the shell's only route into the webview is the counted
  channel, `Webview::eval` banned) and a report would be the count growth it
  itself refuses.

### (b) The mechanism, and why it is forced rather than chosen

1. **Candidate set, closed by AC-032 itself:** FR-018's headless leg asserts
   "whichever reach mechanism design picks from FR-018's cited candidates —
   that it **stays inside the closed message set**". That puts **(b)** (a
   sixth message — an architecture amendment, "architecture's call and not
   design's") and **(c)** (the plugin Channel — "shell→webview delivery of
   app data **outside the closed event channel**", DS-014's quote) *outside
   the allowed answer set*, leaving **(a), the `view` payload extension** —
   which requirements itself names "the established candidate".
2. **Inside (a), the field's content is forced too:** an absolute level needs
   the shell to know the level (rejected above), so the field carries the
   **step**. *Stated openly as a delta against requirements' own wording* —
   FR-018 sketches (a) as the view field "extended to carry the **zoom
   level** as well"; design puts a **step** in that field instead of a level,
   for the reason this section just gave (a level would need the report the
   closed set and FR-016's crossing rule forbid). Read this way the
   requirement's phrase names the *route* — the `view` field — not the unit,
   and what the requirement's oracle can observe is untouched: the menu step
   equals the chord step, the clamp holds, reset is exact, and one value
   persists.
3. **Execution, exactly symmetric with the chords:** the view-only update
   (`payload: None`) arrives as `view: { layout: <record>, zoom: In|Out|Reset }`
   and the surface runs the functions the chords already run — `In` ⇒
   `stepZoom(+1)`, `Out` ⇒ `stepZoom(-1)`, `Reset` ⇒ `resetZoom()`
   (`render-surface.ts:961` / `:976`) — so FR-018's oracle ("the same measured
   step the chord produces", "exactly as Ctrl+0 does", "the clamp holds on the
   menu route too") is satisfied **by construction**: one implementation, two
   triggers. `layout` is delivered unchanged on that message and compared
   (not re-applied), so a zoom delivery reflows the scale and nothing else —
   no attribute write, no anchor re-scroll, no `present`.

**The asymmetry the design had to confront (stated, not waved through):**
layout is applied where it lands — the shell stamps an attribute the page
sets; zoom needs the frontend's **apply + persist** step. Does a one-shot
action inside `view` fit DS-020's shape? DS-020's shape is "*the shell stamps
`view`, the surface applies it*" — and application was **always** the page's
job (the shell never touches the DOM), so the apply half fits unchanged; what
widens is that `view` now carries **two kinds of thing**, and the extension is
drawn here with three invariants that keep it honest:

- **(i) one-shot, never replayed.** `zoom` is written only by the menu-click
  emission and never copied into a later document render — the field is
  `Option` + `skip_serializing_if`, so a state delivery is byte-identical to
  T-037's wire and a stale step cannot be re-applied by a re-render or a
  file-watch refresh (W4's re-render carries `zoom: None`, always).
- **(ii) one writer, one store — unchanged.** The page owns the scale and its
  `localStorage` write (`persistZoom` fires inside the very functions the
  instruction calls, so FR-025's persistence follows for free — "the menu
  writes that same single value" lands as *the page writing it through the
  menu's instruction*). The shell gains **no** zoom state: `StoredSettings`
  keeps `skin` + `layout`, there is no mark, no report, no third key.
- **(iii) layout stays settled state.** The first field keeps its meaning
  (replayed on every delivery, single writer shell-side) — the two fields do
  not trade places.

**Sample and count consequences (counted like T-037/AR-1 did):**

| Axis | Before (AR-1 / DS-020 as shipped) | After this round |
|---|---|---|
| Variants | **five** (four webview→shell, one shell→webview) | **five** — unchanged; the crate's "no sixth message exists" claim untouched |
| `ViewSettings` | `{ layout: LayoutMode }` | `{ layout, zoom: Option<ZoomCommand> }`, `ZoomCommand = In \| Out \| Reset`, wire `"in" \| "out" \| "reset"` (snake_case), `#[serde(default, skip_serializing_if = "Option::is_none")]` |
| Round-trip accepts | **8** (`ACCEPT_SAMPLES: [(&str, &str); 8]`) | **9** for this field alone — **10 at the combined endpoint (DS-023 (e))** — + `{"render":{"payload":null,"view":{"layout":"a4_portrait","zoom":"in"}}}` (the `layout` string re-pinned once by the same motion, plus DS-023's landscape view-only accept); the two `payload: Some` accepts stay **byte-identical** (absent field ⇒ skipped ⇒ same bytes), the view-only form's only change is that one re-pinned string |
| Node rejects | **5** | **6** — + `{"render":{"payload":null,"view":{"layout":"infinite","zoom":"nonsense"}}}` (layout valid ⇒ fails on `zoom` only) |
| Rust closed-set asserts | **7** | **8** — the same new constant asserted Rust-side |
| Mirror | `checkViewSettings`: `exactKeys(value, ["layout"])` | accepts exactly `["layout"]` or `["layout","zoom"]` with `zoom` on the three-string vocabulary; any other key set or string fails closed, as today |
| Permissiveness note | Rust `Option` accepts an omitted `payload`; "the two sides agree on every sample that actually crosses" (`RenderView` doc) | same discipline: Rust `Option` also accepts an omitted/`null` `zoom`, the mirror fails closed on anything but the two key sets, and **the shell never writes `zoom: null`** — samples are the contract |
| Same-file texts moving in the implementation motion (same-file shape texts per the review hand-off, NOT an architecture question) | — | the crate doc's `ViewSettings { layout: LayoutMode }` line + canonical-payload list + "eight accepts … five Node rejects / seven Rust closed-set asserts" comments; the `ViewSettings` doc sentence "**Zoom is deliberately not here (DS-020)**"; `messages.ts`'s `ViewSettings` comment — plus **AR-2** widened to "+ the view-state carry/apply (FR-024/FR-018)" (still a wording note, no decision) |
| Floor / commands / eval / dependency / network / storage | two entries / six / none / none / none / record + `zoom` key | **all unchanged** — the `zoom` key already exists (T-038), the record keeps two keys |

**O26 compatibility — RESOLVED by DS-023 (the O26/O27 delta round, T-044);
the "whichever lands second" order this block left open is DECIDED as
*neither*: one implementation round lands both widenings in one motion.**
`LayoutMode`'s value set widens (`Infinite | A4Portrait | A4Landscape`, wire
`"infinite" | "a4_portrait" | "a4_landscape"`) *together with* this field —
the two widenings compose on the same struct (two keys, two vocabularies, one
variant) and the samples are re-pinned **once**, straight past this table's
"After" column to DS-023's combined endpoint: **ten accepts / seven Node
rejects / nine Rust closed-set asserts** (one landscape accept and the legacy
`"a4"` wire reject on top of this round's +1/+1) — five variants throughout.
The table above stays as what the `zoom` field alone adds; DS-023 (e) holds
the endpoint and the one-motion rule the implementation follows.

### (c) The menu entries: plain actions, no marks (and why that is not a shortcut)

- **Shape:** three plain `MenuItem`s in FR-017's second submenu —
  `Zoom In`, `Zoom Out`, `Reset` — labels carrying their chords as text per
  FR-017's label rule (`Zoom In\tCtrl++`, `Zoom Out\tCtrl+-`,
  `Reset\tCtrl+0`; label text, **no declared accelerator** — T-023's measured
  rule; the frontend chords remain the keyboard route).
- **No check marks, for three independent reasons:** (i) the value space is
  26 steps (50 %–300 % in 10 % steps — DS-017's numbers), so "a check item
  per step does not fit" (requirements' own judgment); (ii) *any* mark — even a
  single "not default" flag — would have to follow **chord-driven** changes,
  and nothing publishes the scale to the shell (the same observability wall
  DS-021 documents for fullscreen, here absolute: the page never reports);
  (iii) `Reset` is an action, not a state, and marking an action lies the
  moment it has been performed. Plain actions can never be wrong — FR-016's
  flag logic applies verbatim, which is why FR-018 cross-references it.
- **Persistence interaction (FR-025), stated:** there is **one zoom value**
  whatever sets it. The menu route introduces no second store, no mirror and
  no shell-side copy: the instruction's handler runs the same
  `applyZoom()`-then-`persistZoom()` motion the chord's step runs, so a menu-set
  zoom persists across relaunch exactly as a chord-set one, and a relaunch
  restores the scale before content exists (DS-020 startup step 5, unchanged).
  FR-025's "the View menu's marks are rebuilt to agree with them" covers skin
  and layout — zoom has no mark to rebuild by this decision, and the restored
  scale is observed directly (AC-030's zoom leg, AC-032's relaunch leg).
- **Clamp and reset come for free:** `stepZoom`/`resetZoom` already clamp and
  reset exactly; the menu route adds no second clamping rule to get wrong.

**What this decision does NOT change:** DS-017's mechanism (CSS `zoom` on
`#mv-document`), its numbers, its clamp and exact reset; the chords as the
keyboard route; `localStorage` ownership; the record's keys; the capability
floor; the six commands; the five-message set; no eval, no dependency, no new
number (a keydown and a menu click re-arm no envelope — NFR-PERF-001/002's
triggers untouched).

**Traces:** the re-examination + mechanism + entry shape ⇒ W14 step 6 (rewritten) and
W12 step 3d; the ownership/store invariants ⇒ DS-020's table and W17; the
sample arithmetic ⇒ C4 and the *Verifiability* round-trip row; the oracle ⇒
**AC-032** (added to W14's oracle row) alongside AC-023's chord legs, which
stay as written, and **AC-030** for the relaunch leg — the headless half of
AC-032 (entries declared; reach "stays inside the closed message set") is the
source pin + the round-trip accepts/rejects above.

## DS-023 — O26's rendering mechanics: three modes over one attribute, the window-width base rule, the widened `LayoutMode`, and the AC-024 baseline (O26 / FR-019 / FR-017's enumeration / AC-024, decided)

**The pickup, stated once.** W15's supersession block, C4's comment, DS-022's
compatibility flag and the About block all named the same three mechanics as
"the follow-up touch": (i) three modes — the per-orientation sheet geometry;
(ii) "infinite uses the size of the window" — the base rule's cap leaves, a
*deliberate* default-render change whose oracle basis restates with it;
(iii) `LayoutMode`'s widened vocabulary — wire strings, stored value, mirrors,
samples. This section decides all three; nothing here re-derives FR-019,
FR-017's enumeration or requirements' oracle flip (all committed at 30461b5).

### (a) The geometry: SEPARATE `data-layout` values, one parameterized body

- **Selector strategy — judged: separate values on the ONE attribute, with
  the two figures parameterized by CSS custom properties.** Two value
  selectors set the variables, one shared rule consumes them:

  ```css
  #mv-document[data-layout="a4_portrait"]  { --mv-sheet-width: 210mm; --mv-band-pitch: 297mm; }
  #mv-document[data-layout="a4_landscape"] { --mv-sheet-width: 297mm; --mv-band-pitch: 210mm; }
  #mv-document[data-layout] {
    width: var(--mv-sheet-width);
    background-image: repeating-linear-gradient(
      to bottom,
      transparent 0,
      transparent calc(var(--mv-band-pitch) - 1px),
      var(--mv-border) calc(var(--mv-band-pitch) - 1px),
      var(--mv-border) var(--mv-band-pitch)
    );
  }
  ```

  The stylesheet body is written **once** (`[data-layout]` — any non-default
  value), the figures of record live in exactly two places each, and the
  print neutralization widens identically: `#mv-document[data-layout] { width:
  auto; background-image: none; }` covers both values in one rule
  (state.rs's print unit selector follows — its `[data-layout="a4"]` pin is
  re-cut to the shared selector so the unit keeps pinning what W16 step 5
  promises).
  **O29/O30 supersession of this fenced block's band layer (DS-025):** the
  *selector strategy stands* — two value selectors, one shared `[data-layout]`
  rule, figures defined once each — and so do the WIDTH figures
  (`--mv-sheet-width`: 210 mm / 297 mm) and the wire/attribute spelling
  below; what leaves is the band: `--mv-band-pitch` and its
  `repeating-linear-gradient` are superseded by real page containers, and its
  two numbers return as the sheet's own second dimension — FR-019's "real DIN
  A4 sheets (210 × 297 mm)" — spelled `--mv-sheet-height` (portrait
  210 mm × 297 mm, landscape 297 mm × 210 mm; the same figures, box geometry
  instead of a repeat pitch, so "the band-pitch figures leave with the bands"
  holds: a *pitch* has no referent once content ends at the page end). The
  print neutralization sentence in this bullet (`width: auto;
  background-image: none`) is superseded with it — the shared rule keeps its
  width in print and there is no image left to neutralize (W16 step 5's new
  text, DS-025's same-model route).
- **The wire/attribute spelling — one vocabulary end to end:**
  `LayoutMode = Infinite | A4Portrait | A4Landscape`, wire
  `"infinite" | "a4_portrait" | "a4_landscape"` — spelled with an **explicit
  `#[serde(rename = …)` per variant**, so the wire is this design's literal
  pin rather than a derived-spelling question, and pinned byte-exactly by the
  samples on both mirrors regardless. The attribute reuses the wire string
  **verbatim**: infinite ⇒ attribute absent (today's default, untouched —
  DS-016's rule and AC-024's "no wrapper" leg), otherwise
  `data-layout="<wire string>"`. The page's `applyLayout` therefore needs no
  mapping table (one vocabulary, one place to drift), and the menu ids/labels
  follow requirements' names: `layout-infinite` / `layout-a4-portrait` /
  `layout-a4-landscape`, `Infinite` / `DIN A4 Portrait` / `DIN A4 Landscape`.
- **The rejected shapes, with reasons (the ticket's judge-and-state):**
  a parameterized enum `A4 { dir: Orientation }` would put a nested JSON
  object on a wire that today carries two flat enum strings — serde
  internally-tagged cost, mirror branching cost and a round-trip shape nobody
  consumes, for a vocabulary two strings express exactly; a second attribute
  (`data-orientation="landscape"` beside `data-layout="a4"`) would split ONE
  state across two sources the shell must keep in step — the split-brain
  shape DS-020's single-writer rule exists to prevent; and keeping a bare
  `a4` value + orientation flag is the ambiguity O26 itself removes (two A4s
  exist now — an unqualified `"a4"` on the wire or in the record can no longer
  say which one it means). Separate values on one attribute is the shape the
  selector, the wire, the record and the menu can all share.

### (b) The window-width base rule, the narrow-window nuance, and the AC-024 baseline capture

- **The rule:** the base `#mv-document` rule loses `max-width: 60rem`
  (`margin: 0 auto` and the padding stay) — the content column now spans the
  window, O26's words: "infinite uses the size of the window" (FR-019 quotes
  the cap *and* the requirement read the committed line before restating —
  `frontend/index.html:106-110` at 30461b5). The default rendering **changes
  on purpose** wherever the content area exceeded 60rem (960 px at the 16 px
  root); **narrower windows look as they did** — below the old cap the two
  rules coincide, which is FR-019's own nuance and this design's stated one.
  No wrapper, no sheet element, no `width:` enters the default styles:
  AC-024's static leg now asserts the **absence of a cap** (a command-4
  source-pin unit over `index.html`, the same file-reading family as
  state.rs's print pins — there is **no** unit pinning the old cap today
  (grep over `*.{rs,mjs,ts}`: zero `60rem` hits), so the removal breaks no
  existing pin). Print's own `max-width: none` becomes redundant and is kept
  anyway (defensive against any future cap, free of charge).
- **The AC-024 baseline-capture mechanism — what / when / where / how.**
  - **Observable (judged):** a checked-in **manifest + screenshot** pair —
    `fixtures/baseline/default-render.json` + `fixtures/baseline/default-render.png`.
    The manifest records **raw observables, not derived verdicts**: the pinned
    viewport (1280 × 800 — deliberately **wider than the old 960 px cap**, or
    the anchor could not tell the window-width default from the retired cap),
    the `data-layout` state (absent), the computed `max-width` of
    `#mv-document` (`"none"`), its measured width at that viewport, the band
    probe (`background-image: none`), the fixture's own sha256
    (`fixtures/basic.md` — the generator is seeded, so this hash moves only
    when the fixture shape moves: a *deliberate* re-capture), the screenshot's
    sha256, the app version and the capture date.
  - **A fixture render hash ALONE was judged insufficient — stated, not
    waved:** mdcore's payload is mode-independent by DS-016 (same input ⇒
    same payload in every mode), so no payload hash can observe the O26
    default *at all* — the cap lived in CSS, and CSS is observable only in
    geometry and pixels. Content-order coverage rides mdcore's existing
    fixture units plus the screenshot (order and styling recorded in one
    image), which is why the anchor is the pair, not the hash.
  - **Captured when:** at the O26 implementation round's delta acceptance —
    requirements fix the moment verbatim: "From the first build that ships
    the window-width default, THAT render is the baseline later features must
    not move." An earlier capture would anchor the retired cap, so nothing
    captures it before then.
  - **Recorded where:** `fixtures/baseline/…`, **committed** — the golden
    reference is repository data unlike the regenerable fixtures around it,
    so implementation adds the one `.gitignore` exception
    (`!/fixtures/baseline/` beside the existing `!fixtures/.gitkeep`; the
    `/fixtures/*` ignore line itself stays).
  - **How (headless — the lane this repo already runs):**
    `tools/capture-baseline.mjs` follows the `measure-*.mjs` pattern: release
    exe launched with `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=
    --remote-debugging-port=<port>`, CDP attach, the viewport pinned via
    `Emulation.setDeviceMetricsOverride`, the probe read from the page after
    the existing settle polling (measure-perf's fully-rendered wait), the
    screenshot via CDP. **`--check`** re-captures and compares field by field
    — any manifest difference is reported as the regression, with the diff.
    **On an ABSENT baseline `--check` is an ERROR (exit 2), never a silent
    first capture:** a check that quietly created the very reference it is
    about to judge would pass by construction, so the missing reference fails
    with its remedy named (run the FIRST CAPTURE and commit the pair), and
    only the flag-less mode writes the pair — which itself refuses to
    overwrite an existing baseline without an explicit `--force`. A baseline
    therefore moves only deliberately, exactly like the fixture sha it
    carries. The screenshot hash is asserted **only** in `--reference` mode
    (the capture machine — fonts and webview rasterization differ per
    machine, exactly like the perf envelopes' reference-machine constraint)
    and is otherwise **recorded as skipped, never as a pass** (measure-window's
    own rule, quoted: "recorded as not-confirmed - never as a pass").
    **The tension between the field diff and that screenshot sha, made
    explicit:** they answer two different questions, so they are not two
    votes on one. The diff covers the OBSERVED fields — viewport, the
    `data-layout` state, the computed `max-width`, the measured width, the
    band probe and the fixture's sha — which are portable, so `--check` can
    fail a regression on any machine; the screenshot sha is a pixel fact
    about ONE machine, so folding it into the default diff would fail
    `--check` for reasons that are no feature's doing, and it stays a
    `--reference`-only assertion reported as skipped elsewhere. The two
    provenance fields (`appVersion`, `capturedAt`) are kept out of the diff
    for the same reason: recorded for the record, compared by neither mode.
    The report prints what is compared, what is skipped and what is merely
    recorded — the skipped screenshot never reads as a pass, and nothing is
    ignored in silence. It is a
    **test-stage tool, not a gate command** — system.md's six-command gate
    stays six; the gate's piece of AC-024 is the command-4 source pin above.

### (c) `LayoutMode` widened — the move spelled end to end (every site, T-037-style)

One coordinated change, seven site clusters, all in ONE implementation motion
(the coordination ruling is (e)):

| # | Site (file) | The move |
|---|---|---|
| 1 | `ipc-contract/src/lib.rs` — the enum + header docs | `LayoutMode` → `Infinite / A4Portrait / A4Landscape` with explicit renames; the doc header's wire lines (the `ViewSettings { layout }` note, the vocabulary line, the canonical payload list `"infinite" \| "a4"` → three strings) move with it — same-file shape texts, not an architecture hand-off |
| 2 | `ipc-contract/src/lib.rs` — samples, rejects, count texts | `RENDER_VIEW_ONLY` re-pinned `"a4"` → `"a4_portrait"`; NEW accept `{"render":{"payload":null,"view":{"layout":"a4_landscape"}}}` (every value crosses byte-exactly once — the crate's "both arms spent by nothing" discipline applied to a flat enum); NEW reject the legacy `{"render":{"payload":null,"view":{"layout":"a4"}}}` (off the WIRE vocabulary on both mirrors — the existing `BAD_LAYOUT` `"nonsense"` literal stays, its vocabulary comment moves `infinite`/`a4` → three); the count-text comments re-counted once to **10 accepts / 7 Node rejects / 9 Rust closed-set asserts** together with DS-022's zoom accept/reject/assert in the same commit |
| 3 | `frontend/contract/messages.ts` | `LayoutMode` union → the three strings; `checkViewSettings`'s vocabulary check → three; the envelope/type comments (`infinite`/`a4` → three) |
| 4 | `src-tauri/src/settings.rs` | `StoredSettings.layout`'s *type* is unchanged (the contract enum); the **read side** gains the legacy mapping (d); the round-trip unit iterates the three variants and pins the three written strings; the malformed fixtures keep their intended faults exactly as written — none of them fails *on the layout string* (skin is read first; verified against `parse_record`), so only a future layout-fault fixture would need re-cutting, off all FOUR record spellings (`infinite` / `a4_portrait` / `a4_landscape` / legacy `a4`); NEW unit pins the legacy read (d) |
| 5 | `src-tauri/src/main.rs` | `LAYOUTS` → three; `layout_id` → `layout-infinite`/`layout-a4-portrait`/`layout-a4-landscape`; `layout_label` → `Infinite`/`DIN A4 Portrait`/`DIN A4 Landscape`; `LayoutMarks` gains its third check (build/item/apply go three-way) and the menu wiring lists it; dispatch tests gain the two new ids as `Some(..)` **and the old `menu_action("layout-a4")` flips to `None`** (a stale id may never dispatch — pinned beside the pre-existing `layout-landscape` → `None`); the launch-mark assert covers the third variant. (Help → About's menu build and `about` id are DS-024's, same file, same motion) |
| 6 | `frontend/render-surface/render-surface.ts` | `applyLayout`: infinite ⇒ delete the attribute (default unchanged); otherwise `root.dataset.layout = mode` **verbatim** — the wire string is the attribute value; the comment's `"a4"` citation moves to the three-string vocabulary |
| 7 | `frontend/index.html` (+ `dist/` by rebuild, never by hand) | the A4 block becomes the two value-selectors + shared rule of (a); the base rule loses the cap (b); the print selector widens to `[data-layout]` |

`pipeline.rs` carries the type only (no string site — grep-verified); `deny.toml`,
`system.md`'s NFR rows and architecture.md touch nothing (no dependency, no
count, no boundary).

### (d) The old-record restore: legacy `"a4"` ⇒ A4Portrait, judged

Today's shipped records (T-037/T-038 onward) hold `"layout": "a4"` — written
when A4 named exactly ONE mode: the portrait-shaped sheets of T-028's CSS (a
210 mm column, 297 mm bands — the only A4 that ever existed, and the
orientation FR-019 quotes first). The restore maps that legacy string to
**`A4Portrait`**, in the record's **read side**: `settings.rs` reads the
`layout` value as its raw string and maps
`{ "infinite" | "a4_portrait" | "a4_landscape" }` plus legacy `"a4"` ⇒
`A4Portrait` (with this reason in a comment), anything else ⇒ the malformed
arm exactly as before. The two alternatives are rejected **on the record**:
falling to the malformed arm would silently downgrade the user's stored mode
to infinite — an accident, against this project's own "stated behavior,
never an accident" rule; a contract-level `#[serde(alias = "a4")]` would make
the WIRE enum accept a string the TypeScript mirror refuses — a permanent,
testable mirror drift on a protocol that has no past (shell and webview ship
together; **only the stored record has history**, so the record is where the
history lives). The write side always emits the new spelling, so the migration
completes on the next selection; `LAUNCH_DEFAULT` stays `LayoutMode::Infinite`
(absent record ⇒ infinite — FR-025) — a different case from legacy-present,
and both are pinned as separate units.

### (e) The repin order, DECIDED — one implementation round lands BOTH widenings

DS-022 left the order open ("whichever lands second re-pins the render
samples once"). **Ruling: neither lands second — DS-022's `zoom` field and
DS-023's layout vocabulary land in ONE motion**, on three
grounds that are all observable today: (1) both designs are committed before
any implementation exists (the tree at 6de9d24 has no `zoom` field and the
two-value enum — read from source this round); (2) they edit the SAME
constant blocks and the SAME functions (`ACCEPT_SAMPLES`, the reject list,
the count-text comments, `messages.ts`'s `checkViewSettings`,
`main.rs`'s menu build), so sequential rounds would churn and re-review that
block twice for one end state; (3) the endpoint is order-independent — both
orders arrive at exactly:

| Axis | Today (tree at 6de9d24) | DS-022's field alone (T-043's table) | After BOTH, one motion |
|---|---|---|---|
| Variants | five | five | **five — unchanged** (no message, ever) |
| Round-trip accepts | 8 | 9 | **10** (+ the zoom-carrying view-only, + the landscape view-only) |
| Node rejects | 5 | 6 | **7** (+ the zoom vocabulary, + the legacy `"a4"` wire reject) |
| Rust closed-set asserts | 7 | 8 | **9** (the two new constants asserted Rust-side) |

So the tree never holds 9/6/8: the first implementation round to touch
`ViewSettings`/`LayoutMode` commits the endpoint, and the second (if the
division yields two implementation tickets) must find the samples already
there and touch them **not at all**. Since the two tickets also share
`main.rs`'s menu build and `index.html`, **the coordinator should run them as
ONE implementation round** (one worker, one claim) — this design's explicit
instruction to implementation, so the samples move once. These numbers are
the ones C4, DS-020's accounting, DS-022's resolved note and the
*Verifiability* round-trip row quote.

**What DS-023 does NOT change:** the five-message set (the crate's "no sixth
message exists" claim untouched — a value set inside one field is not a
variant, the count rule T-037 already used); the two-entry capability floor
(main.rs:217's pin exact); six commands; no eval; no dependency in either
tree; network none; storage (the record keeps its two keys and ONE `layout`
value — the vocabulary widens, the key set does not; no migration runs at
startup — the mapping happens on read); mdcore and A-002 (the payload never
learns the mode); DS-016's anchor rule and one-copy rationale; DS-017's
zoom × mode compose; the print stylesheet's re-derivation (selector widened
as in (a)).

**Traces:** geometry + width + vocabulary ⇒ W15 steps 2/3 (rewritten) and
C4's enum block; the legacy restore ⇒ W17 step 1 + settings.rs's new unit;
the baseline ⇒ AC-024's headless legs (command-4 no-cap source pin in-gate;
the manifest re-capture at the test stages) and W15's oracle row; menu
spelling ⇒ W12 step 1's drawn entries (ids/labels pinned). Oracles:
**AC-024** (both orientation legs, the restated basis, the baseline
mechanism), **AC-029** (the three entries with their ids/labels), **AC-030**
(restore — the legacy unit is its headless companion).

## DS-024 — the About mechanism: shell-side message dialog over build-time credits (O27 / FR-026 / AC-033, decided)

**The route — picked on registry evidence: Help → About runs ENTIRELY
shell-side, on the already-installed dialog plugin's message dialog.**
FR-026's own favorite ("a menu entry handled shell-side … a native message
dialog carrying the credits text needs no crossing and no capability") is
confirmed against the local registry, not recalled:

- **The API exists and takes plain, arbitrarily long text:**
  `tauri-plugin-dialog-2.8.4/src/lib.rs:188` —
  `pub fn message(&self, message: impl Into<String>) -> MessageDialogBuilder<R>`;
  the builder carries `title` (`:298`), `buttons` (`:321`), `kind` (`:330`) and
  `show` (`:338`) / `blocking_show` (`:372`), with `kind: Info` and
  `buttons: Ok` as the defaults (`models.rs` `#[default]` on both) — exactly
  the shape About needs: a heading, a body, one OK. The shell already
  initializes this plugin (`tauri_plugin_dialog::init()`, main.rs:47) and
  already drives it from this very menu handler (`DialogExt`, main.rs:23;
  `open_file_dialog` at main.rs:590 — File→Open's shipped pattern).
- **The capacity/format finding — the decisive read:** the chain is plain
  text end to end, with no markup, no rich text and no truncation anywhere.
  Windows: the plugin enables rfd with `common-controls-v6` (its
  `Cargo.toml`: `features = ["common-controls-v6"]`) ⇒ `TaskDialogIndirect`
  with `pszContent` + `TDF_SIZE_TO_CONTENT`
  (`rfd-0.17.2/src/backend/win_cid/message_dialog.rs:134-139`) — a wrapped
  plain-text body sized to fit; Linux/GTK: `gtk_message_dialog_new` +
  `gtk_message_dialog_format_secondary_text` — the **plain-text** formatter,
  deliberately not the markup variant, so `<`, `>`, `&` in license strings
  render literally, with selectable labels
  (`gtk3/message_dialog.rs:85,94,112`); macOS: `NSAlert` `setMessageText` +
  `setInformativeText` (`macos/message_dialog.rs:69,71`) — plain text.
  Neither the plugin nor rfd performs any length check or truncation (a
  `String` all the way down — read both sources this round: none exists).
  Line breaks are the body's line breaks on all three backends [known: the
  three plain-text API shapes read here; the live rendering is AC-033's
  owner-run leg]. Buttons are the one fixed knob
  (`MessageDialogButtons`: Ok / OkCancel / YesNo / YesNoCancel ± custom
  labels — `models.rs:51-69`); there is no HTML, no link, no custom content
  region and no scroll region — and About needs none of them.
- **The verdict: it FITS — so this is the route.** FR-026's floor resolves
  to every *direct* manifest declaration (judged scope below): five npm
  `dependencies` + four npm `devDependencies`, and nine unique external
  crates across the four Cargo manifests (workspace path crates excepted;
  `serde_json` counted once) = **18 entries**, i.e. a two-line header plus
  three short sections ≈ **25 lines of `name version — license`** [estimate,
  counted from the manifests read this round] — comfortably inside a
  size-to-content dialog. The honest boundary is recorded with the verdict:
  if the owner later asks for the gate's *full* inventory (the whole resolved
  tree — dozens to hundreds of lines), a dialog with no scroll region is the
  wrong surface and the route must be re-questioned — that growth would be a
  requirements-permitted "showing more" pushing past this finding, not a
  defect in it. Today's floor is nowhere near the boundary.
- **How it is invoked:** the `about` id's arm (W12 step 3e → W18) calls
  `app.dialog().message(CREDITS).title("About MarkdownViewer").show(|_| {})`
  — **never `blocking_show` on the main thread** (the plugin's own doc,
  `lib.rs:165-170`: it "cannot be executed on the main thread as it will
  freeze your application"; `show` is the sanctioned form — it hops
  `run_on_main_thread` and blocks on a worker thread, `desktop.rs:215-256`).
  About needs no result, so the callback is a no-op.
- **The rejected alternative — a frontend About view — with the reason it is
  rejected:** rendering credits inside the webview needs a crossing inside
  the closed five (a sixth `ShellToWebview` variant — architecture's, per
  DS-014's table and this file's five-message rule) or a banned delivery
  (`Webview::eval`), plus whatever the view would then need to be a view;
  the plugin-Channel variant is DS-014's re-rejection verbatim (a shell→webview
  delivery outside the closed channel). The capacity finding above removes
  the only reason a frontend view might have earned that cost. The route is
  therefore decided **inside the zero-crossing set — no architecture-amendment
  request is written** (the architecture-question path is not taken; AR-1 and
  AR-2 stand untouched).

**The credits content — GENERATED from the locked tree, never handwritten.**
FR-026 makes consistency non-optional ("a license stated that contradicts the
tree fails this requirement") and delegates generated-vs-handwritten to this
stage. Handwritten is rejected: it drifts the moment any dependency moves,
and its consistency would be a claim to re-verify; generated-from-locks makes
consistency *structural* — the file cannot disagree with the trees that
produced it, and AC-033's pin becomes mechanically executable.

- **Source of truth:** the manifests declare *what*; the locks resolve
  *which version with which license*. Concretely — npm: `package.json`'s
  `dependencies` **and** `devDependencies` keys, versions/licenses from the
  resolved `package-lock.json` tree with the license field read from the
  installed package's `package.json` (the same read verify.mjs's inventory
  already performs — O27's distilling note lists the dev-side tooling among
  the credits' natural content); Cargo: every external crate named in the
  four manifests' `[dependencies]`, `[build-dependencies]` and
  `[dev-dependencies]` (workspace path crates excepted), resolved through
  `Cargo.lock`, licenses from **`cargo metadata --offline --locked
  --format-version 1`** (every package's `license` field; `--offline` keeps
  Q-003's no-network posture; cargo is a documented gate prerequisite).
  Covering every manifest section is the *safe* reading of FR-026's "declared
  for the application" — under either reading of "the dependency list" the
  floor holds ("never less" is the requirement's hard edge), and the gate's
  own inventory already treats the dev-side tree as ours to account for.
  License expressions are carried **verbatim** from the locks (an `OR`
  expression stays the whole expression — the gate's approval semantics live
  in the gate, not in the credits).
- **Generator:** `tools/gen-credits.mjs` — the C8 lane (Node stdlib only: no
  new npm dependency, no new crate; linted by command 5 like every other
  `tools/*.mjs`), deterministic output (fixed section order, entries sorted
  by name → byte-identical re-runs), writing **`src-tauri/credits.txt`**:
  a header (`MarkdownViewer <version> — a cross-platform Markdown viewer.`
  with the version from `src-tauri/tauri.conf.json`, then one line naming
  the file: third-party components and their licenses, from the locked tree)
  and the sections (`npm`, `npm dev`, `Cargo`) each entry
  `name version — license`.
- **Generation point — both halves, stated:** (1) `npm run build` chains the
  generator after the bundler (`"build": "node tools/build-frontend.mjs &&
  node tools/gen-credits.mjs"`) — i.e. every `tauri build`/`tauri dev`
  regenerates from the locks before the binary compiles (beforeBuildCommand's
  lane, so a build can never embed stale credits); (2) **gate command 6**
  verifies freshness: `tools/verify.mjs` regenerates in memory and compares
  with the committed file — stale or mismatched ⇒ a **COUNTED ERROR inside
  step 6**, beside the npm license inventory (the in-step precedent —
  **no seventh command**; system.md's step-6 description gains this check's
  mention at its next sync, **flagged verbatim here, `docs/system.md` not
  edited this round** — the same discipline DS-018's NFR-row hand-off used).
  The gate's report names the remedy (run the generator / `npm run build`).
- **Consumption:** the shell embeds the file with `include_str!` —
  compile-time data, not runtime state: no file read at launch, no path, no
  packaging resource, no fourth store (FR-025's set unchanged by that round —
three values then, five since O36;
  C-003's fence untouched — credits are dependencies' names and licenses,
  never a path and never document content).
- **Scope of the listing (judged):** every direct declaration as enumerated
  above — the floor under strict and lenient readings alike, ~25 lines, all
  of it true by construction. "Showing more" (the gate's whole-tree
  inventory) is available on the owner's word and is exactly what the
  capacity boundary at the top of this section marks as the route
  re-question.

**AC-033's pin shape (it follows this choice):**

1. **Gate 6 — freshness ⇒ coverage AND consistency by construction:** the
   regeneration compares the committed credits against what the manifests +
   locks produce *now*, so "names every direct dependency with its license,
   matching the locked tree" is executed, not re-asserted; staleness is the
   failure the check reports, by name.
2. **Command-4 source pins (the W12/config-pin method):** the menu source
   declares the `Help` submenu and its `About` entry; `menu_action("about")`
   ⇒ `Some(MenuAction::About)`; and the About arm contains the dialog call
   while containing **no crossing** (no `emit`, no channel write — the
   dispatch unit's "no path crosses / no variant is added" discipline
   extended to this arm by the same source-reading method).
3. **Owner-run (last stage):** open Help → About in the live application —
   the credits are visible, with a document open and with none (FR-026's and
   AC-033's own live wording).

**What DS-024 does NOT change:** no message variant (five stand — the About
arm crosses nothing at all), no capability entry (a shell-side Rust call;
main.rs:217's pin exact; DS-006's "the dialog stays in C3" rule extends to
its message sibling), no eval, six commands stay six (freshness rides inside
step 6), no dependency in either tree (the plugin is already direct — its
license already on the approved list, `deny.toml` untouched), storage
unchanged (compile-time embed), network none (every input is local: manifests,
locks, registry cache), mdcore untouched, and no new number (a menu click
re-arms no envelope).

## DS-025 — true pagination: the in-page splitter over the moved DOM, one page model feeding screen AND print (O29/O30 / FR-019's rewrite / FR-020's print-match clause / AC-034, decided)

**Decision: in an A4 mode the presented DOM is re-framed by a CUSTOM
SPLITTER — frontend code inside C5 (render-surface) that runs after
`present()`'s swap and after the first painted frame, MEASURES the presented
top-level blocks once per pass and MOVES them into fixed-height page
containers (`.mv-page`) — with THE SAME PAGE MODEL feeding screen *and*
print: the boxes drawn on screen are the boxes that print. Option (a), a
paged.js-class library, is verified at gates 1–2 and DECLINED at gate 3;
option (c), CSS-only, is not chased — requirements already declared it
impossible; infinite mode runs none of it.**

### The mechanism space under the three gates (the options are requirements'; the choice is this stage's)

**(c) CSS-only — NOT CHOSEN, NOT RELITIGATED.** FR-019's own text is the
gate: "CSS-only — IMPOSSIBLE for true screen fragmentation, stated so design
does not chase it" — `break-*` and `@page` are paged-media rules for print
and PDF output while "the on-screen view is one continuous layout the engine
never breaks into sheets". CSS still contributes everything *around* the
break (sheet geometry, the page-box presentation, the print arm); what it
cannot do alone is the break.

**(a) A paged.js-class library — gate 1 PASS (verified), gate 2 PASS
(verified), gate 3 FAIL — the decider.** Evidence read headless (npm
registry view + the unpacked package source, probe kept under
the local `_pagedjs-probe` scratch directory):

- **Gate 1, license — ON the list.** `npm view pagedjs license version` →
  `MIT`, `0.4.3` [measured]; the tarball's `package.json` reads
  `"license": "MIT"` and `LICENSE.md` opens "The MIT License (MIT)"
  [measured]; **MIT is id 1 of system.md's sixteen** (`MIT`, `Apache-2.0`,
  `Apache-2.0 WITH LLVM-exception`, `BSD-3-Clause`, `0BSD`, `Zlib`,
  `Unicode-3.0`, `MPL-2.0`, `CC0-1.0`, `MIT-0`, `Unlicense`, `ISC`,
  `BSD-2-Clause`, `Python-2.0`, `BSL-1.0`, `BlueOak-1.0.0`), and its five
  runtime dependencies read on-list too (`@babel/polyfill`, `@babel/runtime`,
  `clear-cut`, `css-tree` = MIT; `event-emitter` = ISC [measured via
  `npm view`]). The one-motion addition requirements describe would
  therefore have been: `package.json` + `package-lock.json` + the credits
  file (AC-033's generator re-reads the locks), with `deny.toml`'s
  `[licenses] allow` and `system.md`'s sixteen **unchanged** (both already
  carry MIT and ISC) and `tools/verify.mjs`'s npm inventory counting the new
  locked entries against the same list — gate still running counted zero.
  **NOT PERFORMED — not chosen.**
- **Gate 2, offline — held.** The bundle ships as a file — `dist/paged.min.js`
  503,181 B, `dist/paged.js` 920,798 B [measured] — vendored exactly like
  mermaid/KaTeX/highlight.js, nothing fetched (Q-003). `Chunker.loadFonts()`
  only awaits entries of `document.fonts` [measured: `src/chunker/chunker.js`]
  (our page has no `@font-face` URL — system fonts), and the single XHR
  helper (`src/utils/request.js`) fires only for stylesheet *URLs* handed to
  the Polisher (ours are inline `<style>` — none) [measured]. Gate 2 would
  have passed.
- **Gate 3, the guarantees — FAILS, on requirements' own terms.** Read in the
  source:
  1. *One DOM copy (absolute).* paged.js paginates by CLONE —
     `src/chunker/layout.js` `append()` does "`let clone = cloneNode(node,
     !shallow);`" into the page wrapper while the source stays; and its
     default (`auto`) mode swallows the document wholesale —
     `src/polyfill/previewer.js` `wrapContent()` does
     "`template.innerHTML = body.innerHTML; body.innerHTML = \"\";`"
     (our chrome — `#mv-chrome`, the find bar — would travel into that
     template too). The explicit-content mode keeps source and pages side by
     side instead. Either shape is precisely what FR-019 forbids: "no
     paginated clone beside a continuous one" — priced by NFR-MEM-001: "a
     second DOM copy alone adds ≈ 1.15 GB (→ ≈ 2.6 GB)". Requirements
     predicted this class: "a library that duplicates the content or swallows
     the DOM wholesale would spend the one-DOM-copy guarantee it may not
     have."
  2. *The escape is closed by the pipeline.* W15 step 2's mode switch
     crosses a **view-only** `Render` (`payload: None`), so A4 → infinite
     has **no payload to re-swap from**: keeping the source alive to restore
     the continuous DOM = two trees forever (violates (1)); destroying it
     means writing the flatten/restore logic ourselves — the custom splitter
     anyway — while losing the node identity find depends on.
  3. *Find's coordinate basis.* An index over the hidden/template source
     yields no `getClientRects()`; an index over the clones dies at every
     re-chunk. FR-012's indication machinery fails out of the box.
  4. *Print/media integration.* The Polisher's PrintMedia handler flattens
     `@media print` rules into the main sheet and deletes the rest —
     "`list.appendList(rules);`" … "`list.remove(item);`"
     [measured: `src/modules/paged-media/print-media.js`] — and the default
     `removeStyles()` pulls our inline `<style>` out of the document to do
     it: the `@media print` isolation our print pin and AC-025's
     media-scoped checks depend on would have to be rebuilt around the
     library before a page could render.
  5. *The costs it shares with (b):* its own full-document chunking pass
     (`Chunker.flow` measures every block) plus the same content-visibility,
     MEM-001 and pipeline re-derivations. Option (a) pays gate 3's costs
     while carrying the dual-tree shape — **declined.**

**(b) The custom splitter — CHOSEN.** The three gates, evidenced:

- **Gate 1 (license / dependency): no dependency enters at all.** One file
  lane (`frontend/render-surface/paginator.ts`): `package.json`,
  `package-lock.json`, `Cargo.toml`/`Cargo.lock`, `deny.toml`,
  `system.md`'s sixteen-id list, `tools/verify.mjs`'s inventory and
  `src-tauri/credits.txt` are all untouched — O9's one-motion rule is *never
  triggered* (there is nothing to add it to), and AC-033's credits stay
  true by construction.
- **Gate 2 (offline): trivially held.** No asset, no fetch, no font, no
  network — DOM measurement only, bundled by the existing `build-frontend.mjs`
  path (Q-003 untouched).
- **Gate 3 (the five guarantees): judged one by one below, each exactly as
  requirements sets it.**

### W15's recorded decline, quoted verbatim, then RE-EXAMINED under O29

OLD (W15 step 3, verbatim): "**JS chunking** into real sheet wrappers moves
the same nodes but re-runs on every async block settle (mermaid/katex heights
change post-present → visible re-chunking), adds a measurement pass to
maintain, and puts a wrapper element in the markup that AC-024's static leg
has to keep excluding".

RE-EXAMINED — O29 changes the premise, not the reasons (requirements'
words: "the wrapper is now demanded, the static legs re-derive (AC-024/AC-034
below), and the settling and measurement problems become design's to solve —
not a reason not to build"):

1. "puts a wrapper element in the markup that AC-024's static leg has to keep
   excluding" — **void as an objection**: the wrapper is now *demanded* (the
   override in W15's block), the containers are created at RUNTIME and only
   inside A4, so AC-024's static leg still finds no wrapper in the markup and
   never had to "keep excluding" one; AC-034's headless legs take the A4 side
   ("the shipped frontend source carries the pagination path for both A4
   values").
2. "re-runs whenever async block settle (mermaid/katex heights change
   post-present → visible re-chunking)" — **still true, and now this design's
   to solve**: settle-driven invalidations are COALESCED (a settlement burst
   causes ONE trailing pass, never one per block), every pass re-applies W15
   step 4's anchor rule so the reader never sees a jump, and the epoch bump
   redraws the find overlay (invariant 3). In infinite mode no pass exists,
   so nothing re-runs there.
3. "adds a measurement pass to maintain" — **accepted as the mechanism's
   real cost**, and requirements now permits it ("requirements stops
   promising a single pass there and keeps the observable promise instead …
   Where that measurement runs — after `present()`, during layout,
   incrementally — is design's half of the mechanism space below." — answered
   *after `present()`, after the first frame, incrementally*, below).
4. What the decline treated as the objection's one structural strength — "moves
   the same nodes" — is now the *requirement*: one copy, moved, never cloned
   (invariant 1).

### The five guarantees judged against the chosen mechanism (exactly as FR-019 sets them — holds / re-derived, no silent changes)

1. **One DOM copy — HOLDS, absolute.** The pass moves nodes;
   `PaginatorState`'s move-only invariant enforces it and "`cloneNode` absent
   from the pagination source" is the headless pin. Page containers
   structure THE copy — the constraint W15's block releases — while "no
   duplicate may appear — no paginated clone beside a continuous one, no
   second payload for a second mode" holds: W15 step 1's mdcore-side
   rejection stands untouched (A-002 — mdcore never learns the mode), and
   FR-002's replace-never-merge swap is untouched (a payload swap replaces
   everything — containers included — and the pass then rebuilds).
2. **`content-visibility` culling — RE-DERIVED; the outcome HOLDS.** The
   spelling moves from per-block to per-page: after a pass the container's
   children ARE the pages, so the shipped rule
   `#mv-document > * { content-visibility: auto }` culls at page granularity
   **without changing a line of CSS** (the selector's referent changes, its
   truth does not) — system.md's mandate read as behavior ("keep a single
   DOM copy of the document, use `content-visibility` (or equivalent) for
   off-screen subtrees"), which requirements explicitly allows ("What is
   guaranteed is the behavior, not the property name"). Each page carries a
   fixed box (`height: var(--mv-sheet-height)`), so a culled page's
   footprint is exact and the scroll extent cannot collapse; blocks inside a
   laid-out page are laid out with it — one sheet's worth, bounded by
   construction. During the MEASURE phase only, a transient
   `#mv-document.mv-measuring > * { content-visibility: visible }` lifts
   culling for the pass and is removed in the same pass: steady state =
   culling on (the failure mode requirements names — NO culling — cannot
   occur), measurement = the acknowledged exception ("a paginating layout
   must MEASURE content against the sheet in order to break it"). MEM-001's
   evidence line re-verifies: single-DOM copy intact, `content-visibility:
   auto` present (now at page level).
3. **The find/highlight coordinate machinery — RE-DERIVED; the behavior
   HOLDS.** FR-012's floor, quoted: "Those four elements — query input,
   match indication, match count, next/previous navigation — are the chosen
   floor …", plus its O29 clause: "in a paginated mode next/previous SHALL
   still land on the match with the indication on it, the indication
   re-derived after any mode reflow rather than left stale". Mechanics:
   (i) `FindIndex` holds *node references and offsets* and the splitter
   MOVES nodes — references and offsets survive every pass (no text-node
   identity is destroyed in the ordinary path), so pagination does not
   rebuild the index; (ii) every pass bumps `PaginatorState.epoch` and the
   overlay redraws against the new rectangles on the next frame (the
   discipline `FindState.epoch`/`FindIndex.epoch` already carry) — staleness
   is structurally impossible, which is FR-019's observable ("a reflow never
   leaves a stale indication over moved content"); (iii) per-page
   coordinates: next/previous first scrolls the match's PAGE into view (the
   page box has an exact rect even while culled — fixed size), which
   un-culls it, and the `range.getClientRects()` draw happens on the
   following frame, with today's fallback covering the in-between frame
   (FR-019 quotes it: "falls back to a block's flow position when an
   off-screen `content-visibility` subtree has no rectangle yet"); (iv) the
   ONE reference-destroying event — splitting a text node for a
   sheet-taller paragraph — drops the index exactly as `present()` does
   (W7 step 6: O(1), no synchronous re-walk inside PERF-002's 300 ms
   window) and the next invocation rebuilds. The match set and count are
   mode-independent by construction (FR-012: "pagination changes framing,
   not text, so the match set and the count are mode-independent") —
   AC-034's cross-mode leg observes exactly that.
4. **NFR-MEM-001's envelope — HOLDS as written; re-measured, never
   adjusted.** No second content copy (invariant 1); page containers are
   empty structure; the honest added cost is the full-layout measurement of
   the presented blocks once per pass — requirements already frames it
   ("measuring and breaking THOUSANDS of top-level blocks"). **The cost
   profile against the responsiveness clause:** the pass runs post-paint in
   slices that yield to the event loop between batches (one forced reflow
   per slice, then a read-only `getBoundingClientRect` loop — never
   reflow-per-block), so during a big pass "the window can be scrolled and
   closed normally" — the clause verbatim, at ≤ 1,600 MiB. Because the DOM
   never gains a second copy, the bound's defense re-verifies instead of
   weakening ("single-DOM copy intact; `content-visibility: auto` present").
   If the pass itself ever makes the fixture unacceptable, the outcome is
   requirements' escalation, verbatim: "the honest outcome is the escalation
   NFR-MEM-001 and O4 already provide — measured, judged, and (if it must
   move) moved by an owner-facing requirements decision — never a
   pre-excused slowness". No number is invented here.
5. **The single-fragment render pipeline — HOLDS where observable,
   RE-DERIVED where structural.** Holds: one parse, one payload, one
   whole-document swap per open and per refresh (replace-never-merge),
   paint-first (the first frame never waits — the pass is scheduled after
   it), no second file read, A-002's determinism (mdcore untouched; the
   splitter parses nothing). Re-derived — the "one layout pass" phrasing:
   **the default mode keeps one layout pass; a paginating mode adds the
   acknowledged measurement pass**, placed where requirements delegated it
   (C5's amended bullet carries the placement). **The PERF frame, quoted:**
   "NFR-PERF-001 (1 MB → first fully rendered frame ≤ 2.0 s) and
   NFR-PERF-002 (100 KB → re-render ≤ 300 ms) SHALL be re-measured and
   SHALL come back unchanged" — *cold launch into a stored A4 mode* is the
   named case, and it is served by construction: the frame PERF-001
   timestamps paints before the first pass runs (paint-first's own logic),
   and PERF-002's "trigger → updated pixels" is met by the swap's pixels
   with the pass trailing behind it; the 10 MB pass "gets no time budget of
   its own; it binds through NFR-MEM-001's responsiveness clause as written"
   — answered by the slice-yielding profile in (4). Re-measure, unchanged,
   or escalate: requirements' sentence stands over this design.

### The O30 filter, applied honestly

The filter, requirements' words: "whichever mechanism is picked must be
**print-faithful, not merely screen-faithful** — its breaks must be the
breaks that print". Requirements noted that the library "reaches print
fidelity closer to out of the box" while "option (b) must derive the print
mapping itself" — but the filter re-ranks only among options that clear the
gates, and (a) does not: a print advantage cannot rescue a gate-3 failure.
For (b) the mapping is derived here, on the **same-model** route rather than
a print-media route:

**THE SAME PAGE MODEL FEEDS SCREEN AND PRINT.** The `.mv-page` boxes drawn
on screen are printed as-is: each box = one paper sheet (`break-after: page`,
last box `break-after: auto`), the inter-sheet gap is zeroed under
`@media print`, the chrome keeps hiding per AC-025, and render-surface
injects `@page { size: A4 portrait|landscape; margin: 0 }` **when and only
when an A4 mode is active** — so the dialog preselects A4 (AC-034: "on A4
paper, the dialog being where the paper choice lives") and no user-agent
margin can push a 297 mm box onto a second sheet (AC-034: "no blank and no
double-paginated sheets"). Infinite gets no injection and has no boxes, so
its print path is byte-unchanged (anti-creep edge (b)). The reference does
the same at build time — `@page { size: a4; margin: 0; }`,
`.page { margin: 0; box-shadow: none; break-after: page; }`,
`.page:last-of-type { break-after: auto; }` [measured:
`leistungsnachweis1_uebung1.html:657–697`] — the difference requirements
named ("the reference paginates a known, pre-paginated document at build
time, while MarkdownViewer SHALL paginate an arbitrary document the user
opens, at runtime, after it is rendered") is exactly the lap this design
takes: the same structure, derived at runtime for an arbitrary document.

Why not print's own derivation (today's route): `width: auto` + natural
fragmentation lets paper re-derive its OWN breaks from the flat column —
FR-020 calls that "the opposite shape" and supersedes it; a second,
print-only pagination pass would be a second page model whose breaks merely
*hope* to equal the screen's, while the guarantee demands they be equal
("same breaks, same sheet count"). The cheapest way to make two things
equal is to make them one thing.

**Verdict, stated plainly: option (b) SURVIVES the O30 filter.** The filter
is not a gate that can be traded away here — it is the feature's purpose —
and the same-model route satisfies it by *construction* rather than by
later verification: screen breaks and paper breaks are not two things that
must be shown equal, they are one set of boxes. What the filter costs
option (b) is exactly the print-mapping derivation, which this decision now
writes (the mode-scoped `@page` injection, the `break-after` arm, the gap
zeroing, `zoom: 1`'s role) — none of which option (a)'s print heritage
would have rescued from gate 3.

**The shipped print CSS, quoted old → new** (frontend/index.html,
`@media print` — W16 step 5 / DS-019; the OLD block below is condensed to
one line per rule, declarations verbatim):

OLD:

```css
#mv-document { display: block; max-width: none; margin: 0; padding: 0; zoom: 1 !important; }
#mv-document > * { content-visibility: visible; }
#mv-document[data-layout] { width: auto; background-image: none; }
```

with the rule's own comment: "pagination is the browser's natural
fragmentation".

NEW (superseded on FR-020's point — the reconciliation AC-034's headless leg
asks for; AC-025's hide-list, light-surface rule and `print-color-adjust`
are untouched):

- `#mv-document[data-layout] { width: auto; background-image: none; }` →
  **gone for A4**: the sheet width stays (`width: var(--mv-sheet-width)`
  stands — the box *is* the sheet) and there is no band left to neutralize
  (`background-image` left with the bands — W15's block). In its place:
  `#mv-document[data-layout] .mv-page { break-after: page; margin: 0; }`,
  `#mv-document[data-layout] .mv-page:last-of-type { break-after: auto; }`
  (the screen's gap is zeroed on paper — the reference zeroes `.page`'s
  margin for the same reason), and the injected
  `@page { size: A4 <orientation>; margin: 0; }`.
- `max-width: none`, `margin: 0`, `padding: 0` → **kept** (container-level
  flattening; the boxes carry geometry — and `padding: 0` keeps the
  container's screen inset from inflating a 210 mm box on paper).
- `zoom: 1 !important` → **kept deliberately** (DS-017: "the screen scale
  never leaks into pagination") — and it no longer fights the guarantee: the
  split is measured under the active uniform zoom, so the `zoom: 1` sheet
  carries the same block set the screen sheet carried — same N, same breaks
  at any screen zoom.
- `#mv-document > * { content-visibility: visible; }` → **kept verbatim**
  (AC-025's no-culling leg "stays exactly as it is"), and after the split it
  un-culls precisely what prints: the direct children ARE the pages, and
  culling now sits only at page level (invariant 2).
- The comment "pagination is the browser's natural fragmentation" →
  replaced by FR-020's guarantee (in an A4 mode the printed pages match the
  on-screen sheets; outside an A4 mode the browser's fragmentation still
  owns the output, unchanged).

### Interfaces / contracts (behavioural — this stage describes, implementation codes)

```text
paginate(container, mode) -> PaginationResult     // A4 only: measure, bin, MOVE children into .mv-page boxes
unpaginate(container) -> void                     // flatten pages back in document order (A4 -> infinite)
invalidate(reason)                                // reason ∈ {present, settle, mode, zoom}; coalesced:
                                                  // one trailing pass per burst (PaginatorState.scheduled)
anchorRecord() / anchorRestore()                  // W15 step 4 extended: block -> blockPage -> page into
                                                  // view, then offset inside it
installPrintPageRule(mode) / removePrintPageRule()// mode-scoped `@page` injection (print-only; never in infinite)
```

Error and edge behaviour, at contract level:

- **Empty document / no children** → no container is created; the pass
  no-ops (no empty shell, no crash).
- **Atomic block taller than a whole sheet** (a huge SVG, a tall table, a
  display formula): it starts on its OWN page and is uniformly scaled down
  to fit the sheet's content box — never clipped, never crossing. Both
  alternatives break a stated floor (overflowing violates "content SHALL
  NEVER CROSS A PAGE END"; clipping violates "nothing is clipped … is the
  floor"), so scale-to-fit is the only rule that keeps both; it is visible
  presentation, not loss (AC-034's owner-run counts the content present).
- **Text-bearing block taller than a whole sheet**: split at the deepest
  element/line boundary — the text tail is *moved* to the next page (a text
  node is split, never duplicated), and the find index drops (invariant 3
  (iv)).
- **A pass interrupted** (mode flipped or window closed mid-pass): the stale
  pass is cancelled by the epoch/scheduled flag; the container's children
  are the source of truth, so the next pass simply re-runs — an interrupted
  pass degrades to a re-run, never to corruption.
- **Empty tail: impossible by construction** — a `.mv-page` is created only
  when a block is assigned to it, and every re-pass rebuilds from scratch,
  so no stale empty container survives a settle (FR-019's empty-tail rule:
  the sheets displayed are exactly the sheets the content needs).
- **Window resize**: NOT a re-split trigger — sheet geometry is fixed mm, so
  breaks derive from content and zoom only. FR-019 says count "follows
  content, window size and zoom" and pins no number; in this mechanism the
  window is a non-factor in A4 (a narrower window scrolls the fixed sheet,
  it does not re-derive it). Stated as this design's reading — never silent.
- **Skin switch**: colors only; no pass.

### Key workflow — one pass, and when it runs

1. `present()` runs exactly as it always did: swap (one operation) →
   blocks-after (KaTeX, mermaid, highlight) → **first frame paints**
   (paint-first — the pass has not started).
2. If `data-layout` is an A4 value, `invalidate("present")` schedules the
   pass; if the attribute is absent (infinite), nothing is scheduled — no
   pass, no container, no width (anti-creep edge (b), literally).
3. MEASURE: lift culling (`mv-measuring`), force ONE layout, read every
   top-level block's rect in a read-only loop, drop the class; large
   documents yield between batches (the responsiveness profile).
4. BIN: walk blocks in document order into the current sheet's content box
   (height `--mv-sheet-height`, read in the active zoom's geometry); doesn't
   fit + page has content ⇒ new page; doesn't fit + page empty ⇒ the
   oversized rules above.
5. MOVE: create the `.mv-page` boxes, `appendChild` the blocks (never
   clone), replace the container's children with the page sequence —
   container order preserved.
6. RESTORE: record `blockPage`; W15 step 4's anchor re-scrolls through it;
   `epoch++` → the find overlay redraws if open; `scheduled = false`.
7. Later settlements (mermaid/KaTeX), a zoom step, or a mode switch call
   `invalidate(...)` → back to step 3 (coalesced); a switch to infinite
   calls `unpaginate()` instead — flatten, then the same anchor restore.

### The acceptance shape this design hands to the delta round (the coordinator mints that acceptance next)

**Headless legs (source-level — the honest limit stands: this project has no
JS unit runner and no browser harness):**

1. the shipped frontend source carries the pagination path for **both** A4
   values (the pass keyed to `a4_portrait`/`a4_landscape`, `unpaginate` on
   the infinite arm) — AC-034's first headless leg;
2. the band-era assertions **re-derived** to the pagination truth with the
   gate's census delta recorded — the `a4_page_edge_pin` old→new set written
   in W15's block: a re-derived pin, never a silent swap;
3. FR-020's `@media print` checks stay green (AC-025's hide-list,
   light-surface and no-culling legs unchanged) **and** the print rule's
   band-era flattening is reconciled in source per FR-020's supersession
   (old→new as quoted above: no `width: auto` / `background-image: none` on
   the A4 arm, `break-after: page` present, the `@page` A4 rule present);
4. the move-only pin (`cloneNode` absent from the pagination source) — the
   one-DOM-copy invariant made checkable;
5. AC-024's default-mode static legs stay green (no static sheet wrapper, no
   fixed or capped width — the override is A4-only);
6. gate counted-zero with the census delta quoted; `tsc` / `eslint` clean.

**Owner-run legs (last stage — AC-034's scenario plus FR-020's match
clause):** geometry 210 mm / 297 mm at default zoom; **no content crosses a
page end** (both orientations); sheet count = what the content needs (no
empty trailing sheet; a partially filled last sheet is the expected tail);
a zoom step ⇒ still no crossing at the scaled geometry; find ⇒ same match
set and count in infinite and in A4, next/previous lands with the
indication, never stale after a switch; the round trip and relaunch legs
remain AC-024's; and **the print-preview oracle** (O30's goal made
observable): A4 mode ⇒ Ctrl+P ⇒ the preview shows the same N sheets with the
same page breaks as the screen — no blank, no double-paginated sheets — on
A4 paper, in both orientations and both skins, page ends staying clearly
readable (T-049's live bar carried over).

**What DS-025 does NOT change:** no message (the set stays **five**), no
capability entry (measurement and DOM moves are plain page code; the floor
stays exactly as pinned), no eval, no dependency in either tree, six
commands stay six, network stays none, mdcore untouched (A-002), storage
unchanged (FR-025's set — three values at that round, five since O36), no new number (the envelopes re-measure
unchanged; the 10 MB pass binds through MEM-001's responsiveness clause),
and infinite's rendered output never changes at any point.

## DS-026 - the fullscreen MENU BAR: a stateless hide/show action re-derived on `Resized` + `Moved`, applied directly at the menu toggle (T-051's four options weighed - option 1 CHOSEN with link 2's arm; the residual NARROWED and disclosed; owner report 2026-11-28 / FR-016)

**The flag, quoted.** Owner (2026-11-28): "when going in full screen the menu bar is still visible" + "the full screen should work like in a web browser" (browser F11 = title bar GONE, MENU bar GONE, taskbar GONE, content edge-to-edge). FR-016 (`requirements.md:598-604`): "the MarkdownViewer window SHALL enter fullscreen: **the view fills the screen** and the document currently displayed stays displayed" - a visible menu bar means the view does not fill, so this is a bug against the requirement's existing text (T-051's classification; **requirements' text is not edited by this stage**). **Design's own status was SILENT**: `grep "menu bar"` over `docs/` returns nine hits, none about fullscreen (T-051's measure, re-run at this round's start - the same nine, only the line numbers had moved since `e05b477`; see the stale-cite note in (f) for the post-edit count). The owner's expectation fills the silence: **the menu bar hides on fullscreen entry and is restored on exit - on BOTH routes.**

### (a) THE TWO OPEN LINKS, READ FROM TAO'S ACTUAL SEQUENCE - and the edge ruling

tao 0.37.3, Windows `set_fullscreen`, in order (read this round, not recalled):

1. **State first.** `window_state_lock.fullscreen = fullscreen.clone();` (`platform_impl/windows/window.rs:664`) - before any geometry call, so `is_fullscreen()` already reads the NEW value while the resize is still in flight. Same ordering on the other two: Linux `linux/window.rs:701` before the request at `:704`; macOS `window_delegate.rs:1180` before `toggle_full_screen_async` at `:1184`/`:1188`.
2. **Style step** (`window.rs:731-741` "Update window style" -> `WindowState::set_window_flags` -> `window_state.rs:419-451`): `SendMessageW(window, *event_loop::SET_RETAIN_STATE_ON_SIZE_MSG_ID, Some(WPARAM(1)), …)`; `SetWindowLongW(window, GWL_STYLE, style.0 as i32);` / `SetWindowLongW(window, GWL_EXSTYLE, style_ex.0 as i32);`; `let mut flags = SWP_NOZORDER | SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED;` (`SWP_NOACTIVATE` added only when the window is NOT fullscreen, `:438-442`); `SetWindowPos(window, None, 0, 0, 0, 0, flags);` and the matching `SendMessageW(… WPARAM(0) …)`.
3. **Bounds step** (`window.rs:766-776`, entry): `SetWindowPos(hwnd, None, position.0, position.1, size.0 as i32, size.1 as i32, SWP_ASYNCWINDOWPOS | SWP_NOZORDER);` + `InvalidateRgn(hwnd, None, false);` - **no `SWP_NOSIZE` and no `SWP_NOMOVE`**; (exit, `:784-785`) `SetWindowPlacement(hwnd, &placement)` + `InvalidateRgn`.
4. **Taskbar step** (`window.rs:792`): `taskbar_mark_fullscreen(hwnd, fullscreen.is_some());`.

Delivery, tao `event_loop.rs`: `WM_WINDOWPOSCHANGED` (`:1149-1163`) reads `if (*windowpos).flags & SWP_NOMOVE != SWP_NOMOVE { … Moved(physical_position) … }`, then `// This is necessary for us to still get sent WM_SIZE.` / `result = ProcResult::DefWindowProc;` - and `WM_SIZE` (`:1165-1190`) ends in `userdata.send_event(event)` at `:1188` **unconditional** (the `if` above it, `:1176-1186`, guards only the `MAXIMIZED` flag write behind `MARKER_RETAIN_STATE_ON_SIZE`).

**LINK 1 - "any `SetWindowLongPtr` GWL_STYLE call triggers `WM_SIZE`" (SO 71013995), read in full this round.** The sentence the review quotes is the answer's **OLD** text; the **updated accepted answer** walks it back in place: "When a parameter is modified, the API **may or may not** update the window and trigger a `WM_SIZE` that will be the size of the window given the current parameters", "you have a big chance of getting 2 `WM_SIZE` calls" - and the old text itself hedges ("At most you'll get a `WM_SIZE` call with the old size"). So it is an **observation, not a guarantee**, from a different call sequence (its routine calls `SetWindowLongPtr` + `MoveWindow`, not tao's frame). **What does hold inside tao's sequence:** tao makes exactly that call (`SetWindowLongW(window, GWL_STYLE, …)`, `window_state.rs:429`) *and* tao's own code anticipates a `WM_SIZE` inside that very block - the step is bracketed by `SET_RETAIN_STATE_ON_SIZE`, whose doc reads "**The `WM_SIZE` event contains some parameters that can effect the state of `WindowFlags`.** In most cases, it's okay to let those parameters change the state. However, when we're running the `WindowFlags::apply_diff` function, we *don't* want those parameters to effect our stored state" (`window_state.rs:99-103`). One only swallows a message one expects. The physical delta is also real on the edge: the frame and the menu strip come off, so the **client** rect grows under a held outer rect - exactly the size a style-step `WM_SIZE` reports, and precisely what the outer-rect equality argument says nothing about. **Counterweight, kept:** Microsoft's wording stays change-conditioned ("Sent to a window after its size has changed"), tao passes **`SWP_NOSIZE` explicitly** in that step (`window_state.rs:433`) so the DefWindowProc flag path is closed by construction, and the guard is set unconditionally on every flag diff (it also covers the `MAXIMIZED` write) - expectation, not delivery. **Link 1 ruling: raises the edge's `Resized` from "suppressed" to "observed but hedged"; it does NOT establish the guarantee.**

**LINK 2 - the `Moved` flag-normalization assumption.** T-051's "no other sanctioned event" sweep read tao's gate as a *position* test; it is a **flag** test: `event_loop.rs:1153 if (*windowpos).flags & SWP_NOMOVE != SWP_NOMOVE`. The bounds step passes `SWP_ASYNCWINDOWPOS | SWP_NOZORDER` (`window.rs:774`) - **no `SWP_NOMOVE`** - so `Moved` is emitted unless *Windows* normalized `SWP_NOMOVE` into the `WINDOWPOS` it hands back, and tao never compares the incoming position with the current one. Only the **NOSIZE** normalization is attested anywhere (T-051's measured quote, SO 29598334: "real Windows seems to add `SWP_NOSIZE` itself if the size doesn't change"); **no source attests the `NOMOVE` counterpart**. **Link 2 ruling: `Moved` is a LIVE second observable on the edge** - unproven in the closing direction (Windows may normalize it too), free to listen to, with a failure mode identical to the residual's; the design therefore arms it.

**THE RULING - does the monitor-sized edge survive? YES, in a narrower shape.** Neither link yields a guarantee, so the corner is **not** declared closed. What changes is its form: where T-051 could only write "no sanctioned shell-observable event exists for that transition at all", after the two links it reads "**two independent paths must BOTH be suppressed** for the mechanism to miss - the style-step `WM_SIZE` (link 1: observed in the wild, and expected by tao's own guard) *and* the bounds step's `WM_SIZE`/`Moved` pair (link 2: flag-based, no `NOMOVE` passed)". The mechanism below arms **both** `Resized` and `Moved`, so the observable surface is strictly larger than T-051's single-event surface and the disclosed residual shrinks to that conjunction - while every forbidden resource (message, timer, capability, mark/mirror) stays spent-zero. And neither link licenses the opposite move: the corner is **disclosed, narrowed and probed - never asserted away** (headless cannot settle it: zero launches; the owner-run probe carries the observation).

### (b) THE FOUR OPTIONS, RESTATED WITH THE VERDICT

| # | Option (T-051's numbering) | Verdict this round |
|---|---|---|
| **1** | Accept the disclosed residual + ship the stateless re-derive, with a direct apply at the menu toggle (zero cost) | **CHOSEN** - with link 2's arm added: the re-derive listens on `Resized` **and** `Moved` |
| **2** | Opportunistic multi-event triggers (`Focused` + `Moved`) | **Split.** `Moved` is TAKEN - link 2 gives it an evidence line. `Focused` is NOT taken: nothing in tao's sequence says focus changes on the edge (the bounds step's activation only matters if focus is *not* already held), so it would add surface without a coverage claim. Listed, not recommended, as T-051 wrote it - now half-adopted on evidence |
| **3** | Fund a forbidden resource: a sixth message (chord result reported to the shell), a poll timer, or an app-side hook replacing `core:window\|set_fullscreen` | **REJECTED, unchanged.** FR-016's own words for the chord route - "**no message crosses for it** this route adds no crossing and no capability" (W10 step 3) - plus DS-002's two-entry floor pin and DS-021's new-number ruling. DS-021's escalation quote stands verbatim: "that is a requirements-round ask, never a silent choice at implementation time" |
| **4** | Menu-route-only immediate action (sync inside `toggle_fullscreen` alone) | **Not acceptable alone** - it leaves F11 untouched and FR-016 binds both routes alike (AC-031 alternates them). **TAKEN as option 1's add-on**: the direct apply is one of the two call sites, closing the menu-route half of the corner outright |

### (c) THE CHOSEN MECHANISM, END TO END

**Who owns it:** C3 (shell) only - one function, two call sites, inside the files W10 already owns (`src-tauri/src/main.rs`). The frontend (C6) is untouched, no contract type moves, no config key exists to touch.

**The interface (behavioural - this stage describes, implementation codes):**

`sync_menu_bar(window)` - a **stateless ACTION with zero stored state**:

- reads `window.is_fullscreen()` (tauri `window/mod.rs:1599`) and `window.is_menu_visible()` (`:1520`);
- `fullscreen && visible` -> `hide_menu()` (`:1456`); `!fullscreen && !visible` -> `show_menu()` (`:1488`); **equal -> no-op** (the fixed point, so no event can start a loop);
- a getter or apply error is logged where it happens and the call ends - W10's error row ("logged, workflow ends; window state unchanged"). The failure surface is a **visible menu bar**: fail-visible to the owner, never a stored value that lies (T-051's drift split - the drift half cannot bite because nothing persists between calls);
- **visibility level, NOT `remove_menu`** (`:1418`): `remove_menu` takes the window's menu lock (`:1419`) and drops the manager stash entry (`:1444-1446`), disturbing `window.menu()` readers such as the skin theme pin (`app.rs:944`).

**TRIGGER 1 - the window-event arms (covers BOTH routes; the only route the chord can have).** In `Builder::on_window_event` (`main.rs:147-154`, today's DragDrop arm) add matches for `tauri::WindowEvent::Resized(_)` and `tauri::WindowEvent::Moved(_)` -> `sync_menu_bar(window)`. Why these two, per platform: **Windows** - both routes necessarily run tao's bounds step (menu route: the shell's own `set_fullscreen`; chord route: `core:window|set_fullscreen` -> the same tao code) -> `WM_WINDOWPOSCHANGED` -> `WM_SIZE` and/or `Moved` per (a), and the style step may deliver `WM_SIZE` on its own (link 1); **macOS** - `windowDidEnterFullScreen:` -> `self.emit_resize_event()` (`window_delegate.rs:1866`) and `windowDidExitFullScreen:` -> `:1887`, with `emit_resize_event` (`:1650-1656`) emitting `WindowEvent::Resized` **unconditionally** - a `Resized` on every transition by direct emission, no inference from size; **Linux** - GTK's configure event -> `Resized` (`linux/event_loop.rs:618-637`), change-driven like the Windows bounds step. Threading: the listener dispatch runs on the main thread and forwards every window event (`tauri-runtime-wry-2.12.5/lib.rs:4214-4236`); both getters execute inline there (`window_getter!` / `run_on_main_thread` run inline on the main thread - T-051's quotes), and a `WM_SIZE` raised *inside* the handler by `SetMenu` is **buffered** by tao (`runner.rs:143-148`, `:208-227`) and dispatched after the current handler returns - no deadlock, no re-entrant surprise.

**TRIGGER 2 - the direct apply at the menu route's toggle, BOTH directions (immediacy + the edge's menu-route half).** At the end of `toggle_fullscreen` (`main.rs:647-660`), *after a successful* `set_fullscreen(!current)`, call the same `sync_menu_bar(&window)`. It is correct there because of (a)'s state-first quote: tao writes `fullscreen` before any geometry call on all three platforms, so `is_fullscreen()` already reads the NEW value when `set_fullscreen` returns - for entry and for exit. On failure the function already logs and ends (the `match` at `:652-659`), so no apply runs - the error row is untouched. **Why a second call site is worth having:** not latency - on the monitor-sized edge the events may not arrive, and the direct apply is what *guarantees the menu route on that corner* ("closes the menu-route half outright", T-051); it also makes the menu route's outcome independent of event ordering (the apply runs before the resize lands; the later `Resized`/`Moved` finds the fixed point and no-ops). **The chord route cannot have one:** the shell never sees that toggle (W10 step 3: "the shell runs no listener on this path"), and giving it one costs a crossing - option 3, forbidden. So: **menu route = direct apply now + events as backup; chord route = events only.**

**The menu APIs, with their platform notes (measured by T-051, re-verified in the registry this round):**

- `Window::hide_menu` (`tauri-2.12.7/src/window/mod.rs:1456`), `show_menu` (`:1488`), `is_menu_visible` (`:1520`) - a full visibility pair **plus an authoritative visibility getter**.
- **Windows:** muda 0.20.0 `hide_for_hwnd` (`windows/mod.rs:324-334`) = `SetMenu(hwnd, null_mut()) + DrawMenuBar(hwnd)`; `show_for_hwnd` (`:336-346`) = `SetMenu(hwnd, self.hmenu) + DrawMenuBar`; `is_visible_on_hwnd` (`:348-351`) = `windows.contains_key(&hwnd) && !GetMenu(hwnd).is_null()` - **OS truth** (the getter asks the window, not us).
- **Linux:** the same three calls GTK-side (`hide_for_gtk_window` / `show_for_gtk_window` / `is_visible_on_gtk_window`) - **supported**; the menu bar would otherwise stay visible through GTK's fullscreen, so the sync is the thing that hides it there.
- **macOS: "Unsupported" - WHAT THAT MEANS, judged from the registry:** the body of all three APIs is `#[cfg(not(target_os = "macos"))]` (`window/mod.rs:1458` / `:1490` / `:1522`), so on macOS `hide_menu()` and `show_menu()` are compiled **no-ops returning `Ok(())`**, and `is_menu_visible()` falls through to **`Ok(false)` always** (`:1547`). Consequences, stated rather than hidden: (i) the sync's **action is inert on macOS** - harmless (a no-op raises no event, so no loop; the getter is a constant, so there is no state that could drift); (ii) the "authoritative getter" claim is **Windows/Linux only** - on macOS it is a hard-coded constant, not `GetMenu`; (iii) the owner's expectation on macOS is therefore the **platform's** to meet, and the registry says the platform is the one that gets asked: tao's macOS path is AppKit's own fullscreen - `window_delegate.rs:954` "This is called when the window is exiting fullscreen, whether by the user clicking on the green fullscreen button or **programmatically by `toggleFullScreen:`**", driven from `set_fullscreen` via `util::toggle_full_screen_async` (`:1184`/`:1188`) - i.e. a native fullscreen **Space**, where macOS auto-hides the menu bar and reveals it when the pointer touches the top edge. **That last step is NOT registry-attested** - the only presentation-option override in tao adds `HideMenuBar` for *Exclusive* fullscreen alone (`window_will_use_fullscreen_presentation_options`, `:1845-1848`: "we always disable the menu bar in exclusive fullscreen"), while Borderless keeps `proposed_options` - so the Borderless-Space menu-bar behavior is **platform behavior [known] -> OWNER-RUN / PLATFORM NOTE** (carried as Open-question flag 5 and as the macOS leg of the owner-run step below). A macOS machine that shows the bar in fullscreen sends the answer up through W10's platform-residual rule - never a silent `cfg` branch here: **the design deliberately does NOT gate the sync per-OS**, because on macOS both calls are trivially cheap (no main-thread hop, no lock taken) and gating would create a platform divergence with no observable difference.

**FENCES (the AC's "within"):** **no fifth message** - read as it stands after AR-1: no *new* message, the set stays at **five** and the crate's "no sixth message exists" claim survives (the chord route still crosses nothing); **no timer** - no interval, no background loop, no new number (DS-021's ruling, quoted in (b)); **no capability** - the floor stays the two entries (`capability_is_core_default_only`); **no mark, no mirror, no record** - nothing is stored, compared or displayed as state; the only new surface is two existing `WindowEvent` variants the runtime already delivers. No dependency, no eval, no network, no new file.

### (d) W10'S STATUS NOTE, OLD -> NEW (quoted) and the residual's disclosure wording

- **OLD - W10 step 4 as it reads today (status: SILENT on the menu bar):** "**Window state only; geometry on exit is the platform's.**" Steps 1-8 name the title bar, geometry and chrome and say nothing about the menu bar; the nine `menu bar` grep hits are skin-theme and W12-drawing rows (T-051's line-by-line re-verification, repeated this round).
- **NEW - the status note this round writes into W10 (step 4a):** "**The menu bar hides with the rest of the chrome** - gone on entry (with the title bar and the taskbar), restored on exit - because the shell re-derives menu visibility from two authoritative getters (`is_fullscreen()` then `is_menu_visible()`) and runs `hide_menu()`/`show_menu()` on every `WindowEvent::Resized` **and** `Moved` (both routes resize the window: tao's `SetWindowPos`/`SetWindowPlacement` on Windows, `windowDidEnterFullScreen:`/`windowDidExitFullScreen:`'s `emit_resize_event()` on macOS, GTK's configure event on Linux), **plus a direct apply at the menu route's toggle in both directions** - a stateless ACTION that stores nothing (DS-021's rejection bound a MARK; no state lives here, so nothing can drift). **Disclosed:** see the residual below."
- **THE DISCLOSURE WORDING (as it must appear in W10 - narrower than T-051's, because both links were weighed):** "**Disclosed residual (Windows, the monitor-sized edge).** The chord route has no shell entry point, so when a window's outer frame already covers the monitor exactly - on entry, *and* on exit, where the saved placement equals the current rectangle - the bounds step's rectangle equals the window's current one and the shell may receive *neither* `Resized` (Microsoft's change-conditioned `WM_SIZE`; tao's style step passes `SWP_NOSIZE`) *nor* `Moved` (if Windows normalizes `SWP_NOMOVE`). In that case the menu bar stays wrong **on the F11 route only** - visible in fullscreen, hidden after exit - until the next resize or move re-derives it. It is not silent: the state is fail-visible (a bar where the design says none), the owner-run P-corner probe measures the corner on every acceptance round, and closing it for good costs one of DS-021's escalation list (a sixth message, a timer, or a command/capability) - a requirements-round ask, never a quiet implementation choice."

### (e) PIN PLAN (for the implementation ticket - nothing here is green until its code exists)

- **Positive pin `menu_fullscreen_sync`:** the `.on_window_event(` closure region contains **`tauri::WindowEvent::Resized` AND `tauri::WindowEvent::Moved`** and a call to the sync; the sync body contains `is_fullscreen()`, `is_menu_visible()`, `hide_menu()`, `show_menu()`; and `toggle_fullscreen`'s region (already extracted by the existing pin at `main.rs:1531`, `region(&source, "fn toggle_fullscreen", "const CREDITS")`) gains the sync call **after** `set_fullscreen`.
- **Negative control 1 - no mirror:** the sync body contains no `static`, no `AtomicBool`, no `Mutex<bool>`, no `OnceLock`/`once_cell` - the stateless claim made checkable.
- **Negative control 2 - no timer:** no interval/sleep loop (`setInterval`, `std::time` polling cadence) anywhere on the path - DS-021's new-number fence in source form.
- **Negative control 3 - no crossing:** no `.emit(`, `emit_to(`, `invoke(` in the sync or in `toggle_fullscreen`'s region - **and this one already rides an existing control for free**: `drop_arms_add_no_new_crossing_route` (`main.rs:1991-2005`) scans the whole `.on_window_event(|` -> `.run(…)` region for `.emit(`/`emit_to(`, so the new arms are covered by a pin that already exists.
- **Siblings already green, checked against the addition:** `capability_is_core_default_only` (exactly two entries); `fullscreen_entry_is_plain_and_its_arm_toggles_without_mark_or_write` (`main.rs:1511-1551`) - its forbidden list (`set_checked`, `store_view_settings`, `persist_view_settings`, `.emit(`, `SHELL_TO_WEBVIEW`) does not name menu-visibility calls, and the direct apply is a plain function call, so it keeps passing *and* gains a reason to; `window_channel_arm_consumes_the_drop_and_runs_the_chain` and `webview_channel_arm_keeps_the_consumer_for_child_webviews` assert with `contains` over the whole closure region, so adding arms inside it breaks neither.
- **Name proposals only** - the test-design stage owns the final case names; pins assert source contracts, not behaviour.

### (f) OWNER-RUN LEGS + THE DELTA-ACCEPTANCE ORACLE ROWS

**P-corner - the monitor-sized edge probe, RE-KEYED (T-051's review follow-up 1).** Pre-fix, *nothing* hides the menu bar, so "does the strip hide?" is **always NO** and discriminates nothing; only observation **(c)** separates the two hypotheses. The corrected text:

> **P-corner (pre-fix reads).**
> 1. Size the window so its OUTER frame **exactly** covers the whole screen including the taskbar - all four edges flush (record the measured outer rect vs the screen rect). Not exactly equal -> label the run **INCONCLUSIVE**, never a pass by assumption.
> 2. Press **F11** and read **(c) only**: does the **CONTENT grow to the edges**, or does a **leftover strip (~40 px of the old chrome)** remain where the chrome was? Record (a) title bar gone and (b) menu strip hidden as context, **but do not key on them pre-fix**: (a) is T-048's frame change (expected), (b) is always NO - no fix is installed yet.
>    - **content grows** -> a size delivery happened on this machine: the edge did NOT suppress it, so an event arm *would* have fired. This is the **WM_SIZE-delivery proxy** - it says nothing about the menu bar.
>    - **leftover strip** (outer rect unchanged) -> the suppression path is **REAL on this machine**: the transition delivered no observable to the app. This is the measured form of the disclosed residual.
> 3. **F11 again**: geometry restored? Record.
> 4. Repeat once via **View -> Full Screen**: read (c) the same way - and note that pre-fix this route leaves the strip up too (it runs the same tao sequence), which is exactly why the fix puts a direct apply at that toggle.
> 5. Label the run by its read: `DELIVERY-OBSERVED` or `SUPPRESSION-OBSERVED`; either one is the deliverable.

**Post-fix reads (the delta):** (b) becomes the key - menu strip GONE on **both** routes with content growing => the corner is fully closed on this machine; GONE on the menu route but STAYS under F11 when the pre-fix run said `SUPPRESSION-OBSERVED` => **the disclosed residual reproduced on the chord route exactly as worded** (record it - no surprise, no re-design); GONE under F11 too => the links held here. "Not observed" never upgrades to "impossible": headless cannot prove it, so the disclosure stays in W10 either way.

**N-menu - the post-fix verification (T-051's step, with this round's menu-hide legs).** With a document open: (1) **View -> Full Screen**: menu bar **GONE** (File/Edit/View/Help absent — requirements' AC-031 sentence names File/View/Help; since O36 the bar carries four and all four go with it), title bar + taskbar gone, content per mode (Infinite edge-to-edge with its typography padding; A4 = centered 210/297 mm sheet); (2) the same toggle again: menu bar **RESTORED**, windowed geometry restored, document displayed throughout; (3) **F11**: GONE; **F11 again**: RESTORED; (4) the AC-031 cycle **menu-in -> F11-out -> F11-in -> menu-out**: the bar follows every step (this is where an event-only design would show a missed leg, and where the direct apply must already have hidden it on the menu legs); (5) relaunch: **windowed WITH its menu bar** (FR-025/SW-007); (6) the corner probe above, recorded either way; plus T-048's 4-question discriminator, with its Q2/Q4 extended to "menu strip GONE on **both** routes?" (the route-asymmetry check).

**Delta-acceptance oracle rows (design's *Verifiability* rows updated this round - what the acceptance stage must now observe):**

| Row | What gains the leg | The leg |
|---|---|---|
| W-row (W10) | menu-bar visibility joins the fullscreen behaviour list | hides on entry, restored on exit, both routes; headless = the sync pin + its three negatives; live = the owner-run legs above |
| **AC-031** (oracle row) | **gains the menu-hide leg** | "…the view fills the screen **with the menu bar GONE (File/View/Help absent)** … and when that toggle is chosen again the bar is **restored** with the windowed geometry; in the alternating cycle (menu in, chord out, chord in, menu out) **the bar follows every step**, both routes driving one and the same toggle" - headless legs unchanged (lint/TS counted zero, the menu-source declaration, the no-crossing handler pin) **plus the new sync pin and its no-mirror/no-timer/no-crossing negatives** |
| AC-021 (oracle row) | its chord legs observe the same bar behaviour | no new AC id and no new text: the bar GONE on F11 entry, RESTORED on F11 exit, inside the existing owner-run run (FR-016's "the view fills the screen" already carries the rule) |

**Stale-cite / stale-claim notes for the next rounds (recorded here, never patched silently):** (i) requirements' AC-031 sentence (`requirements.md:2420+`) does not yet contain the menu-hide clause - **flagged for requirements' next touch** (non-blocking: this design's oracle row routes the observation meanwhile, and FR-016's existing text carries the rule - the same bug-fix reading T-051 classified under); (ii) the requirements line-cites T-051 pinned to `e05b477` have drifted under the O29/O30 commits (`0d1433d`, `78adc68`): FR-016 now sits at `requirements.md:598-616` with its oracle at `:683-698`, and the nine `menu bar` hits T-051 counted were `requirements.md:777/:1611/:1762` + `design.md:820/:2023/:2146/:4655/:4764/:5467` - re-run **after** this round the same grep returns **41** (`design.md` 38, of which 32 are this round's own wording; `requirements.md` still 3), so T-051's "exactly nine" is historical, not current, and neither number is a silence test by itself (the silence test was "none of them is about fullscreen" - still true of the original nine).

**Traces:** the owner's expectation and the silence it fills -> this section's flag paragraph; the two-link edge ruling -> (a) and the disclosure in (d) (and W10 step 4a); the mechanism, both triggers and the platform notes -> (c) / W10 step 4a; the fences -> (b)/(c) and W10 step 8's accounting; the pins -> *Verifiability*'s by-contract row; the acceptance shape -> **AC-031** (menu-hide leg) with **AC-021**'s chord legs untouched, plus the P-corner and N-menu owner-run steps; the requirements-text flag -> (f)(i), for the next requirements touch.

## DS-027 — the O36 contract widening: three one-shot `view` fields + the `empty` payload arm (FR-017 / FR-035 / FR-015 / FR-032, decided)

**The tension.** The O36 round (requirements committed at `a27a2f3`:
FR-027…FR-036 plus the nine amended sites) asks four *shell → page* things the
closed set carries no command for: Edit → Find / Select All / Copy must reach
the page (items 5/22), View → Fit Width must reach the page (item 18), the
drag acknowledgment must reach the page in branch A (item 24), and File →
Close must carry the view **back to the empty state** (item 23) — while the
message set stays at architecture's **five** and the capability floor at
**two entries**.

**Decision: every one of them rides the `render` envelope. `ViewSettings`
gains three optional fields and `RenderPayload` gains one arm — envelope
widening, never a sixth message, never a capability.** Requirements fixes the
*class*; design fixes the fields:

| Field / arm | Wire value | Kind | The one writer | Requirements' ruling, quoted |
|---|---|---|---|---|
| `view.action` | `"open_find"` \| `"select_all"` \| `"copy"` | one-shot (`skip_serializing_if`) | the Edit-menu click (`W12` step 3f) | "the Find entry's shell click must ask the page to open the find bar, which can only ride the existing `render` envelope (a `view.find`-style field — an ENVELOPE widening carrying the contract's mirrors and round-trip with it, explicitly **not a sixth message and not a capability**), and Select All / Copy ride that same envelope-widening class (the shell cannot act on the page's own selection any other way; **the copy half then returns through the clipboard message that already exists**)" (FR-017's widening paragraph) |
| `view.fit_width` | `"on"` \| `"off"` | one-shot, **explicit on/off** (see below) | the Fit Width menu click | "Frontend-only. A width treatment in the page — no message, no capability." (FR-035(e)) — the *treatment* stays page-side CSS; the *menu route* rides the class FR-017 sanctions ("one design decision … inside architecture's closed set of five crossing messages"). An envelope field is **not** a message: the variant set does not move |
| `view.drag` | `"enter"` \| `"leave"` | one-shot | the shell's `DragDropEvent::Enter` / `Leave` / `Drop` arms | "the shell already receives the drag's Enter/Over/Leave events, so showing the acknowledgment in the webview means carrying that state through the existing render envelope (a contract widening, explicitly **NOT a sixth message**)" (FR-015's drag-over bullet) |
| `RenderPayload::Empty` | `{"state":"empty"}` | third payload arm (settled presentation) | `present()`'s close transition | "the shell clears the document state and returns the view to empty through the existing shell→webview message class (an empty re-present — **zero new messages, zero capabilities; how the empty payload is spelled is design's shape question inside the contract**)" (FR-032) |

- **The three fields are one-shot, exactly like `zoom` (DS-022's three
  invariants, applied verbatim):** each is written only by the emission that
  asks for it, is absent from every state delivery and from every document
  render (`skip_serializing_if`), and can never be replayed by a re-render or
  a file-watch refresh. `present()` consumes them in its `payload === null`
  arm, beside `applyViewZoom` — one `view`-first step, same entry.
- **`fit_width` is `On | Off`, not `toggle`, and it is the one new field whose
  *state* two sides hold.** The shell keeps a **session copy** (memory only —
  FR-035(d): "FR-025's remembered set does not grow for this") so the View
  entry can carry a check mark that reads true, and the page keeps a session
  module flag (`fitWidth`) it applies to `#mv-document[data-fit]`. The two
  agree by construction: the menu is the **only** commander (no chord, no page
  control — FR-035's route is the one entry this pick asks for), so there is
  no desync class DS-021 refused; a relaunch resets both sides to off, so the
  mark cannot lie about a previous session. Explicit `on`/`off` (rather than
  `toggle`) is what makes an idempotent command possible and keeps every
  value byte-crossing exactly once (DS-023 (c)'s discipline).
- **Rejected, with the standing quotes:** a `ShellToWebview::ViewState`
  variant — candidate (b), rejected in DS-020 and re-rejected here: growing
  the enum is the count AC1 guards ("no sixth message exists"); the plugin
  Channel — candidate (c), re-rejected with DS-014's own quotes
  (`menu/base.js:14-18`, the T-003 relay class); `Webview::eval` — C3's
  candidate table, `tauri-2.12.7/src/webview/mod.rs:2173`, the banned class.
- **The `empty` arm is a payload, not a state the shell invents.** `ViewerState`
  already has `Empty`; the arm only gives the page something to present (item
  23 spells the mechanics). `payload_label` and both mirrors grow one case —
  a match the compiler makes exhaustive.

**Sample set — the round's endpoint, landed in ONE implementation motion
(DS-023 (e)'s discipline).** Current endpoint: **ten accepts / seven Node
rejects / nine Rust closed-set asserts** (DS-023). This decision takes it to:

| | Adds | Total |
|---|---|---|
| Accepts | `action` ×3 (`open_find`, `select_all`, `copy`), `fit_width` ×2 (`on`, `off`), `drag` ×2 (`enter`, `leave`), `payload: {"state":"empty"}` ×1 — every value crosses byte-exactly once | **18 accepts** (13 shell→webview + 5 webview→shell) |
| Node rejects | one per new vocabulary: `action: "nonsense"`, `fit_width: "toggle_now"`, `drag: "hover"` — each fails on **its** fault with `layout` valid (DS-022's re-shaping rule) | **10 Node rejects** |
| Rust closed-set asserts | the same three in `message_set_is_closed_on_every_level` | **12 Rust closed-set asserts** |

Five variants throughout, **five messages** (four webview→shell, one
shell→webview — five as this round's code and input (`a27a2f3`) stand; **seven
granted by AR-3 at `26bbdc2`**, whose design round re-bases the accept list by
the two field-less variants while none of *this* round's shape changes move),
two-entry floor, six commands, no eval, no capability, no new
number (a state delivery still carries no command field). AR-2 (the
architecture wording note on the `render` shape) covers this field list the
same way it covered `layout`/`zoom` — a note, never a grant.

Cost: three optional fields + one payload arm, both mirrors, the sample set
above, one `applyViewAction` / `applyFitWidth` / `applyDrag` step in C5, three
menu ids + their dispatch arms in C3.

## DS-028 — the shell's identity and memory: title, history, recents, the inert-entry rule (FR-027 / FR-030 / FR-031 / FR-032 / FR-033 / FR-034, decided)

**Decision — four shell-side mechanisms behind ONE seam.** `pipeline::present`
is already the single place every presentation (open, drop, argv, refresh,
watcher, close, rejected drop) passes through: the state transition runs
there, then the payload is staged. This decision hangs **two more
view-side-effects on that same seam** so all four cannot drift apart:

```text
present(app, transition, payload) =
    lock → note? → transition(&mut shell) → title = shell.title()   // NEW (item 1)
                                        → sync_file_menu(record, shell)  // NEW (items 11/12/16/23)
                              → stage(payload) → emit | hold
```

1. **Window title (item 1) — `Window::set_title` at the transition.**
   `shell.title()` derives from state: `Document { path }` ⇒
   `"{file_name} - MarkdownViewer"` (the file **name** only — never the full
   path; the format is this stage's, the floor FR-027's: the name present and
   correct), `Empty` **and** `Unreadable` ⇒ `MarkdownViewer` (no document is
   displayed in either — FR-027's rule, and a failed open must not title a
   document that never appeared). The call is `tauri-2.12.7/src/window/mod.rs:1863`
   `pub fn set_title(&self, title: &str)` — **Rust-side**, so the ACL does not
   apply (capabilities gate frontend IPC only — DS-014's own words): **no
   message, no capability**, the same class as the fullscreen toggle's menu
   route. An `Err` is logged where it happens and ends the write (W10's error
   row). `APP_TITLE` is one constant, pinned against `tauri.conf.json`'s
   window `title` ("MarkdownViewer", `:16`) by a command-4 config-pin test on
   the existing `read_json_config` helper, so the two spellings cannot drift.
2. **Back history (item 12) — `ShellState.history: Vec<PathBuf>`, session
   only.** The departure is recorded by ONE rule at the intake seam, not
   scattered: `ShellState::note_departure(incoming: Option<&Path>)` pushes
   `current_path()` when it is `Some(from)` and `incoming != Some(from)` —
   called by `run_open` (every caller: dialog, argv, drop, link, recents,
   refresh, watcher — the same-path refresh/watcher cases therefore push
   **nothing**, which is exactly the rule) and by the rejected-drop path.
   Back pops: `pipeline::open_back(target)` runs the one open pipeline with a
   **Keep** history mode (no departure note), so stepping back never grows the
   stack; a subsequent navigation from the stepped-to document pushes again.
   `close_document` (item 23) runs **no** departure note — FR-032: closing is
   display state, "the history survives". Full session depth, **no cap** (the
   depth rule FR-031 fixes is itself the bound; inventing a number here would
   be a new number for nothing), never persisted (FR-031: a relaunch starts
   with no history), paths never cross (FR-031's headless pin).
3. **Recent files (item 11) — a session copy in `settings` + the record's
   fourth key.** `settings` keeps `recent: Vec<String>` beside its skin/layout
   session copies; `open_succeeded` records the presented path (`retain` →
   `insert(0, …)` → `truncate(RECENT_CAP)` — **cap 10, this stage's figure**,
   FR-030 delegates it: "a fixed small bound is the requirement, and this
   document invents no number for it") and writes the record through the
   existing `store_view_settings` motion (write-on-change, no quit hook).
   The record widens `#[serde(default)] recent: Vec<String>` — old records
   read fine, the write side emits the key only when the list is non-empty.
   Paths are stored as **lossy strings** (`to_string_lossy`), because serde's
   `PathBuf` refuses non-UTF-8 on the wire and one such path must never make
   the whole record unwritable (the write would fail-log forever): picking a
   lossy entry later re-enters the ordinary open path and lands in FR-006's
   visible error if the bytes do not resolve — disclosed, and covered by
   FR-030's own dead-entry rule ("IF an entry's file has since become
   unavailable, THEN FR-006 applies unchanged").
4. **The inert-entry rule — one rule for Back, Close, Properties.** An entry
   whose referent does not exist is **disabled**, never a no-op: Back with an
   empty history, Close and Properties with no document. The enable flags are
   *computed at build time* by the same `sync_file_menu` call that runs on
   the same seam as the state itself, so they cannot go stale between calls —
   the DS-021 desync class cannot bite (unlike fullscreen, which a chord can
   change behind the menu's back, **every state change here happens inside
   `present`, shell-side, in one process**: the menu is rebuilt from the
   state it describes). Requirements allows "disabled or no-op, design's
   choice" for all three; disabled is chosen for all three so the menu reads
   true before the owner can click.

**The two About-pattern dialogs (items 16/17) extend DS-024, no new DS id.**
`show_properties`: shell-side, `app.dialog().message(…).title(…).show(|_| {})`
— the async form DS-024 pins — over `std::fs::metadata(path)` (read-only;
C-003 stands). Text (this stage's formatting, requirements' floor is the
three facts):

```text
Name:      basic.md
Size:      12604 bytes (12.3 KiB)
Modified:  2026-11-29 10:58:12
```

The byte count is the primary figure (AC-041 reads "a size equal to the
file's byte size"), the KiB figure is beside it; the timestamp is **local
time, second precision** — formatted with `chrono`, which enters `src-tauri`
as a **new direct dependency** in O9's one motion: it is already in
`Cargo.lock` transitively, `MIT` / `Apache-2.0` are ids 1–2 of deny.toml's
sixteen (so **no license-id change**), and DS-024's credits machinery is what
keeps it honest (gate 6's freshness check re-generates `credits.txt` and
would fail on a manifest edit without a regeneration). The rejected
alternative is stated so it stays refused: a hand-rolled UTC formatter needs
no dependency but prints a time that differs from what every desktop file
manager shows on any machine with a UTC offset — AC-041's "matching what the
filesystem reports" would fail by exactly that offset. The path boundary
holds in the literal sense: whatever of the path shows, the *shell* shows it
in a *native dialog*; nothing enters a payload (FR-033's own words).
`show_shortcuts`: the same dialog call over one `const SHORTCUTS_HELP: &str`
(static text, no page involvement) — content, floors and truth pin in item 17.

**Storage accounting, stated where it changes (this decision re-derives four
of this file's own claims — each old text quoted at its site):** the
remembered set becomes FR-025's **five kinds** — `skin`, `layout`, `recent`
in the shell record; `zoom`, `positions` in the page's `localStorage` — so
the Scope guard's "three values", DS-020's "two enum strings only — no path",
C3's record bullet and W17's "set three values" are re-derived *in this
round's edits* (old → new at each site). The record's **no-path** claim does
not die: it narrows to what requirements itself wrote — recents carry "paths
and nothing else … no document content, no file bytes" (FR-030) while
**content, window geometry, window state, find state, fit-width and history
stay out of every store** (SW-007's narrowing, now naming five records).
**Crossing accounting:** zero messages, zero capabilities (every call above
is Rust-side), six commands, no eval, no new number (the cap 10 and the 20-entry
position bound are storage bounds, not budgets), **one new direct
dependency** (`chrono`, O9 one motion) — the round's only tree growth.

## DS-029 — the page's chrome and position layer: TOC + go-to, the A4 n/m control, the zoom readout, the content-hash position store (FR-029 / FR-036 / FR-019 / FR-018 / FR-025, decided)

Four page-side surfaces over one rule: **everything below lives in C5, crosses
nothing, and grows no capability** (requirements' own accounting for each).
They share one chrome: `#mv-chrome` (already print-hidden as a whole by
W16's stylesheet — the new chrome children inherit that treatment), one
mounting rule (the `mountFindChrome` pattern: static markup, wired at module
load), and one input seam (the existing scroll listener + the delegated click
handler).

1. **TOC pane (item 10) — a fixed left drawer, closed by default, one body
   attribute.** Static `<aside id="mv-toc">` + a toggle `<button>` inside
   `#mv-chrome` (page-side, so FR-017's menu enumeration stays literally
   complete — no menu entry is invented for it); `body[data-mv-toc]` drives
   both the drawer's translate-in and `#mv-document { margin-left: … }` (the
   push), on the `data-mv-a4` precedent T-063 established (attribute
   selectors, never `:has()`, at Q-001's floors). **Starts closed**, so the
   default render and AC-024's static leg do not move; the toggle button and
   the two other new controls below change the *chrome*, which is absorbed by
   the committed baseline's **test-stage re-capture** (DS-023 (b)'s tool,
   never a gate command — disclosed once for the round). Derivation runs at
   `present`'s post-swap phase: `root.querySelectorAll("h1,h2,h3,h4,h5,h6")`
   → `{text, level, element}` records — **element references, not ids**
   (FR-029's variant, quoted: "it picks the heading ELEMENT out of the
   presented DOM and moves the view to it — so this feature needs **no heading
   ids and no slugger** … for THIS consumer the Scope fence stays exactly
   shut"); node references survive DS-025's move-only passes, so pagination
   never invalidates the list. Choosing an entry scrolls by element-view —
   reusing find's `scrollByMargin(rect)` helper (sticky chrome clearance for
   free). An empty list is rendered as an empty pane (FR-029: "never an
   error"). Permitted extras **not taken this round**: an active-entry
   highlight (a scroll observer and a new rendering surface above the floor)
   — recorded so the choice is visible.
2. **Go-to-heading (item 25) — the TOC pane's filter, jumping BY ID.** A
   filter input at the top of the open pane: typing filters the derived list
   (case-insensitive substring), Enter takes the first match, a click takes
   the chosen one. The jump resolves `document.getElementById(entry.element.id)`
   and scrolls to that target — **the id is the mechanism**, which is exactly
   what keeps FR-036's consumer statement true ("the consumers that justify
   this lift are exactly two — item 14 … and item 25"); the TOC's own entry
   selection stays element-view (FR-029's fixed variant — two paths to the
   same heading, each using the mechanism its requirement fixed). A missing
   id (never, post-FR-036) falls back to the element scroll with one log line
   — no invented UI (Q-006). **No menu entry**, so FR-017's completeness
   claim is untouched (the flag FR-036 carries for the menu fork: "in the last
   case that entry joins FR-017's enumerated set" — not our branch).
3. **A4 page-position control (item 9) — one derivation function, three
   triggers.** `<span id="mv-pagepos">` in `#mv-chrome`, holding a number
   input and a `/ m` total; visible **only while an A4 mode is active AND a
   document is presented** (`body[data-mv-a4]` ∩ not `mv-empty` — infinite
   gains nothing, and the empty view shows no page furniture). `m` =
   `#mv-document .mv-page` count; `n` = the sheet whose rect contains the
   viewport's leading edge — one `sheetAtLeadingEdge()` read from rects
   (`getBoundingClientRect().top <= 0 < …bottom`, so it is correct under CSS
   `zoom`), called from the **existing** scroll listener (rAF-coalesced by
   the same dedupe flag find uses), from the paginator's `onPass` hook, and
   from go-to — **one derivation, so readout, keys and scroll are coherent by
   construction** (FR-019's flagged interplay with FR-028, answered here).
   Go-to: Enter/change on the input clamps to `1..m` (**clamp**, this stage's
   pick over "visibly refused": one rule, no new error surface — FR-019
   allows either) and `scrollIntoView({block:"start"})`s that sheet, after
   which the scroll listener re-derives `n`. While the input has focus the
   scroll updates do **not** overwrite the user's typing (the derived value
   is written back on blur) — a detail the oracle's reading of "the readout
   SHALL read that number" needs to stay true.
4. **Zoom readout (item 19) — one line in `applyZoom`.** `<span id="mv-zoom">`
   in `#mv-chrome`, **always visible, always page-side**: `applyZoom()` is
   the single function every zoom change passes (chords, wheel, menu relay),
   so "updating with every zoom change (chord, wheel or menu alike)" and
   "reading exactly 100 % after Reset" hold by construction; the module-load
   `restoreZoom(); applyZoom();` pair sets the launch value before any
   content. No timer, no fade (a timeout would be a new number — DS-021's
   ruling applied), and **no shell copy**: FR-018's rule is honored, not
   reopened — "the scale never crosses out of the page … DS-022 … is honored
   by this item" — so the menu construction still carries no zoom figure
   (the existing headless pin stays green).
5. **The content-hash position store (item 15) — `localStorage["positions"]`.**
   - **Key = a digest of the presented content, never a path** (requirements'
     correction, quoted: "the fenceless variant is CONTENT-HASH KEYED (not the
     path) or it becomes a flagged crossing"). Concretely: **FNV-1a 64-bit**
     over the presented `payload.html` UTF-8 bytes, lowercase hex (16 chars),
     computed **in the page** — hand-rolled, ~15 lines, no dependency, no
     secure-context question (this design deliberately does not reach for
     `crypto.subtle`, whose availability rides the origin-trust rules of the
     webview's custom protocol [known: Web Crypto is secure-context-gated]);
     the algorithm is fixed by definition, so the key is stable across
     versions and machines.
   - **Value:** `{"<hex>": {"offset": <px>, "max": <scrollHeight px>,
     "layout": "infinite"|"a4_portrait"|"a4_landscape"}}` — `offset` alone
     cannot be re-seated after a layout change, so the record carries the
     span it was measured against. **Bound: 20 entries**, evicted
     least-recently-written (a storage bound, not a budget — disclosed as
     this stage's figure). A record the app did not write (off the shape,
     non-numeric) is dropped with one log line, the `restoreZoom` precedent
     (W14 step 4).
   - **Write:** on `scroll`, coalesced to **at most one `localStorage` write
     per animation frame** (the dirty-flag pattern the overlay redraw already
     uses — no timer, no interval, no new number), which records the current
     offset, span and layout. Exposure disclosed: a hard kill can lose the
     frame in flight (contrast: the shell record writes on the change itself,
     so *it* loses nothing); a normal quit, a switch, a close and a mode flip
     all fire scroll/anchor events that land the write.
   - **Read:** once, in `present`'s document arm, after the swap: digest →
     lookup → miss ⇒ **top** (requirements: "a hash MISS — the document
     changed since — opens at the top, so a stale position from an older
     version of a file can never misplace the reader") → hit ⇒ set a *pending
     restore* applied exactly once by `applyPendingRestore()` at the next
     final-geometry point: the post-present double-rAF, and — A4 only — the
     first completed pagination pass (`onPass` while pending; whichever runs
     first clears the flag, so a re-split can never race it). Same layout ⇒
     exact `offset`; different layout ⇒ proportional (`offset / max` × the
     new span). The two refused roads stay refused in requirements' own words:
     a path-keyed page store is the crossing it corrected away, and a
     content-adjacent shell store puts document-derived state on the wrong
     side of the no-path boundary.
   - **Accounting:** zero messages, zero capabilities, no dependency, no new
     number; this is FR-025's fifth remembered kind and the page's second
     `localStorage` key — **nothing else** persists.

**Rejected for this layer (kept on the record):** putting the readout, the
n/m control or the TOC in the **shell's menus** — each would cost either a
webview→shell report (a sixth message: scale, sheet index) or a menu
enumeration FR-017 fixed as complete; the page already owns all three of these values (scale, sheet index, heading list).

## DS-030 — the O36 input layer: Esc priority, F3/Ctrl+G, per-mode nav keys, Ctrl+wheel, selection prefill (FR-016 / FR-012 / FR-028 / FR-018, decided)

One decision governs the layer: **the page's `document`-level keydown handler
(`onDocumentKeyDown`, render-surface) is the single decision point for every
key whose answer depends on page state; the bridge keeps exactly one keydown
lane (its existing chords) and is reached from render-surface only through a
DOM CustomEvent (DS-007's pattern, third use).** Concretely:

1. **Esc priority — three seams, one order (item 2).** Requirements' rule,
   quoted: "**Esc closes the find bar first, fullscreen second** — WHILE the
   find bar is open while fullscreen, Esc SHALL close the find bar and the
   window SHALL STAY fullscreen (first press); WHEN no find bar is open, Esc
   SHALL exit fullscreen (next press)."
   - *Seam 1 (existing, gains one line):* the query box's `onQueryKeyDown`
     keeps `Escape → closeFind()` and gains `event.stopPropagation()` — the
     press is consumed where the focus is, so it never reaches seam 2. This
     is the ordering guarantee: without it, seam 2 would read
     `findState.open === false` *after* seam 1 closed the bar and would exit
     fullscreen on the **first** press — the priority rule's exact failure.
   - *Seam 2 (new, in `onDocumentKeyDown`):* `Escape` ⇒ if
     `findState.open` → `closeFind()` + `preventDefault()` (bar first,
     whatever had focus — the document-level listener sees every target that
     bubbles); else → `document.dispatchEvent("mv:escape")`. No window state
     lives in the page: it does not know and need not know.
   - *Seam 3 (new, bridge):* `mv:escape` listener → `isFullscreen()` → true
     ⇒ `setFullscreen(false)` (logged by the arm's own convention), false ⇒
     no-op. So windowed Esc closes the find bar and nothing else (FR-012's
     binding), and the exit rides the **already-granted**
     `core:window:allow-set-fullscreen` — "no new message, no new capability"
     (FR-016's own accounting).
   - The C6 allowed-surface list gains one line: `document listener for
     "mv:escape"`. No second export, no import change (the window API stays
     bridge-side — D4/D5 literal).
2. **F3 / Ctrl+G reuse `moveCurrent` / `openFind` verbatim (item 3).** New
   arms in `onDocumentKeyDown`: `F3` (no modifier) or exactly-one-of
   Ctrl/Cmd + `g` ⇒ `preventDefault()`; `findState.query === ""` ⇒
   `openFind()` ("the reflex reaches the feature rather than dying
   silently"), else ⇒ `moveCurrent(1)` — the **same function** the bar's
   Next button and Enter call, so "the SAME match set, count, document order
   and wrap-around … with the indication moving exactly as next/previous
   does" is true by construction rather than by re-implementation. Honest
   consequence, stated: `closeFind()` cleared the overlay, so a step with the
   bar closed lands the view on each match (observable) while the highlight
   boxes redraw only when the bar is open — reopening shows the count
   advanced, exactly FR-012's oracle. The arms sit at `document` level, so
   they fire with the query box focused too (bubbling), and `g`/F3 are
   unclaimed elsewhere (no keydown matches two handlers — the bridge's own
   rule).
   **Platform exposure, quoted, never assumed:** WebView2's browser
   accelerators are **on** in this app — wry's
   `PlatformSpecificWebViewAttributes` default is `browser_accelerator_keys:
   true, // This is WebView2's default behavior` (`wry-0.57.4/lib.rs:1772`)
   and tauri exposes no switch for it (no `browser_accelerator_keys` token
   anywhere in `tauri-2.12.7` — verified this round), and Microsoft's list
   [known: *Differences between Microsoft Edge and WebView2*, "Shortcuts
   turned off if AcceleratorEnabled is False"] names **Find Next `Ctrl+G`
   and `F3`** among the browser-side accelerators. Whether they reach the
   page's keydown on each target is therefore a probe datum (item 3's
   owner-run legs are exactly this); the evidence in hand is that the *same
   class's* Ctrl+F / Ctrl+P / F5 arms demonstrably fire on the reference
   machine (AC-017 / AC-025 / AC-026's accepted owner-run rounds). If a chord
   proves swallowed on a target, that is a finding carried **up** (a fix
   would need wry's `with_browser_accelerator_keys(false)`, which tauri does
   not surface — an architecture-shaped ask, recorded, never a silent skip).
3. **Nav keys, judged per mode (item 8) — one arm set, one guard, one rule
   against the double scroll.** New arms in `onDocumentKeyDown`, each
   `preventDefault()`ed **when handled** (that is the whole double-scroll
   judgment: a key this design handles never also runs its native default, so
   the view can move once — "a paged view whose Page key does not turn the
   page is exactly the break this fixes" cannot become a page-key-plus-sheet
   double move):
   - `Home` / `Ctrl+Home` ⇒ top; `End` / `Ctrl+End` ⇒ bottom (both modes);
   - `PageDown` / `PageUp` in an A4 mode ⇒ one **sheet**: the next/previous
     `.mv-page` after `sheetAtLeadingEdge()`, clamped at the edges — **this
     arm ships unconditionally** (native Page keys deliver a *screenful*, and
     FR-028 rules a *sheet*: no probe can change that verdict);
   - `PageDown` / `PageUp` in Infinite ⇒ one screenful (`scrollBy(0,
     innerHeight)`), *if* the probe shows native fall-through does not
     already deliver FR-028's screenful rule there.
   - Guard: arms return untouched when `event.target` is an input / textarea
     / contentEditable (the find query, the TOC filter and the n/m input own
     their caret and selection semantics); no Shift/Alt combos are claimed
     (Shift+PageUp remains native selection-extension territory).
   - The **probe matrix decides the other four arms**, not their correctness:
     requirements' own split — "Where native delivers the ruled outcome,
     nothing is built; where a mode swallows the keys, a frontend keydown
     handler supplies the move … which path delivered it is recorded, never
     assumed". The spec above is complete so any subset can ship without a
     second design round.
4. **Ctrl+wheel through ONE zoom system (item 7) — registry quote in hand.**
   A `wheel` listener registered at module load with `{passive: false}`:
   `ctrlKey || metaKey` ⇒ `preventDefault()` + `stepZoom(±1)`; otherwise
   return (plain wheel scrolls, untouched). Design's figure: **one wheel
   event with Ctrl held = one zoom step** — the reference platform (Chromium)
   delivers one event per notch [estimate, the probe's datum]; if a target
   delivers a burst per physical notch, the documented fallback is signed
   accumulation to a 100-unit threshold (a mechanism constant, not a budget —
   disclosed either way, since FR-018 delegates exactly these figures to this
   stage). The one-zoom ruling keeps its oracle satisfiable because the
   *native* half is **off by construction on Windows**, quoted from the local
   registry: wry writes
   `settings.SetIsZoomControlEnabled(attributes.zoom_hotkeys_enabled)?;`
   (`wry-0.57.4/src/webview2/mod.rs:684`) and `zoom_hotkeys_enabled`
   defaults to `false` in both `tauri-runtime-2.12.4/src/webview.rs:533` and
   the window config's default (`tauri-utils-2.10.4/src/config.rs:2456`),
   with no key in our `tauri.conf.json` [measured] — and Microsoft's semantics
   for that setting are explicit [known: `CoreWebView2Settings.IsZoomControlEnabled`
   — "When disabled, the user is not able to zoom using Ctrl++, Ctrl+-, or
   Ctrl+mouse wheel"]. So on Windows the page's listener is the *only* zoom a
   wheel can reach, and **Ctrl+0 after wheel activity restores exactly the
   pre-wheel default** (`resetZoom` → `zoom: 1`) because no second scale ever
   acted. Honest limit, stated: wry's sibling knob is
   `with_hotkeys_zoom`'s "**macOS / Linux / Android / iOS**: Unsupported"
   (`wry-0.57.4/lib.rs`, the doc above `with_hotkeys_zoom`) — so on those
   targets this design controls only its own `preventDefault` + steps; if a
   platform still zooms natively, the Ctrl+0-after-wheel oracle fails and the
   finding carries up (never a silent second scale).
5. **Selection prefill lives inside `openFind()` (item 20).** `openFind()`
   first reads `window.getSelection()`; a **non-empty** selection becomes the
   query (set the input, then the existing `recomputeMatches()` — "as if it
   had been typed", every FR-012 rule unchanged); empty or no selection ⇒ the
   reader's query is untouched ("prefill never clears a query the reader
   chose"). Because both triggers (Ctrl+F and Edit → Find, item 5) enter
   through this one function, the convenience route behaves identically from
   either — one implementation, two triggers (requirements only *requires*
   the chord leg; extending it to the menu route is this stage's choice,
   disclosed, and it cannot clear a chosen query).

**Layer accounting:** zero messages (only the already-counted
`write_clipboard`-class DOM events move inside the page), zero capabilities
(the fullscreen exit rides the granted entry), no dependency, no new number,
no store key.

## DS-031 - tabs: the tab-set state, the strip, `tab_action`'s spelling, per-tab scoping (O41 / FR-038 / AR-4, decided)

**Context.** FR-038 (T-092) states WHAT: opens land as new active tabs, links
navigate the active tab in place, per-tab path/watch/scroll, SESSION-level
history, the five-kind persistence set untouched, active-tab vs app-level
scoping. AR-4 (T-095) granted the contract: `tab_action` (wire
`tab_action`, `{ action: "activate" | "close", tab: <ordinal> }`) as the
EIGHTH message; `render` grows the TAB LIST (labels = file names ONLY,
never paths); the shell owns the set. This row picks the mechanisms —
nothing here re-opens a granted WHAT.

### (a) The tab set — `TabRecord` and `ShellState`'s shape

- `struct TabRecord { path: PathBuf, watch: Option<WatchHandle>, label:
  String /* file_name() only, AR-4's bound */, presented: ...the state the
  present step already holds per document..., scroll_y: f64 /* session,
  saved on swap-out */ }`.
- `ShellState.tabs: Vec<TabRecord>` + `active: usize`. The ORDINAL is the
  Vec index, stable for the session (ordinals never reuse while a tab
  lives); it is a display id — it never serializes to disk and never
  becomes a path.
- `history: Vec<PathBuf>` UNCHANGED in form. `note_departure` gains its
  tab-aware callers: an OPEN pushes the previously active tab's path; a
  LINK-FOLLOW pushes the navigating tab's old path; a tab CLICK /
  activation pushes NOTHING (FR-031/FR-038(a) — clicks are not opens).
- Empty state: `tabs` EMPTY **is** today's `Empty` (strip hidden, title =
  app name); the strip renders whenever `tabs.len() >= 1` (one tab shows
  one strip entry — consistent affordance, its close button live: closing
  the last tab returns to `Empty`, exactly FR-032).
- Dedupe: every open route resolves its path FIRST (T-077's absolute
  resolve), then `tabs.position(path)` — a hit means ACTIVATE (shell-side
  state change + title; the page swaps locally and is told by the next
  payload's active flag). A shell-initiated activation emits NO
  `tab_action` (that wire is webview→shell only) and no render echo.

### (b) The strip (page DOM) and the swap

- One row above `#mv-document`: `#mv-tabs`, one button per tab:
  `data-tab="<ordinal>"`, label text, active class, a close `×`.
- Body click → the page swaps the display IMMEDIATELY (its per-tab
  content store already holds that tab's last presented content) and
  emits `tab_action {activate, ordinal}`; the shell updates `active` and
  FR-027's title. NO render echo for an activation — the payload's
  `active` flag is the tiebreaker on races (a concurrent watcher render
  arrives with its own active flag; the payload wins — one truth: the
  shell's).
- `×` click → emits `tab_action {close, ordinal}`; the page does NOT
  remove the tab optimistically. Removal happens with the next `render`
  carrying the reduced list — single source of truth, no split-brain;
  the local round trip keeps the feedback sub-frame.
- Per-tab content: the page keeps its last presented content per ordinal
  (needed for the instant swap and for background tabs to display what
  they hold). DISCLOSED honestly against NFR-MEM-001: that bound's
  premise is ONE open document (the 10 MB fixture in a single tab);
  k tabs holding the same large file is k× the content. NO new number is
  invented here — the test stage re-measures with a stated multi-tab
  scenario against the EXISTING 1,600 MiB bound, and a breach escalates
  by the bound's own rule (requirements, never a fudge).
- Scroll per tab: saved on swap-out, restored on swap-in, session-only
  (the tab set does not persist — FR-038(b), so nothing writes).

### (c) `tab_action` spelling (AR-4 applied)

- Rust: `pub enum TabActionKind { Activate, Close }`
  `#[serde(rename_all = "snake_case")]`; `pub struct TabAction { pub
  action: TabActionKind, pub tab: u32 }`; `WebviewToShell::TabAction(...)`
  with `#[serde(rename = "tab_action")]`. Canonical sample:
  `{"tab_action":{"action":"activate","tab":1}}`.
- TS mirror: arm `{ tab_action: TabAction }`,
  `type TabAction = { action: "activate" | "close"; tab: number }`.
- Round-trip movement (inside command 4, AR-4 criterion (iv)): +2 accept
  samples (one per action value), +1 vocabulary reject pair
  (`action: "nonsense"` on each mirror, `tab` valid) — the implementation
  census lands these deltas and the row's endpoint sentences in ONE
  motion with the code.
- Guards: the shell checks `tab < tabs.len()` — out of range is LOGGED
  and ignored (every non-success logged where it happens); `close` runs
  the one `close_tab(i)` primitive; Ctrl+W and File → Close run
  `close_tab(active)`; the strip runs `close_tab(i)` — one primitive,
  three routes (AR-4's ruling 3).

### (d) Route mechanics (FR-038(c) implemented)

- **Open** (dialog, drop, recent, argv, association, warm forward —
  link-follows are NOT here): intake → absolute resolve (existing
  seams) → dedupe/activate → else push `TabRecord` + arm its watch →
  active = new → `render` (tab list + its content) + title.
- **Link navigation** (FR-022): resolve against the source dir (DS-015
  unchanged) → the ACTIVE tab's record swaps content/path/watch (the old
  watch drops — the restated rule) → history push (old path) → `render`.
- **Back**: pop history → path → dedupe/activate or open-as-tab
  (FR-031 as amended) → `render`; an empty history stays inert.
- **`close_tab(i)`**: drop watch i → remove record → active := the tab
  that slid into index i, or the new last tab → empty ⇒ DS-027's `empty`
  arm + app-name title; history untouched (FR-032).
- **Watcher event for path p**: locate tab i → re-read → re-parse →
  `render` carrying tab i's fresh content (active flag unchanged — a
  background refresh NEVER switches the active tab, FR-038(a)).

### (e) Per-tab vs app-level, mechanically (FR-038(d))

Find resets on active change (its index belongs to the presented
content); Print prints the active tab's `#mv-document` — **`#mv-tabs`
joins DS-019's print-hidden chrome list**; TOC/Properties/Reload act on
the active tab; skins/layout/zoom/fullscreen stay app-level — DS-012,
DS-016, DS-017, DS-021 untouched. DS-028's title rule re-pointed: the
title derives from the ACTIVE tab's label (same `file_name()`-only pin,
same single seam: the render apply).

### (f) Count ledger after AR-4 (this document, audited this round)

The message-set declaration in the Components section carries the new
EIGHT tier (amended in this round, quoted old → new there). Audit of
this document's 53 `seven` hits, dispositioned by class: (i) gate
vocabulary ("seventh command" ×10) — not a message count, untouched;
(ii) round-trip sample vocabulary ("seven Node rejects / nine Rust
closed-set asserts" ×12) — reject/assert counts, untouched; (iii) dated
AR-3-era records (the FIVE→SEVEN grant texts, "seven granted at
`26bbdc2`, unbuilt", the per-endpoint row sentences) — kept as records;
(iv) source-line trivia ("seven lines later") — untouched; (v) CURRENT
count claims — the message-set declaration, amended above. No current
count text in this document now contradicts AR-4's eight.

**Implementation work order (one motion):** `ipc-contract/src/lib.rs`
(variant + doc line + samples) → `frontend/contract/messages.ts` (mirror)
→ `src-tauri/src/state.rs` (tabs, active, close_tab, history callers) →
`src-tauri/src/main.rs` (routes, title, menu dispatch, `tab_action`
handler) → `src-tauri/src/pipeline.rs` (present step carries the tab
list) → `watcher` use (N handles) → `frontend/render-surface` (strip +
per-tab store + swap) → `frontend/bridge` (`tab_action` arm) → gate
census re-run; `tools/verify.mjs` untouched (counts move inside command
4). Traceability: FR-038 (a)-(d), AR-4 rulings 1-3, AC-046's legs.

## DS-032 - the tab-hover tooltip: `TabInfo.path` spelling, the title attribute, and the never-store page rule (O42 / FR-039 / AR-5, decided)

**Context.** FR-039 (requirements, T-102) states WHAT: hovering an open tab
shows that document's FULL PATH as a popup. AR-5 (T-105) granted the
SHAPE: `TabInfo` gains a path display field (wire `path`) inside the
granted `render` channel, guarded - display-only, never stored, never in
`tab_action`/history/storage, optional on the wire, shell-derived. This
row picks the mechanism.

### (a) The field's spelling and the sample arithmetic

- Rust: `pub path: Option<String>` on `TabInfo`, with
  `#[serde(default, skip_serializing_if = "Option::is_none")]`.
  **JUDGED: Option over a required field** - three reasons: AR-5's guard
  says *optional on the wire* (absent = no tooltip, never an error); the
  pre-O42 tabs sample then keeps byte-identical round-trip (one motion,
  no reshaping of existing accepts); and the shell ALWAYS writes `Some`
  (`tab_infos` derives it from `TabEntry.path`), so absence on a real
  state delivery is a bug the round-trip would see, not a case to invent.
- TS mirror: `path?: string` on `TabInfo`; the check is
  `hasOwn("path") -> typeof === "string"` else fail (a non-string fails
  closed, AR-5's (ii)).
- Samples: existing `RENDER_TABS` (no `path`) STAYS an accept; NEW
  `RENDER_TABS_PATH` = the same list with
  `"path":"<dir>/…/b.md"`-style strings (both entries) joins it -> **24
  accepts / 12 Node rejects / 14 Rust asserts** (census row updated in
  the same motion below; BAD_TABS unchanged - it fails on missing
  `label`/`active`, `path` being optional).

### (b) The tooltip mechanism (page side)

- `render-surface.applyTabs` sets the `title` attribute on the strip
  entry's body button from `tab.path` - the NATIVE hover popup: zero
  listeners, zero timers, zero DOM beyond the attribute; an absent/empty
  field sets NO attribute (`removeAttribute` path), so a tooltip never
  shows an empty string.
- **The never-store rule, stated here as page discipline:** the string
  goes to the DOM attribute and nowhere else - this module keeps no
  variable of it beyond the attribute write, no `localStorage` key, no
  object field (FR-039's "display, not state"; AR-5 guard (1); the
  reading-position store's digest-key rule is untouched).

### (c) The shell derivation

- `ShellState::tab_infos` fills `path: Some(entry.path.to_string_lossy().into_owned())`
  at the presentation seam - the shell's own tab state, derived once per
  delivery, never read back (AR-5 guard (4)); `label` stays
  `file_name()` (AR-4's label rule, unchanged); ordinals unchanged.

### (d) This document's no-path prose, bounded (the ledger)

The universal payload claims were amended where they stood current
(this round): the retry-payload pairs ("it holds" / "and holds") now
carry the AR-5 bound; the link-route claim reads "throughout THIS
route". Everything mechanism-scoped remains true as written: the settings
record and the position store never carry a path (storage - FR-039 is
display), the dialog/retry/nav paths stay shell-side, the title stays
name-only, `tab_action` stays ordinal-only. Counts: no ninth message
anywhere; EIGHT stands.

**Implementation work order (one motion):** `ipc-contract/src/lib.rs`
(TabInfo.path + RENDER_TABS_PATH + count texts 23->24) ->
`frontend/contract/messages.ts` (optional string check) ->
`src-tauri/src/state.rs` (`tab_infos` fills path; a unit pins name+path
and the no-separator claim for the label) ->
`frontend/render-surface/render-surface.ts` (`title` in applyTabs) ->
census row (this round's line) -> gate census re-run; `tools/verify.mjs`
untouched. Traceability: FR-039/AC-047, AR-5's four guards.

## DS-033 - File → Exit: the entry, the arm, and the pins (O43 / FR-040, decided)

**Context.** FR-040 (requirements, T-112) states WHAT: File → Exit quits the
application (clean exit, window closes, nothing written), no chord text,
separator placement, always enabled. AR round (T-115) affirmed NOTHING to
grant — the arm is shell-side menu machinery, EIGHT messages unchanged, no
capability, no dependency. This row picks the mechanism.

### (a) The entry

- `MenuItem::with_id(app, "exit", "Exit", true, None::<&str>)` — id
  `exit`, label plain **Exit** (NO chord text: Alt+F4 stays the operating
  system's quit chord and the label rule — chord-as-text or nothing — is
  unchanged), always `enabled: true` (nothing document-state gates a quit;
  `sync_file_menu` is untouched — its Close/Back/Properties gates keep
  their own state rules).
- Placement: after `properties_item`, behind a
  `PredefinedMenuItem::separator` added beside `file_nav_separator` — the
  convention every native menu follows (quit last, separated from the
  document commands).

### (b) The arm

- `MenuAction::Exit` variant; the id map gains `"exit" => Some(MenuAction::Exit)`
  (one route, the completeness test's rule); the dispatch arm runs
  `app.exit(0)` — Tauri's own `AppHandle::exit`, the shell's own edge:
  no message (EIGHT stands), no capability (two entries stand), no
  dependency, nothing written (C-003 — the view-settings record's writes
  already happened at their own seams). The arm has no error path to log:
  a quit either happens or the framework says why (logged).

### (c) The pins that move (same motion)

- `menu_source_declares_the_drawing_leaf_for_leaf`: the leaf list gains
  the exit entry (id + label), still leaf-for-leaf.
- `every_menu_id_routes_to_exactly_one_action`: the map gains
  `"exit"`; the "unknown menu id is ignored" twin stays.
- The File-menu label pins: Exit's label asserts as PLAIN (no `\t` chord
  text — the only File entry without one beside Properties, which is
  likewise chord-less).
- No frontend file moves (the menu is native; the page never learns of
  quits). EIGHT messages, two capabilities, six commands — all stand.

### (d) Relationship rows restated (the pair, both directions)

Close (FR-032) = the document closes, the window STAYS; Exit (FR-040) =
the application quits, the window goes WITH it. Neither implies the
other; the pre-O43 judgment ("Exit needs nothing from us") is superseded
at requirements (quoted there) and bounded here at architecture (quoted
in its round). Requirements' AC-048 owns the quit observables.

**Implementation work order (one motion):** `main.rs` only — the entry +
separator in `build_open_menu`, the variant + id map + dispatch arm, and
the three pin updates. Traceability: FR-040/AC-048, the affirm round.

## DS-034 - document images + the remote-content security setting: the asset route, the remote carrier (AR-6a), the setting (O44 / FR-041 + FR-042 / AR-6 as amended, decided)

**Context.** FR-041/FR-042 state WHAT (local images always; remote per the
security setting, default blocked); AR-6 granted the shapes (the
document-scoped read-only route; the remote carrier - granted
shell-mediated, AMENDED BY AR-6a to the OS webview's own network stack,
NO crate; the sixth remembered kind). This row picks the mechanism.

### (a) The route and the src rewrite

- The shell registers the custom protocol **`mv-asset:///<name>`**: the
  shell resolves `<name>` against the CURRENTLY OPEN document's directory
  (read-only, traversal fail-closed — `..` segments and absolute paths
  fail; a size cap of **10 MiB per file**; served only while that
  document is open). mdcore is untouched: the payload keeps the author's
  `src` verbatim, and **render-surface rewrites** each `img[src]` at
  present — a relative target becomes `mv-asset:///<name>`, an
  already-absolute `mv-asset:` passes through, everything else (remote,
  data:) is governed by (b). The page requests by NAME only — the
  document's location never crosses (AR-6/AR-5's bound).
- Broken/missing file: the route answers 404-class and the `<img>` shows
  its alt text (the browser's own broken affordance — FR-041's "never
  silent" judgment, no invented badge system).

### (b) Remote images (the carrier, AMENDED BY AR-6a - T-133)

- *Superseded, quoted old:* "**Crate: `ureq`** (MIT/Apache-2.0, blocking,
  small - the ureq-class AR-6 ruled), rustls feature for https; joins
  `src-tauri`'s D1 edge; the gate's license/dependency mirrors check it
  in one motion. **Caps (SECURITY caps, set here - not perf envelopes):**
  response size ≤ **10 MiB** (larger: dropped + logged); **timeout 10
  s**; redirects ≤ **5**, http/https only (a redirect to any other scheme
  fails closed); **content-type must start with `image/`** (anything
  else: dropped + logged); no credentials, cookies or identifying
  headers sent."
  *New (from here on):* **NO HTTP crate** - the dependency ruling is
  REFUSED on the gate's own ground (the ureq-class candidates drag
  ring/OpenSSL-class licenses off the approved mirror, or tokio-class
  weight, for a feature whose delivery default never fetches at all).
  The carrier is the OS WEBVIEW's own network stack: while the security
  setting ALLOWS, a remote img keeps its NATIVE https src and the
  webview fetches it (its TLS, its cache, its sandbox - images are
  data, no script can run); while BLOCKED (the delivery default) the
  trusted page strips the src BEFORE any request can exist
  (`removeAttribute` + the `data-mv-blocked` marker) - the strip IS the
  enforcement, at the layer that owns the document. The route (G1)
  serves local bytes; remote bytes never touch it and are never
  disk-cached anywhere.
- **Blocked default:** with the setting enabled (remotes blocked), no
  request exists to invoke (the strip precedes any fetch); the `<img>`
  keeps its alt text and gains a
  `data-mv-blocked` marker (the visible blocked-affordance FR-042 names;
  styling is a one-rule skin variable — design's own sheet).

### (c) The setting

- Settings record gains the sixth key: `remote_images: bool`, **default
  false** (remotes blocked — secure by default), persisted with the
  record (FR-025's sixth kind — the widening requirements stated; the
  record never carries a path: a boolean crosses nothing).
- **UX home (judged): the View menu**, as a checkable entry **"Block
  Remote Images"** (default checked) beside the fit-width toggle — the
  menu's checkable family is the established pattern (fit-width's
  mark/sync machinery reused); a separate Settings surface is the
  T-071-refused preferences class. The mark syncs like fit-width's
  (one seam).
- The arm: flip the record's value, write through the existing
  store-on-select motion, and re-present (a blocked image's placeholder
  swaps to fetched bytes and back — one present, no new message; EIGHT
  stands).

### (d) The never-store rule, restated for images

The route serves bytes; the page keeps no path, no origin record, no
cache of where a document lives (the reading-position store stays
digest-keyed). Nothing about the tooltip/asset mechanism writes to disk
beyond the settings record's own seam (C-003).

### (e) Pins and counts

NO wire growth (the setting and the route are shell/protocol surfaces —
the message count stays EIGHT; the round-trip set is unchanged at 24/12/14).
Pins that move: a route unit (traversal fail-closed, size cap, 404), a
render-surface source pin (the src rewrite + the blocked marker + the
allow passthrough + title/alt handling), the
menu pins (the new checkable entry joins the drawing/label/id pins).
mdcore: untouched (the author's src survives in the payload).

**Implementation work order (one motion, AR-6a-shaped):** `main.rs`
(protocol handler + menu entry + arm + settings key) → `settings.rs`
(sixth key) → `frontend/render-surface` (src rewrite + blocked marker +
title/scroll untouched) → gate census re-run. `tools/verify.mjs`
untouched; NO manifest change and NO mirror change (the dependency is
refused - the manifest grows by no edge).

## DS-035 - link affordances + the anchor-routing fix: the tooltip pass, the viewer context menu, the tab-marker form, the payload anchor (O45 + O46 / FR-043 + FR-044 + AC-053 / AR-7, decided)

**Context.** FR-043/FR-044 state WHAT (hover shows the target; the
viewer's menu replaces the engine's over the document, with a working
"Open in New Tab"); the defect disposition states the two dead link
classes (the owner's live repro: `other.md#section` dies at the gate with
the fragment in the path bytes). AR-7 granted the shapes (the marker
channel's second form; the optional payload `anchor`; no message growth).
This row picks the mechanisms.

### (a) The tooltip pass (FR-043)

- At present, beside the img-rewrite pass: for every `a[href]` WITHOUT a
  `title` attribute, set `title` = the target as written. For a marked
  href (`/__mv_open/?h=<encoded>`) the target is
  `decodeURIComponent(<encoded>)` - the exact inverse of mdcore's
  `encodeURIComponent` marking (DS-015's contract gains its second
  sanctioned reader; a malformed decode falls back to the href verbatim).
  For any other href the value is the href itself. An author title is
  never overwritten (author intent wins - FR-043).
- **AMENDED by O48 (2026-12-13, the owner's color ask): the SAME pass
  classifies every anchor** - marked = local (default link color), a
  scheme-carrying unmarked href = EXTERNAL (the skin's
  `--mv-link-external` tone, the palette's violet family; fragments stay
  default) - and toggles `mv-link-external` accordingly. Display-only;
  the classification uses the marker/scheme split the page already holds.
- Broken/foreign forms need nothing: the pass is total, display-only,
  fetches nothing.

### (b) The viewer context menu + the tab-marker form (FR-044)

- `VIEWER_CONTEXT_MENU` flips to **true** (the O36 row-6 branch-B page
  menu ships: the owner's decree, 2026-12-13 - the engine menu's items
  ("save link as", "more tools", "open link in new window") are inert or
  wrong for a viewer). Over the rendered document: Copy / Select All as
  built, plus a third row, **"Open in New Tab"**, shown ONLY when the
  right-click landed on a marked link; every other right-click outside
  the document is unchanged (the engine menu stays there).
- The row's activation: the remembered marker href swaps its path prefix
  - `/__mv_open/?h=` → `/__mv_open_tab/?h=` - and assigns `location.href`;
  the shell's decision table gains the second path with its own
  `Decision::OpenLocalTab` arm entering `run_open` (the dedupe clause
  FR-002: an already-open target activates its tab). Non-marked anchors
  get no link row (the engine link semantics do not map; FR-044 scopes
  the ask to navigable document-relative links).

### (c) The anchor-routing fix (AC-053)

- links.rs: the marker arm percent-decodes FIRST, splits at the first
  `#`, resolves the path part through the same segment walk (`..`
  fail-closed, leading-`/` roots at the source directory), and carries
  the fragment half on the decision. `Decision::OpenLocal` widens to
  `(PathBuf, Option<String>)`; the new tab form is `OpenLocalTab`.
- pipeline.rs: `run_navigate` (and `run_open` for the tab form) injects
  the fragment into the Document payload's optional `anchor`; the page
  consumes it after the post-swap phase (ids attached, pagination
  settled): `getElementById` + the TOC's paginator-aware scroll - one
  log line when the id is missing, never an error. Absent anchor = no
  jump (serde default; every other constructor passes none).
- Same-page `#fragment` links: NO code (the webview scrolls them
  internally - live-verified 2026-12-13: no navigation event is even
  delivered); the Cancel row stays as the belt.

### (d) Pins and counts

NO wire growth beyond the optional field (EIGHT stands; census 24/12/14
- the anchor rides an existing document accept sample). Pins that move:
links.rs units (the split: path resolves / fragment carried / never path
bytes; the tab-marker form; the decode-first order), the render-surface
source pin (the tooltip pass + the author-title precedence + branch B
shipping + the link row's marked-only visibility + the prefix swap + the
payload-anchor jump), the mirror type (`anchor?`), the ipc-contract
sample. mdcore: untouched.

**Implementation work order (one motion):** `ipc-contract` (the optional
field + sample) → `links.rs` (split + tab form + units) → `pipeline.rs`
(fragment injection) → `main.rs` (glue arms + pins) →
`frontend/contract/messages.ts` (mirror) → `frontend/render-surface`
(pass + menu + jump) → `frontend/index.html` (the third row) → gate
census re-run. `tools/verify.mjs` untouched; NO manifest change.

## DS-036 - per-tab navigation history: the stacks, the transitions, the buttons, the ninth message (O47 / FR-045 / AR-8, decided)

**Context.** FR-045 states WHAT (per-tab click history, Back AND
Forward, the HTML browser behavior, visible buttons in the strip
chrome); AR-8 granted the crossings (the ninth field-less message; the
TabInfo depth fields; the per-tab state stacks). This row picks the
mechanisms.

### (a) The state shape and the transitions

- `TabEntry` gains `back: Vec<PathBuf>` and `forward: Vec<PathBuf>`
  (session-only memory; the shell singleton's global stack RETIRES).
  The transitions, in the browser's own order:
  - **Navigate** (link, dialog, drop, recents - `HistoryMode::Note`):
    the departing document is pushed onto the ACTIVE tab's back stack
    and that tab's forward stack is CLEARED (the new-branch rule).
  - **Back** (`open_back`) and **Forward** (`open_forward`, new): the
    mirror steps - pop the ACTIVE tab's stack, note the current document
    as the departure, and navigate THAT TAB IN PLACE
    (`run_navigate_in_tab`: no departure note, no dedupe - stepping never
    grows the back stack, never teleports between tabs, and NEVER opens a
    new one; the owner's regression report named exactly that). The
    stepped-away document lands on the reached tab's OTHER stack (the
    pending-departure landing: a Back step fills the forward stack, a
    Forward step fills the back stack).
  - **Reload** (same-path re-read): pushes nothing, clears nothing
    (note_departure's same-path rule, unchanged).
  - **Switch tab**: no history effect - the depths read the NOW-active
    tab's stacks (the menu marks and the buttons follow).
  - **Close tab**: the entry drops, its stacks die with it (FR-032's
    per-tab restatement); the last-tab close leaves nothing to step to.
- The dedupe interplay: a step whose target is ALREADY open in another
  tab activates THAT tab (FR-002's clause, unchanged); the stack updates
  were applied to the tab the chord left (recorded, not reconciled).

### (b) The affordances - one primitive, three routes (the close_document family)

- The chord: `Alt+ArrowRight` joins `Alt+ArrowLeft` in the bridge -
  exactly the same modifier discipline (Alt held, no Ctrl/Cmd/Shift,
  `preventDefault`, unclaimed key).
- The menu: `File > Forward` beside Back, `MenuItem::with_id("forward",
  "Forward\tAlt+→")`, depth-disabled by the SAME sync seam (the shell
  reads `forward_depth()` beside `back_depth()`).
- The BUTTONS: a Back/Forward pair in the strip chrome (index.html,
  beside `#mv-tabs`), ALWAYS present, `disabled` bound to the ACTIVE
  tab's depths delivered on `TabInfo.back`/`TabInfo.forward`; a click
  dispatches `mv:nav-back`/`mv:nav-forward` CustomEvents (DS-007's
  pattern); the bridge listens and emits the field-less `"back"`/
  `"forward"` - the SAME messages the chords emit. One primitive, three
  routes.

### (c) Pins and counts

The census moves to **25/12/14** (the Forward accept sample). Pins that
move: the state units (the transition table incl. the forward-clear),
the route units (back/forward in Keep mode), the mirror (`"forward"` in
the union + the TabInfo depth fields as numbers), the render-surface
source pins (the buttons + the dispatch + the depth binding), the menu
pins (the Forward leaf + its depth enable), the count comments (NINE
since AR-8 everywhere a live count is stated). mdcore: untouched.

**Implementation work order (one motion):** `ipc-contract` (Forward +
depths + sample) → `state.rs` (per-tab stacks + transitions) →
`pipeline.rs` (open_back rework + open_forward + dispatch arm) →
`main.rs` (menu + chords' arm + count comments + pins) → `bridge.ts`
(chord + listeners) → `frontend/contract/messages.ts` (mirror) →
`frontend/render-surface.ts` (buttons + dispatch + depth binding) →
`frontend/index.html` (the pair) → gate census re-run. `tools/verify.mjs`
untouched; NO manifest change.

## DS-037 - the Mermaid file formats: the wrap, the dispatch, the accepted set, the association (O49 / FR-046 / AR-9, decided)

**Context.** FR-046 states WHAT (`.mmd`/`.mermaid` open directly and
render as the one diagram they are - the ecosystem's integration
convention); AR-9 affirmed (no crossing: the accepted set is internal,
the association is build-plane). This row picks the mechanisms.

### (a) The wrap - mdcore owns the format semantics

`mdcore` gains one pure entry beside `render_document`:
**`render_mermaid_document(source) -> RenderedDocument`** - the file's
content IS one diagram, so it renders as a single mermaid block: the
source is wrapped in a ```` ```mermaid ```` fence and delegated to the
same pipeline. The fence is sized defensively (one wider than the
longest backtick run inside the source), so a diagram containing
backticks can never break out. D2 unchanged (pulldown + std only); the
badging/containment flow (FR-007) works untouched - a broken `.mmd`
badges at its block exactly like a broken fence.

### (b) The dispatch and the accepted set - the shell

`open_path` selects the entry BY EXTENSION after the unchanged
read/UTF-8 decode: `.mmd`/`.mermaid` → `render_mermaid_document`,
anything else → `render_document`. The accepted set (drop_intake's
gate + the dialog filter) grows to the three extensions with
FR-015's case-parity rule preserved (the pin moves from one extension
to all three). Everything downstream - tabs, per-tab history,
reading positions (digest-keyed), the watcher, Properties, recents -
is extension-agnostic: untouched.

### (c) The association - the build plane

`registration/register.ps1` / `unregister.ps1` gain the two extensions
in the same OpenWithProgids shape (one ProgId, three extensions; the
default handler stays the user's OS designation - FR-010 unchanged).
The mirror pair stays exact; the AC-015 family probe covers the new
lines.

### (d) Pins and counts

Pins that move: the mdcore wrap unit (the fence safety + the one-block
render), the accepted-set + case-parity unit (three extensions), the
dialog filter pin, the register/unregister mirror probe. NO wire growth
(EIGHT stands; census 25/12/14), no manifest change, mdcore's dependency
set untouched.

**Implementation work order (one motion):** `mdcore` (the entry + the
unit) → `open.rs` (the dispatch + the gate) → `main.rs` (the filter) →
`registration/*.ps1` (the extensions) → pins → gate. `tools/verify.mjs`
untouched.

## O36 mechanism rows (items 1-26)

The O36 round's per-item deliverable: **26 rows, one per pick item**, each
stating its **mechanism**, its **seam** (the file/function that owns it), its
**five-message accounting** (an envelope widening is *not* a message — every
row says so explicitly where it applies), its **pins needed**, and — where
requirements named one — its **owner-run probe**. Items 6 and 24 are specified
in **both branches** (6: the probe decides which ships; 24: design picks A and
keeps B fully specified so implementation is unblocked either way); item 13 is
**conditional text only** (its mechanism is written for the granted round to
build — status below); item
21's chord half is conditional in the same class (requirements recorded both
chord asks for one round). The four decisions above carry the mechanisms the
rows cite: **DS-027** (envelope), **DS-028** (shell identity/memory),
**DS-029** (page chrome/position), **DS-030** (input layer).

**The parallel grant, recorded exactly so no row goes stale:** T-079's **AR-3**
committed at **`26bbdc2`** *while this round ran* — **BOTH chord asks GRANTED**,
"the sixth `Back` (wire `back`) and the seventh `CloseDocument` (wire
`close_document`) … The contract moves FIVE → SEVEN in this one round"
(architecture.md's *Chord routes* section, quoted). Consequences for these
rows, each stated where it lands:

- rows **13** and **21's chord half** keep their **conditional form** — the
  AC's contract for this round: **this design round ships no arm** — but their
  status lines now record the grant as **LANDED** (quoted) and their pin sets
  key on the **code**, which still carries
  `WebviewToShell::{Refresh, BlockError, WriteClipboard, OpenDialog}` (four
  variants / five messages) until AR-3's design-amendment round and its
  implementation land the two variants;
- every accounting line in these 26 rows reads **"adds no message"** — true at
  five and at seven alike (this round widens an envelope, never a variant);
- the negative pins stay **green today** for exactly that reason (no `Alt+←`
  or `Ctrl+W` arm anywhere, no chord text in Back's label or the shortcuts
  dialog) and they **release in one motion** when AR-3's implementation ships
  the arms — at which point FR-017's label rule and FR-034's truth floor flip
  Back's label, the dialog and the contract picture together (rows 13, 17 and
  21 each name that motion).

| Item | Requirement site | AC | Row's decision |
|---|---|---|---|
| 1 title | FR-027 | AC-035 | DS-028 (1) |
| 2 Esc priority | FR-016's Esc block | AC-021 | DS-030 (1) |
| 3 F3/Ctrl+G | FR-012's repeat bullet | AC-017 | DS-030 (2) |
| 4 mnemonics | FR-017's Mnemonics block | AC-022 | row only (muda-verified) |
| 5 Find entry | FR-017's widening paragraph | AC-022 | DS-027 (`action`) |
| 6 context menu | FR-013(i)'s guarantee | AC-018 | row only (probe-decided) |
| 7 Ctrl+wheel | FR-018's wheel bullet | AC-023 | DS-030 (4) |
| 8 nav keys | FR-028 | AC-036 | DS-030 (3) |
| 9 page position | FR-019's position bullet | AC-024 | DS-029 (3) |
| 10 TOC | FR-029 | AC-037 | DS-029 (1) |
| 11 recents | FR-030 + FR-025's widening | AC-038 / AC-030 | DS-028 (3) |
| 12 Back | FR-031 | AC-039 | DS-028 (2) |
| 13 Alt+← chord | FR-031's PENDING paragraph | AC-039 (negative) | **conditional text only** |
| 14 copy heading link | FR-036 | AC-044 | DS-010 amended (row) |
| 15 reading position | FR-025's item-15 bullet | AC-030 | DS-029 (5) |
| 16 Properties | FR-033 | AC-041 | DS-028's dialog clause |
| 17 shortcuts help | FR-034 | AC-042 | DS-028's dialog clause |
| 18 fit width | FR-035 | AC-043 | DS-027 (`fit_width`) |
| 19 zoom readout | FR-018's readout bullet | AC-023 | DS-029 (4) |
| 20 find prefill | FR-012's prefill bullet | AC-017 | DS-030 (5) |
| 21 Ctrl+W chord | FR-032's mechanisms clause | AC-040 (negative) | DS-027 (`empty`) + conditional arm |
| 22 Select All / Copy | FR-017's widening paragraph | AC-022 | DS-027 (`action`) |
| 23 File → Close | FR-032 | AC-040 | DS-028 (4) + DS-027 (`empty`) |
| 24 drag-over | FR-015's drag-over bullet | AC-020 | DS-027 (`drag`), branch A chosen |
| 25 go-to-heading | FR-036's second affordance | AC-044 | DS-029 (2) |
| 26 mermaid source copy | FR-013(ii)'s flip | AC-018 | DS-010 amended (row) |

### Item 1 — the window title names the open file (FR-027 / AC-035)

- **Mechanism:** `Window::set_title(&str)` (Rust-side) applied at the
  presentation seam: `shell.title()` ⇒ `"{file_name} - MarkdownViewer"` for
  `Document { path }`, the `APP_TITLE` constant for `Empty` **and**
  `Unreadable`. Every route reaches `present`, so open / drop / argv / link /
  recent pick / Back / refresh / close / rejected drop update the title by
  construction — there is no second place to forget (FR-027's seven named
  routes are one seam). Format is this stage's; the floor is the file name
  present and correct. **NAME out to the title bar, never the path into the
  webview** — pin: the title derives from `file_name()` only, and the payload
  keeps carrying no path (C4's rule untouched).
- **Seam:** `src-tauri/src/pipeline.rs` → `present()` (+ `shell.title()` in
  `state.rs`); `APP_TITLE` in `main.rs` beside `CREDITS`.
- **Accounting:** a shell-side window call — **zero messages, zero
  capabilities** (FR-027: "No message and no capability: a shell-side window
  call, the same class as the fullscreen toggle's"; the ACL gates frontend
  IPC only — `tauri-2.12.7/src/window/mod.rs:1863`).
- **Pins needed:** (a) command-4 source pin — `present`'s body contains the
  `set_title` call *inside* the transition section (before `stage`), so a
  held first payload still titles the window; (b) config-pin — `APP_TITLE ==
  tauri.conf.json`'s window `title`; (c) frontend negative pin — no
  `document.title` write anywhere in `frontend/` (the "no name into the
  webview" half FR-027's headless leg asks for).
- **Owner-run probe (FR-027's oracle, last stage):** live title readings —
  open `basic.md` ⇒ title carries `basic.md`; open/drop/link to B ⇒ the title
  follows and no longer names A; association launch ⇒ names the launched file;
  close ⇒ the application name.

### Item 2 — Esc priority: find bar first, fullscreen second (FR-016 / AC-021)

- **Mechanism:** the three-seam order DS-030 (1) specifies — query-box
  handler consumes the press when the box has focus (`stopPropagation` added
  to the existing `Escape` branch), the document-level handler decides
  find-first (`findState.open` ⇒ `closeFind()`), and the unconsumed reflex
  reaches the bridge as `mv:escape`, where `isFullscreen()` gates
  `setFullscreen(false)`. Single decision point ⇒ the first press can never
  exit fullscreen while the bar is open, and the second (bar already closed,
  focus back on the document) always reaches the gate.
- **Seam:** `frontend/render-surface/render-surface.ts` (`onQueryKeyDown` +
  `onDocumentKeyDown`) → DOM CustomEvent `mv:escape` → `frontend/bridge/bridge.ts`.
- **Accounting:** zero messages; the exit rides the granted
  `core:window:allow-set-fullscreen` — **zero capability growth** (FR-016:
  "no new message, no new capability").
- **Pins needed:** (a) frontend source pin — the query's `Escape` branch
  contains `stopPropagation()` (the ordering guarantee made checkable);
  (b) source pin — `onDocumentKeyDown`'s Escape arm checks `findState.open`
  *before* dispatching `mv:escape`; (c) C6 surface pin — bridge declares the
  `mv:escape` listener and no new import.
- **Owner-run probe (FR-016's Esc legs, live keys):** fullscreen + no find ⇒
  Esc returns to windowed with geometry restored; fullscreen + find open ⇒
  first Esc closes the bar and the window **stays** fullscreen, second Esc
  exits; windowed + find open ⇒ Esc closes only the bar.

### Item 3 — F3 / Ctrl+G reuse `moveCurrent` / `openFind` (FR-012 / AC-017)

- **Mechanism:** DS-030 (2) — the arms call the bar's own functions verbatim;
  empty query ⇒ `openFind()`, otherwise `moveCurrent(1)` (wrap-around,
  re-derive-never-stale all inherited from that function and from `present`'s
  `invalidateFind()`).
- **Seam:** `onDocumentKeyDown` in `render-surface.ts` (document level, so
  the query box's focus still bubbles to it).
- **Accounting:** a frontend chord — zero messages, zero capabilities, no
  envelope field (the chord never crosses).
- **Pins needed:** (a) frontend source pin — the F3 / `g` arms exist and both
  call `openFind` / `moveCurrent` (no second stepping implementation);
  (b) exclusivity pin — no other handler claims `F3` or `g` (the
  no-keydown-claimed-twice audit grows by this row);
  (c) **the pending-chord negative pin stays**: the shortcut truth pin (item
  17) refuses a listed chord with no shipping arm.
- **Owner-run probe (FR-012's repeat legs, owner-run):** run the search,
  close the bar, press F3 then Ctrl+G ⇒ stepping continues through the same N
  matches (view lands on each, wrap intact), reopening shows the count still
  `N`; no query ever entered ⇒ F3 opens the bar (nothing-silent fails); the
  record of *which path delivered the key* on each target (page handler vs
  WebView2's browser-accelerator list — DS-030 (2)'s quoted exposure) is
  written down, never assumed.

### Item 4 — mnemonics: `&F &E &V &H`, verified from the muda registry source (FR-017 / AC-022)

- **Mechanism:** the four **top-level** submenu labels are built with their
  mnemonic markers (`Submenu::with_items(app, "&File"…)`, `&Edit`, `&View`,
  `&Help`); every other label is untouched (requirements fixes the top-level
  set; submenus keep plain text). The marker reaches the platform because
  muda passes label text through **verbatim** — verified in the local
  registry this round, per platform:
  - **Windows:** the construction encodes `&args.text` unchanged —
    `util::encode_wide(&args.text)` (`muda-0.20.0/src/platform_impl/windows/mod.rs:748`)
    and `set_text`'s `util::encode_wide(text)` (`:505`) — into
    `AppendMenuW` / `InsertMenuW` / `SetMenuItemInfoW` with `MF_STRING`
    (`:797`, `:514`), never an owner-draw item, so Win32's own menu-string
    semantics read `&` as the underline marker [known: Win32 menu strings].
  - **Linux:** muda *converts* it to GTK's convention —
    `to_gtk_mnemonic("H&ello") == "H_ello"` (unit at
    `muda-0.20.0/src/platform_impl/gtk/mnemonic.rs:55`) applied to every
    label (`gtk/mod.rs:762`, `.use_underline(true)` beside it) — so `&`
    passes through the library and binds there too.
  - **macOS:** `strip_mnemonic` removes it (`macos/util.rs:43` — AppKit has
    no mnemonic), so the marker is inert but harmless on that target.
  ⇒ **the `&` passes through on all three** (the requirement's own test), and
  the verified gap FR-017 names (plain literals, no `&` anywhere) closes.
- **Seam:** `build_open_menu` in `main.rs` (labels only — construction, not
  behavior).
- **Accounting:** label strings in the shell's own menu — zero messages,
  zero capabilities, zero contract surface.
- **T-023 doctrine interaction, stated:** the mnemonic is **not** an
  accelerator — no `AcceleratorTable` entry, no `HACCEL`, exactly as today
  ("No accelerators on any entry (W12 step 1)"); T-023's measured finding
  ("native menu accelerators do not dispatch while the page holds focus") is
  about *that* mechanism, so it does not decide this one. What the mnemonic
  path does under webview focus is native behavior no source read settles —
  and WebView2's own default list already turns **off** its `Alt+E`/`Alt+F`
  "Show App Menu" shortcuts [known: Microsoft's always-off table], which says
  the webview does not consume them for itself but not that the top-level
  window answers them. Requirements makes that half the probe's datum.
- **Pins needed:** (a) command-4 source pin — the menu-building source
  declares `&File`, `&Edit`, `&View`, `&Help` (no plain-literal-only top
  level left) — the existing `file_entry_labels…` / `menu_source_declares…`
  pins grow by this list; (b) negative pin — no `Some("CmdOrCtrl+…")`
  accelerator argument reappears anywhere.
- **Owner-run probe (FR-017's mnemonic legs):** headless first (`&` markers
  present — construction binds either way), then the owner runs Alt+F /
  Alt+V / Alt+H / Alt+E live and **records what the platform does** — menu
  focus, underline, or nothing — as the probe's datum.

### Item 5 — Edit → Find reaches the bar on the `action` field (FR-017 / AC-022)

- **Mechanism:** the Edit menu is built (item/DS row below) with a `find`
  entry whose label carries `Ctrl+F` as text (FR-017's label rule); its
  dispatch arm (`MenuAction::Find`) emits the **view-only** `Render`
  `{"render":{"payload":null,"view":{"layout":<current>,"action":"open_find"}}}`
  through the shell's one render-emit path (`pipeline::menu_view_action`,
  the `menu_zoom` pattern); `present`'s view-first arm runs
  `applyViewAction("open_find")` ⇒ `openFind()` (with item 20's prefill — one
  function, two triggers). The chord stays frontend and unchanged.
- **Seam:** `main.rs` (`build_open_menu` + `dispatch_menu_action`) →
  `pipeline::menu_view_action` → `render-surface.present` / `openFind`.
- **Accounting (quoted against the ruling):** requirements — "an ENVELOPE
  widening carrying the contract's mirrors and round-trip with it,
  explicitly **not a sixth message and not a capability**". So: **the message
  set stays five** (one shell→webview variant, `Render`), the mirrors and the
  round-trip samples move (DS-027's three `action` accepts + the vocabulary
  reject), **no capability entry** (the emission rides the channel the
  layout/zoom clicks already ride).
- **Pins needed:** (a) menu-source pin — the Edit submenu declares `Find`
  with `Ctrl+F` label text and no accelerator object; (b) dispatch pin —
  `menu_action` maps `find` to exactly one action (the existing every-id
  unit grows); (c) round-trip — `action: "open_find"` accept + `action`
  vocabulary reject (DS-027's table); (d) frontend pin — `applyViewAction`
  exists in `present`'s view-first arm.
- **Owner-run probe (FR-017's Edit legs):** click Edit → Find in the live
  app ⇒ the bar opens with FR-012's four elements live (the
  shell-click-to-page reach observed end-to-end, which is exactly the
  "cited, not solved" question FR-017 left).

### Item 6 — right-click context menu: BOTH branches, the probe decides which ships (FR-013(i) / AC-018)

- **What binds (requirements' two truths, kept apart):** the *outcome* —
  right-click with a selection reaches a menu from which **Copy and Select
  All work** — binds whether the engine or the viewer carries it; *which*
  one carries it is unknown headless and is the probe's answer. Our tree
  builds no context menu and suppresses none (T-071's verified state, still
  true), so **branch A is the shipped default today and needs no code**.
- **Branch A — the engine menu is present (nothing to build).** Registry
  evidence: wry defaults `default_context_menus: true, // This is WebView2's
  default behavior` (`wry-0.57.4/lib.rs`, `PlatformSpecificWebViewAttributes`
  default) and applies it with
  `settings.SetAreDefaultContextMenusEnabled(pl_attrs.default_context_menus)?;`
  (`webview2/mod.rs:687`); tauri exposes no switch for it (no
  `context_menu` token in `tauri-2.12.7` — verified this round), so this app
  runs at Microsoft's documented default — "`AreDefaultContextMenusEnabled` …
  The default value is `true`" [known] — and Chromium's menu carries Cut /
  Copy / Paste / **Select all**. WebKitGTK and WKWebView present their own
  native menus [known], which is why the probe still runs per target.
  *Seam:* none (status quo). *Pins:* the negative source pin "our tree builds
  no `contextmenu` construction and no `oncontextmenu` suppression" stays
  green. *Accounting:* zero messages, zero capabilities.
- **Branch B — the engine menu does not appear: a frontend menu.** A
  `contextmenu` listener in `render-surface` (delegated, beside
  `onDocumentClick`): over `#mv-document` ⇒ `preventDefault()` (which is how
  every engine suppresses its own menu [known: DOM `contextmenu`
  cancelation]) plus a small page-side menu — a positioned `<div>` with plain
  `button`s **Copy** and **Select All**, closed by click-away and by Escape
  (its own capture-phase listener, so it does not fight item 2's rule),
  keyboard-operable by construction. Copy ⇒ `selection.toString()` → the
  existing `dispatchWriteClipboard({text})` pipe; Select All ⇒
  `Selection.selectAllChildren(#mv-document)` — both page-side, no crossing.
  *Permitted extra, recorded as not taken:* FR-013(i) explicitly permits
  viewer entries ("find-from-selection is the example … permitted, not
  required") — the floor ships this round; the extra would be one line on top
  of item 20's prefill. *Pins:* `contextmenu` handler + `preventDefault`
  present; the two buttons' handlers emit nothing new (no second clipboard
  route — the `mv:write-clipboard` pipe only). *Accounting:* zero messages
  beyond the one copy already uses, zero capabilities.
- **The probe (FR-013(i)'s oracle, owner-run — requirements' P-corner
  pattern):** right-click a selection live ⇒ a menu appears carrying Copy and
  Select All, and Copy lands the selection on the clipboard; **record WHICH
  menu carried it** (native | viewer) — the leg passes either way, the answer
  is written down, and the branch that ships follows the answer, never the
  other way round.

### Item 7 — Ctrl+wheel zooms through the one page-side scale (FR-018 / AC-023)

- **Mechanism:** DS-030 (4) — `{passive:false}` wheel listener, Ctrl/Cmd
  guard, `preventDefault()`, `stepZoom(±1)` (the chord's own clamped,
  persisted step), one event = one step (the 100-unit accumulation fallback
  documented if a target bursts).
- **Seam:** `render-surface.ts`'s module-load listener block (beside the
  existing scroll/keydown mounts); no shell involvement.
- **Accounting:** a frontend listener — zero messages, zero capabilities, no
  envelope field, no store key ("the wheel listener is page-side and crosses
  nothing" — FR-018's own accounting).
- **The native half, verified and quoted (FR-018: "design VERIFIES the
  surface in the local registry and quotes it"):** wry sets
  `SetIsZoomControlEnabled(zoom_hotkeys_enabled)` (`webview2/mod.rs:684`) and
  the flag defaults to `false` on both the runtime and config paths
  (`tauri-runtime-2.12.4/src/webview.rs:533`,
  `tauri-utils-2.10.4/src/config.rs:2456`), our config carries no key
  [measured] ⇒ on Windows "the user is not able to zoom using Ctrl++, Ctrl+-,
  or Ctrl+mouse wheel" [known: Microsoft's `IsZoomControlEnabled`] — **there
  is exactly one zoom system on that target, and it is ours.** macOS/Linux:
  wry's own doc marks the knob "**Unsupported**" there, so those targets rest
  on this listener's `preventDefault` alone (quoted, never assumed).
- **Pins needed:** (a) frontend source pin — the wheel listener registers
  `passive: false` and calls `preventDefault` before `stepZoom`; (b) no
  `wheel` handler exists anywhere else; (c) the config pin (no
  `zoomHotkeysEnabled` key) rides the existing config-pin test family.
- **Owner-run probe (FR-018's O36 legs, owner-run — the probe decides):**
  Ctrl+wheel up ⇒ measured steps like the chord's, clamp at the top;
  **Ctrl+0 after wheel activity restores EXACTLY the pre-wheel default (the
  one-system proof)**; plain wheel scrolls and does not zoom.

### Item 8 — navigation keys, judged per mode (FR-028 / AC-036)

- **Mechanism:** DS-030 (3) — the arm table, the input-focus guard, and
  `preventDefault()` on every handled key (the double-scroll hazard is closed
  by construction: one handler, one move, no native default behind it). The
  A4 sheet arm ships unconditionally (native cannot deliver "one sheet");
  the edge keys and Infinite's screenful ship if the probe shows they are
  missing (requirements: "Where native delivers the ruled outcome, nothing is
  built").
- **Seam:** `onDocumentKeyDown` in `render-surface.ts`; the A4 arm reads the
  same `.mv-page` list item 9 derives `n` from (one page model, DS-025).
- **Accounting:** page-side key handling — zero messages, zero capabilities,
  no contract surface ("a frontend keydown handler supplies the move
  (page-side — no crossing, no capability)" — FR-028's own text).
- **Pins needed:** (a) frontend source pin — the five keys are claimed in
  exactly one handler with `preventDefault` in each arm (a key claimed
  twice — or handled without consumption — fails); (b) the input-focus guard
  present (the find query / TOC filter / n-m input keep their caret);
  (c) **the recording pin** — the W-row/test note must carry *which* path
  delivered each key on the reference machine ("which path delivered it is
  recorded, never assumed"), as a source-adjacent note the test stage reads.
- **Owner-run probe (FR-028's oracle, both layout families):** Infinite: End
  ⇒ document end, Home ⇒ start (Ctrl+End/Ctrl+Home likewise), PageDown ⇒ one
  screenful, PageUp ⇒ back. A4 portrait (then landscape as the spot-check):
  Home ⇒ first sheet, End ⇒ last sheet, PageDown ⇒ exactly one sheet, PageUp
  ⇒ one back, **and the n/m readout agrees on each landing** (item 9's
  coherence leg is the same observation). Native fall-through or frontend
  handler — the readings look identical either way; the answer is written
  down.

### Item 9 — A4 page-position readout and go-to-page (FR-019 / AC-024)

- **Mechanism:** DS-029 (3) — the chrome control (number input + `/ m`),
  one `sheetAtLeadingEdge()` derivation from rects with three triggers
  (scroll, pagination pass, go-to), clamp-to-range go-to, hidden in Infinite
  and on the empty view ("Infinite mode gains NOTHING here: it has no pages
  by design").
- **Seam:** static markup in `index.html`'s `#mv-chrome` + `render-surface`
  (derivation and go-to handler, mounted by the `mountFindChrome` pattern;
  the delegated click/change handling joins `onDocumentClick`'s family).
- **Accounting:** frontend-only, exactly as ruled — "the paginator already
  computes the sheets, so the display and the jump cross nothing — no
  message, no capability" ⇒ **zero messages, zero capabilities**; the control
  prints hidden for free (`#mv-chrome` is already in W16's print hide-list).
- **Definitions honored:** `m` = the content-derived sheet count (never
  pinned), `n` = the sheet under the viewport's leading edge (scroll moves
  `n`; the readout follows the position instead of lagging).
- **Pins needed:** (a) markup pin — `#mv-pagepos` exists in `#mv-chrome`
  and no page-position control exists in the **shell's** menu construction
  (the "no shell-side display" half of the ruling); (b) frontend pin —
  `sheetAtLeadingEdge` is called from the scroll listener and the `onPass`
  hook (the coherence wiring); (c) the Infinite-absence pin —
  `body[data-mv-a4]` gates the control's visibility in source.
- **Owner-run probe (FR-019's position legs):** in A4, scroll ⇒ `n` tracks;
  enter a sheet number ⇒ the view lands and the readout reads it; enter
  `0` / `m+1` ⇒ clamped, no crash, no blank view; PageDown lands and the
  readout agrees (FR-028's interplay spot-check); switch to Infinite ⇒ no
  readout, no control (absence observed).

### Item 10 — table-of-contents pane, element-view variant (FR-029 / AC-037)

- **Mechanism:** DS-029 (1) — static `<aside id="mv-toc">` + a chrome
  toggle, closed by default, `body[data-mv-toc]` push (T-063's attribute
  pattern), derivation from `h1..h6` **elements** post-swap, entry selection
  scrolls by element-view through find's `scrollByMargin` helper.
- **Seam:** `index.html` (markup + CSS) and `render-surface` (derive /
  toggle / choose — all inside C5, beside `mountFindChrome`).
- **Accounting:** "Frontend-only: the pane derives from what is already
  displayed, so it crosses nothing — no message, no capability" ⇒ **zero
  messages, zero capabilities, zero contract surface**.
- **Pins needed (FR-029's headless leg, made precise):** (a) the TOC's
  derivation carries **no id/slugger dependency** — source pin: the TOC code
  selects elements and never reads `getElementById` / `.id` for *this*
  feature (the ids that arrive for items 14/25 are deliberately not a
  dependency here); (b) markup pin — the pane and its toggle exist, no menu
  entry does (FR-017's enumeration stays complete); (c) the empty-pane path
  exists (no error surface for a heading-less document).
- **Owner-run probe (FR-029's oracle, last stage):** open a fixture with
  `#`/`##`/`###` ⇒ listed in document order, levels distinguishable; choose
  the third ⇒ the view moves so that heading is displayed; switch documents ⇒
  the pane re-derives; heading-less fixture ⇒ empty pane, no error.

### Item 11 — recent files: session copy + the record's fourth key (FR-030 / FR-025 / AC-038 + AC-030)

- **Mechanism:** DS-028 (3) — `settings::recent` session copy, most-recent
  first, one entry per path (re-open moves it to the front, `retain` then
  `insert(0, …)`), **cap 10** (this stage's figure, requirements delegates
  it), written on change through the existing record write; the File menu's
  **recent tail** (separator + up to ten `recent-{i}` items) rebuilt by
  `sync_file_menu` on the same seam as the title — so the menu is rebuilt
  from the store at startup *and* stays true while the session runs.
  Choosing an entry re-enters `run_open` — FR-001's own pipeline, "no second
  open path, no new budget"; a dead entry lands in FR-006's visible error and
  **stays in the list** (design's stated fate under FR-030 — kept, not
  dropped: only the cap and the MRU move ever remove an entry, so a healed
  path is still pickable), the window responsive throughout.
- **Seam:** `settings.rs` (session copy + record), `state.rs`'s
  `open_succeeded` (the insert), `main.rs`'s `sync_file_menu` (the tail) and
  `menu_action` (`recent-{i}` ⇒ the i-th session entry, bounds-checked — an
  unknown id is ignored, the existing rule).
- **Accounting (quoted):** "shell-side end to end — the File menu is the
  shell's and the paths are the shell's — **no crossing, no capability, zero
  messages**" ⇒ the row states it exactly: zero messages, zero capabilities;
  persistence is FR-025's widening (the record's `recent` key), paths only.
- **The store shape, quoted with no drift:** FR-025's old → new — *old:*
  "Beyond these three values, nothing persists." *new:* "beyond exactly FIVE
  kinds of remembered record — skin, zoom, layout, the recent-files list and
  the per-document reading position — nothing persists"; FR-030's own
  condition, carried: "It stores **paths and nothing else** — no document
  content, no file bytes … so C-003 stands and this is not a document
  cache." ⇒ the record is `skin` + `layout` + `recent`; **no content, no
  geometry, no window state** (the no-path claims this file carried for the
  *position* store and for content are re-derived at their sites — DS-028's
  accounting paragraph lists them).
- **Pins needed:** (a) settings unit — the record round-trips `recent`
  (order preserved, cap applied on write), an **old record without the key**
  reads as empty, and the record still carries **no document content** (the
  C-003 half of the old pin, kept; the "never contains a path" half is
  re-derived to "paths only in `recent`, never content" — quoted old→new in
  the Verifiability row); (b) menu-source pin — the File submenu's recent
  tail is built from the store (recents present at startup = the
  FR-025 widening's own headless leg); (c) no-path-crossing pin — no payload
  field gained a path (the contract's no-path grep stays clean).
- **Owner-run probe (FR-030's oracle):** open A, B, C ⇒ the list reads C, B,
  A front to back; re-open A ⇒ moves to front, still once; relaunch ⇒ the
  list is still there and a click opens rendered and watched (FR-025's
  persistence leg); point an entry at a renamed file ⇒ FR-006's visible
  error, window responsive.

### Item 12 — File → Back over a session history (FR-031 / AC-039)

- **Mechanism:** DS-028 (2) — `ShellState.history`, the departure rule at
  `run_open`/`run_drop` (`note_departure`), Back = `open_back` (pop, **Keep**
  history mode, the one open pipeline re-runs: read → render → watch re-arms
  per FR-002's replace), inert (disabled) on an empty history, session-only,
  unbounded (FR-031's own depth rule), never persisted.
- **Seam:** `state.rs` (push/pop) + `pipeline.rs` (`open_back`) +
  `main.rs` (`MenuAction::Back` ⇒ `open_back`, and the enabled flag in
  `sync_file_menu`).
- **Accounting (quoted):** "the history lives where the paths live (the
  shell), and a Back step re-runs the open path shell-side … **no message,
  no capability**" ⇒ zero messages, zero capabilities; "the history record
  lives shell-side (source pin: **no history field in any message payload** —
  no crossing)".
- **Rules pinned in the mechanism:** every Back step *is* an FR-002 switch
  (one document on screen, watch re-armed — the disk-edit-after-Back leg of
  the oracle observes exactly that); a stale entry re-enters FR-006 (the
  pipeline does not know "history"); Close does **not** clear it (item 23's
  transition runs no departure note and no pop); Back and recents stay
  distinct affordances (one pops memory, the other opens by path — either may
  follow the other, because both land in the same `run_open`).
- **Pins needed:** (a) state unit — `note_departure` pushes only on a
  changed path (a watcher re-read pushes nothing) and `open_back` pushes
  nothing (walk the A→B→Back→Back sequence in a unit); (b) the no-history-
  in-payload pin (part of the contract's no-path grep); (c) menu-source pin —
  `back` declared, its label carries **no chord text** (item 13's negative);
  (d) enabled-flag pin — Back's `set_enabled` is called from `sync_file_menu`
  only (one seam ⇒ cannot go stale).
- **Owner-run probe (FR-031's oracle):** open A then B ⇒ Back shows A, and a
  disk edit to A refreshes into the view (watch re-armed by the step); Back
  again ⇒ inert (nothing moves, no error); one document ever opened ⇒ Back
  inert from the start.

### Item 13 — Alt+← : CONDITIONAL TEXT ONLY — the grant has since LANDED (AR-3, T-079) (FR-031's PENDING paragraph / AC-039's negative pin)

- **Status, verbatim from requirements:** the chord "would be a SIXTH
  message, and five→six is architecture's grant to make, not requirements' …
  **PENDING**: the need is registered … the grant must be REAL — an
  architecture round that grants it, recorded on the record — and until that
  grant no chord ships by slip: no message is added here, none is silently
  reused, no hack stands in." **This design round grants nothing and ships
  nothing**: the mechanism below exists as text for the granted round to
  build — and the grant itself has since **LANDED**:

  **Grant status — LANDED, quoted exactly (recorded so this row cannot go
  stale):** architecture ruled both asks in **AR-3, T-079, committed
  `26bbdc2`**: *"BOTH of O36's pending chord asks are GRANTED, each as a
  field-less `WebviewToShell` variant — the sixth `Back` (wire `back`) and
  the seventh `CloseDocument` (wire `close_document`). The contract moves
  FIVE → SEVEN in this one round: the sixth answers item 13 (Alt+←,
  FR-031's chord half)…"* (architecture.md's *Chord routes* section), with
  its own hand-off *"design's amendment round follows"*. So the condition
  this row was written under is satisfied **on the record**; what stays
  conditional is only *this round's delivery* — T-078 writes the build spec,
  AR-3's design-amendment round restates C4's picture (mirror, samples,
  counts), and AR-3's implementation ticket lands the arm.

  **Activation (architecture's hand-off, quoted):** *"**Row 13 is
  ACTIVATED.** … design may now write the mechanism … with the modifier
  spelling and the inert-state handling as its calls."* The mechanism below
  **is** that writing — both calls are named — and what stays conditional is
  delivery only: this round writes the spec (and ships no arm), AR-3's design
  round restates C4's picture, AR-3's implementation ships it.
- **The granted build's mechanism (conditional only as to WHO ships it — this
  round ships nothing):** a frontend
  keydown arm — `Alt+ArrowLeft` (exactly Alt held, no Ctrl/Cmd/Shift) —
  emits a **field-less sixth** variant, wire `"back"`, matching `Refresh`'s
  bare-string class; the shell arm calls the *same* `pipeline::open_back`
  item 12 specifies (one implementation, two triggers); the `Alt+←` chord
  text joins **Back's label** and **FR-034's shortcuts dialog** in the same
  motion (FR-017's label rule + FR-034's truth floor both flip together —
  "Back's menu entry carries NO chord text while no chord exists").
  *Platform feasibility note carried into the conditional (quoted, not
  assumed):* Microsoft's table lists **Back `Alt+Left Arrow`** among the
  shortcuts disabled only when `AreBrowserAcceleratorKeysEnabled` is false
  [known] — i.e. at this app's default it is a browser accelerator that may
  swallow the key before the page sees it (the same exposure item 3 carries);
  **IF granted, the arm ships behind the same probe** — a chord that cannot
  arrive on a target is a finding carried up, never a silent arm. The menu
  route (item 12) ships regardless: it is fenceless and complete on its own.
- **Seam (conditional):** `render-surface` (or bridge — whichever lane the
  granted arm's modifier rules place it in, decided with the grant) →
  `WebviewToShell::Back` → `pipeline::open_back`.
- **Accounting:** **TODAY — the contract *code* still carries exactly five
  messages** (four variants; AC-039's negative pin reads against the code and
  holds — "a slip toward the sixth would fail this pin"; AR-3's grant makes a
  sixth and seventh *lawful*, not *present*); no arm exists, no label text,
  no dialog line, and nothing in this round writes `back`.
- **Pins needed (the negative set, live now):** (a) contract pin — the
  `WebviewToShell` enum still has four variants / five messages **in code**
  (seven granted at `26bbdc2`, unbuilt — the pin releases when AR-3's
  implementation lands both variants *together with* the mirror and the
  round-trip counts); (b) frontend
  pin — no keydown arm matches `Alt` + `ArrowLeft` anywhere; (c) menu pin —
  Back's label carries no chord text; (d) shortcuts-dialog pin — `Alt+←`
  absent from `SHORTCUTS_HELP` (item 17's truth pin covers it).
- **Owner-run probe:** none until AR-3's implementation ships the arm (there
  is nothing to run yet); afterwards the arm's probe is item 3's class — does
  `Alt+←` arrive on the target? (the browser-accelerator quote above then
  binds the *granted build*) — plus FR-031's oracle unchanged (steps work,
  inert at the end).

### Item 14 — copy heading link (FR-036 / AC-044)

- **Mechanism:** (a) **mdcore emits the id** — a slugger pass over `h1..h6`
  at render: lowercase; every run of characters that is not a Unicode letter,
  mark, digit, `-` or `_` becomes one `-`; leading/trailing `-` trimmed;
  empty ⇒ `heading`; duplicates disambiguated **`-1`, `-2`, … in document
  order** (the common markdown-platform idiom FR-036 delegates: "the exact
  slug function design's, per the common idiom"). Deterministic (A-002's
  rule), `id` attributes inside `html` ⇒ **no new payload field, no crossing**
  (D2: mdcore stays IPC-free; the ids travel *inside the document it already
  produces*). (b) The affordance — a **corner `#` control on each heading**,
  DS-010's placement family (hover-revealed, focus-persistent, plain
  `button`), with **empty text content and a CSS `::before` glyph** so the
  control contributes nothing to `Selection.toString()` (a labelled button
  inside a heading would pollute selection-copy with its own label — the
  reason this row departs from `.mv-copy`'s text labels; print-hidden with
  the `.mv-copy-*` family by the same one-selector rule). Click ⇒
  `"#" + heading.id` through `dispatchWriteClipboard({text})` — **the
  clipboard message that already exists** (FR-036: "the copy rides the
  clipboard message that already exists: no new message, no capability").
- **Seam:** `mdcore/src/lib.rs` (slugger + `id` emission, pure),
  `render-surface.ts` (`attachHeadingControls` in `present`'s post-swap
  phase beside `highlightCodeBlocks`, delegated click in `onDocumentClick`).
- **Accounting:** zero messages, zero capabilities, no payload field; the
  payload is the anchor reference itself — "not a `file://` URL, not a
  fabricated http URL" (FR-036).
- **Pins needed:** (a) mdcore unit — the duplicate-title fixture: two
  `Setup` headings ⇒ `setup` + `setup-1` (AC-044's own headless leg), and
  every heading carries an `id`; (b) frontend pin — the control's text
  content is empty and the glyph is `::before` (selection-copy cleanliness);
  (c) the clipboard-write pin — the emission goes through the existing
  `mv:write-clipboard` → `WriteClipboard` route (no second pipe); (d)
  determinism — same input ⇒ same ids (A-002).
- **Owner-run probe (FR-036's oracle):** invoke copy-heading-link on the
  first `Setup` heading ⇒ the clipboard holds the exact `#…` fragment
  matching the emitted id (compared headlessly against the emission in the
  same round's evidence).

### Item 15 — the reading position, content-hash keyed (FR-025's item-15 bullet / AC-030)

- **Mechanism:** DS-029 (5) — `localStorage["positions"]`, FNV-1a-64 hex key
  over `payload.html`, value `{offset, max, layout}`, cap 20
  least-recently-written, rAF-coalesced scroll writes, one-shot
  `applyPendingRestore()` (post-present double-rAF, plus the first
  completed A4 pass), miss ⇒ top, hit ⇒ exact (same layout) or proportional
  (different layout).
- **Seam:** `render-surface.ts` only (the existing scroll listener chain,
  `present`'s document arm, the `setPaginationHooks` `onPass` hook).
- **Accounting (both rulings quoted, scoped):** the correction — "the
  fenceless variant is CONTENT-HASH KEYED (not the path) or it becomes a
  flagged crossing"; the oracle's pin — "the reading position is stored and
  looked up by a content HASH (the store key is a digest, and no store key
  or record carries a path — the no-path pin)". **Scope, stated so neither
  quote drifts:** that no-path pin binds *this* store (the page's position
  record — its keys are digests, its values are numbers and a layout
  vocabulary); the shell's `recent` record carries paths by FR-030's own
  words quoted in item 11 (the same oracle paragraph's other half: "the
  shell store's recent list is read and rebuilt into the File menu at
  startup (path records, no content)"). Zero messages, zero capabilities,
  no dependency, no new number (FR-025's widening: computing a hash "rides
  the open pipeline and introduces no new number" — here it rides the
  payload the page already holds, so not even that much).
- **The two refused roads, kept refused:** a path-keyed page store = the
  crossing requirements corrected away; a content-adjacent shell store =
  document-derived state on the wrong side of the boundary.
- **Pins needed:** (a) source pin — the positions store's key space contains
  no path (grep: no `location`/`path`/file name near the store's read/write),
  and the digest function is the FNV-1a pair (write + lookup share one
  function); (b) store-shape pin — `JSON.parse` of the stored value yields
  only `offset`/`max`/`layout` keys; (c) the cap exists (a write that exceeds
  20 entries evicts); (d) `ZOOM_STORAGE_KEY` and `positions` are the page's
  **only** two keys (FR-025's five kinds, page half).
- **Owner-run probe (FR-025's O36 legs):** scroll a long document past its
  start, quit, relaunch, reopen ⇒ the view restores the position (hash hit);
  edit the document, reopen ⇒ opens at the **top** (hash miss — the
  stale-position refusal observed).

### Item 16 — File → Properties (FR-033 / AC-041)

- **Mechanism:** DS-028's dialog clause — `show_properties` on the
  About-pattern (`app.dialog().message(…).title(…).show(|_| {})`, the async
  form DS-024 pins), text built shell-side from `std::fs::metadata`:
  file name, byte size (+ KiB), local modified time (`chrono`, O9's one
  motion); disabled (never a no-op) when no document is displayed — the same
  `sync_file_menu` seam as items 11/12/23.
- **Seam:** `main.rs` (`show_properties` + `MenuAction::Properties` +
  `sync_file_menu`).
- **Accounting (quoted):** "the dialog is SHELL-side, exactly like About
  (the established zero-crossing pattern … crossing nothing)" ⇒ **zero
  messages, zero capabilities, no payload field**; "the dialog reads only
  (C-003 stands)" — one `fs::metadata`, no write anywhere.
- **Path boundary:** only the file **name** is shown (requirements' floor,
  "does not require the full path"), and it is shown BY THE SHELL IN A NATIVE
  DIALOG — never in a payload (the no-path rule keeps paths in the shell).
- **Pins needed:** (a) command-4 source pin — the arm contains `fs::metadata`
  and **no** `.emit(` / channel write / `render` emission (the About
  no-crossing pin's sibling); (b) menu pin — `properties` declared, disabled
  in the empty state (the build function's state argument is present);
  (c) dependency pin — `chrono` appears in `src-tauri/Cargo.toml` and in the
  regenerated credits (gate 6's freshness check is the enforcement).
- **Owner-run probe (FR-033's oracle):** with B displayed ⇒ the dialog shows
  B's exact name, a size equal to the byte size, and a modified time matching
  the filesystem's; with no document ⇒ the entry is disabled, no dialog, no
  error.

### Item 17 — Help → Keyboard Shortcuts (FR-034 / AC-042)

- **Mechanism:** DS-028's dialog clause — `show_shortcuts` over one static
  `const SHORTCUTS_HELP: &str` (plain text, no page involvement; the dialog
  wraps, DS-024's capacity finding covers it). Content = FR-034's floor list
  **plus** the routes this design can prove act: `Ctrl+A` / `Ctrl+C` (native
  fall-through, listed because FR-013(i) requires the routes and FR-034's
  floor is "at least"). Every line is `Chord — action`; wording is this
  stage's ("wording and layout are design's").
- **The two floors, mechanism for each:** *completeness* — the constant is
  checked against the floor list by the pin below, not by eye; *truth* —
  **no pending chord may appear**: `Ctrl+W`, `Alt+←` are absent (items 21/13
  conditional), and the pin fails if either string enters the constant while
  the corresponding arm is still absent.
- **Seam:** `main.rs` (`SHORTCUTS_HELP` + `show_shortcuts` +
  `MenuAction::Shortcuts`).
- **Accounting:** "a shell-side static dialog of the About pattern ('an arm
  that crosses nothing at all'), static text, no page involvement" ⇒ zero
  messages, zero capabilities, no store key, no new number.
- **Pins needed (AC-042's headless leg, designed):** a command-4 unit reads
  `SHORTCUTS_HELP` and (a) asserts every chord named in FR-034's floor list
  is present (`Ctrl+O`, `Ctrl+F`, `F3`, `Ctrl+G`, `F11`, `Ctrl+Cmd+F`, `Esc`,
  `Ctrl++`, `Ctrl+-`, `Ctrl+0`, `Ctrl+wheel`, `Ctrl+P`, `Ctrl+R`, `F5`,
  `Home`, `End`, `PageUp`, `PageDown`, `Ctrl+Home`, `Ctrl+End`); (b) asserts
  every chord listed **with an arm in our source** is findable there (the
  bridge / render-surface keydown arms enumerated), with the two native
  fall-through routes (`Ctrl+C`, `Ctrl+A`) asserted the *other* way — **no
  interception** anywhere in `frontend/` (A7's never-intercepted rule made
  checkable); (c) asserts `Ctrl+W` and `Alt+←` are absent while their arms
  are (the truth floor). Menu pin: `shortcuts` declared under `Help`.
- **Owner-run probe (FR-034's oracle):** open the dialog live (document open
  and none), spot-check two listed chords (Ctrl+F, F11) against what the
  listing claims.

### Item 18 — fit-width, an additive toggle beside O26's default (FR-035 / AC-043)

- **Mechanism:** DS-027's `view.fit_width` (`"on"`/`"off"`, one-shot) + the
  page's `fitWidth` session flag applied as `#mv-document[data-fit]`; the CSS
  rule is **scoped to infinite** by construction —
  `#mv-document[data-fit]:not([data-layout]) { max-width: 70ch; margin-inline:
  auto }` (infinite is exactly "no `data-layout` attribute" — DS-023 (a)'s
  vocabulary, no `:has()`, no body attribute needed), so "the A4 modes keep
  FR-019's sheet geometry byte-for-byte" holds literally: the rule cannot
  match a sheet. **O26's default untouched:** the flag starts off at every
  launch (the shell's session copy starts false; nothing persists it —
  FR-035(d)), so "infinite uses the size of the window" is what every launch
  shows, and the cap exists only while the reader opts in. The measure
  `70ch` is this stage's figure (the classic 66–75-character prose measure)
  and centers the column; the entry is a **`CheckMenuItem`** whose mark
  reads the shell's session flag (single commander — DS-027's reasoning),
  rebuilt true/off by the same record-and-mark motion skins/layout use.
- **Seam:** `main.rs` (entry + mark + `MenuAction::FitWidth` ⇒
  `pipeline::menu_view_action(..., FitWidth::On|Off)`), `index.html` (the one
  scoped rule), `render-surface.ts` (`applyFitWidth` in the view-first arm).
- **Accounting (both quotes reconciled, no drift):** FR-035(e) "Frontend-only.
  A width treatment in the page — no message, no capability" — the
  *treatment* is page CSS; the *menu route* rides FR-017's sanctioned class
  ("one design decision … inside architecture's closed set of five crossing
  messages"). Concretely: **zero messages (the envelope field is not a
  message), zero capabilities, zero store keys** (session-only on both
  sides).
- **Pins needed:** (a) round-trip — `fit_width` `"on"` and `"off"` accepts +
  the vocabulary reject (DS-027's table); (b) markup/pin — the scoped rule
  exists and the **base** `#mv-document` rule still carries no `max-width`
  (AC-024's static leg must be scoped to the base rule so the fit rule's own
  `max-width` does not trip it — flagged for the pin's selector); (c) the
  session-only pin — no store key named for fit (FR-035(d)); (d) A4-absence
  pin — the rule's selector carries `:not([data-layout])`.
- **Owner-run probe (FR-035's oracle):** wide window, infinite ⇒ default
  follows the window (unchanged leg); View → Fit Width ⇒ bounded measure,
  nothing clipped; again ⇒ default returns (clean round trip); switch to A4
  ⇒ sheets still 210/297 mm (absence observed); relaunch ⇒ default active
  (session-only), mark off.

### Item 19 — zoom readout, page-side only (FR-018 / AC-023)

- **Mechanism:** DS-029 (4) — `#mv-zoom` in `#mv-chrome`, always visible,
  written inside `applyZoom()` (the one function every route passes: chord,
  wheel, menu), value `{zoomPercent} %`, so Reset reads `100 %` by
  construction; launch value set by the module-load `restoreZoom()` →
  `applyZoom()` pair.
- **Seam:** `index.html` (one span) + `render-surface.ts` (`applyZoom`).
- **Accounting (DS-022 honored, not reopened):** "the readout lives
  PAGE-SIDE … and SHALL NOT appear in the shell's menu or any other
  shell-side display, because the scale never crosses out of the page (the
  standing no-scale-crosses ruling — DS-022 — is honored by this item, not
  reopened by it)" ⇒ **zero messages** (nothing is reported), **zero
  capabilities**; the readout's chrome home is print-hidden with `#mv-chrome`
  for free.
- **Pins needed:** (a) the existing "no zoom figure in the menu
  construction" pin stays green and is joined by a negative: `mv-zoom` is
  referenced only from `render-surface` (never from the shell's source);
  (b) frontend pin — the `mv-zoom` write sits inside `applyZoom`'s body
  (updates with every change, one place); (c) the markup pin — the span
  exists in `#mv-chrome`.
- **Owner-run probe (FR-018's O36 readout leg):** the percentage updates on
  each chord, wheel notch and menu choice alike, reads `100 %` after Reset,
  is observed page-side, and no scale value appears in menu labels or shell
  chrome.

### Item 20 — find-from-selection prefill (FR-012 / AC-017)

- **Mechanism:** DS-030 (5) — inside `openFind()`: a non-empty selection
  becomes the query (then the existing recompute), an empty/no selection
  leaves the reader's query untouched; "that query behaves exactly as if it
  had been typed".
- **Seam:** `render-surface.ts` → `openFind()` (the one entry both Ctrl+F
  and Edit → Find use).
- **Accounting:** page-side selection read — zero messages, zero
  capabilities, no envelope field (the selection never leaves the page).
- **Pins needed:** (a) frontend pin — the prefill branch lives in
  `openFind` (both routes inherit it — no second open path); (b) the
  never-clear branch present (the empty-selection arm must *not* assign);
  (c) the no-interception pin for native copy stays untouched (the prefill
  reads the selection, it does not claim Ctrl+C).
- **Owner-run probe (FR-012's prefill leg):** select a known word, invoke
  find (Ctrl+F) ⇒ the query input carries it and the matches show (count as
  if typed); with a query already chosen and no selection ⇒ the query is
  untouched.

### Item 21 — Ctrl+W's chord arm: conditional form kept — the grant has since LANDED (AR-3, T-079) (FR-032 / AC-040)

- **Status (requirements, quoted):** reaching the shell to close "is a
  request the closed five do not carry: exactly as with item 13's chord, that
  is an architecture-shaped ask — a frontend→shell close request beyond the
  five — **RECORDED HERE, NOT GRANTED**, asked in the same architecture round
  item 13's chord asks for." This round ships **no arm**. **Status update,
  exact (recorded so this row cannot go stale):** that round happened —
  **AR-3, T-079, committed `26bbdc2`** — and granted it as **the seventh
  field-less variant, `CloseDocument`, wire `close_document`** (quoted in row
  13), with *"design's amendment round follows"* as the hand-off. So the ask
  is no longer pending; only *this round's delivery* stays conditional:
  spec here → C4 restated by AR-3's design-amendment round → arm built by its
  implementation ticket.
- **The granted build's mechanism (conditional only as to WHO ships it):** a
  frontend keydown arm on
  `W` with exactly one of Ctrl/Cmd held (the family rule Ctrl+O / Ctrl+F
  already use; the macOS probe below decides Cmd+W's availability) emits a
  field-less variant — **the seventh, wire `close_document`** (AR-3's exact
  spelling at `26bbdc2`); the shell arm calls **the same**
  `pipeline::close_document` item 23 specifies — "TWO routes, ONE ruling"
  holds because both routes are one function. **If AR-3's implementation
  ever routes the chord through the window's own close API instead, that
  changes the semantics FR-032 ruled (document closes, window stays) and
  comes back to requirements first** — quoted from requirements, not
  paraphrased; this design does not pick that branch. `Ctrl+W` then joins
  Back's label and the shortcuts dialog in
  one motion (all three truth surfaces flip together).
- **Seam (for the granted build):** the chord lane → `WebviewToShell::CloseDocument` →
  `pipeline::close_document` → `present` (the `empty` payload).
- **Accounting:** **today — five messages stand in the code (seven granted at
  `26bbdc2`, unbuilt)**; the close *menu* route is
  fenceless (item 23) and ships regardless; no chord text exists in any label
  or the dialog (the negative pins of items 12/13/17 cover it).
- **Pins needed (negative, live now):** no `W`+Ctrl/Cmd arm in `frontend/`;
  `WebviewToShell` unchanged *in code* (four variants / five messages; seven
  granted, unbuilt); `Ctrl+W` absent
  from `SHORTCUTS_HELP` and from every menu label.
- **Owner-run probe:** none until AR-3's implementation ships the arm
  (nothing to run yet); the menu route's
  legs are item 23's.

### Item 22 — Edit → Select All and Copy (FR-017 / AC-022)

- **Mechanism:** the same envelope class as item 5, two more values —
  `MenuAction::SelectAll` / `MenuAction::Copy` emit
  `{"render":{"payload":null,"view":{"layout":<current>,"action":"select_all"|"copy"}}}`.
  Page side: `select_all` ⇒ `Selection.removeAllRanges()` +
  `Selection.selectAllChildren(#mv-document)` when a document is presented
  (empty view ⇒ no-op with a log line — there is no document text to
  select); `copy` ⇒ a non-empty selection → `dispatchWriteClipboard({text:
  selection.toString()})` — **the copy half returns through the clipboard
  message that already exists** (requirements' exact words), so the round
  trip is envelope-out / message-back with the count untouched. Empty
  selection ⇒ no-op + log (nothing to copy; never an invented error). The
  chords (Ctrl+A / Ctrl+C) stay frontend **and unintercepted** (A7's HAVE ✓:
  the native selection copy owns them — this row adds a *menu* route only).
- **Seam:** `main.rs` (entries + dispatch) → `pipeline::menu_view_action` →
  `render-surface` (`applyViewAction`).
- **Accounting (quoted):** "Select All / Copy ride that same
  envelope-widening class (the shell cannot act on the page's own selection
  any other way; the copy half then returns through the clipboard message
  that already exists)" ⇒ **the message set stays five** (the return trip is
  `WriteClipboard`, the fourth message, unchanged — no sixth), **zero
  capabilities**, the mirrors/samples move with item 5's motion (one
  envelope amendment, DS-027).
- **Pins needed:** (a) menu-source pin — Edit declares `Select All\tCtrl+A`
  and `Copy\tCtrl+C` as label text with no accelerator object; (b)
  round-trip — the two `action` accepts + the vocabulary reject (DS-027);
  (c) **never-intercepted pin** — no keydown arm claims plain `Ctrl+C` /
  `Ctrl+A` (A7); (d) page pin — both handlers run only through
  `applyViewAction` (no second shell→selection path exists, which is what
  the "cannot act any other way" claim rests on).
- **Owner-run probe (FR-017's Edit legs):** click Select All ⇒ the
  document's text is selected; click Copy ⇒ the selection is on the
  clipboard (the shell-side write observed — the envelope-out/message-back
  round trip seen end to end).

### Item 23 — File → Close: the document closes, the window stays (FR-032 / AC-040)

- **Mechanism:** DS-028 (4) + DS-027's `empty` arm — `MenuAction::Close` ⇒
  `pipeline::close_document(app)`: the transition drops the `WatchHandle`
  (state → `Empty`; **no departure note** — history survives), then
  `present` stages `RenderPayload::Empty` and runs the seam's other two
  side-effects (title → `APP_TITLE`, `sync_file_menu` disables Close and
  Properties). Page side, `present`'s payload arm: `root.classList.add("mv-empty")`
  and the empty state restored from the **module-load snapshot** of the
  initial children (taken when the module self-mounts, which provably runs
  before the bridge's first `present` can — so no markup is duplicated and
  index.html keeps its launch-time empty state byte-for-byte); the find bar
  closes (`invalidateFind` + `closeFind` — the bar operates on a displayed
  document; requirements defines no empty-view find state and this design
  invents no UI for it); **zoom, layout and fit-width are left exactly as
  they are** — a zoom reset here would *write* `localStorage` and destroy the
  remembered scale FR-025's oracle restores on relaunch (stated because the
  tempting "reset" would fail an acceptance leg two rounds away); the TOC
  re-derives to an empty pane; the n/m control hides (no document).
- **Seam:** `pipeline.rs` (`close_document` + the `present` tail),
  `state.rs` (`ShellState::close_document`), `main.rs`
  (`MenuAction::Close` + the disabled flag), `render-surface.ts` (the
  `state: "empty"` arm), `ipc-contract` + `messages.ts` (the arm).
- **Accounting (quoted):** "returns the view to empty through the existing
  shell→webview message class (an empty re-present — **zero new messages,
  zero capabilities**) … the shell's close arm re-presents empty inside the
  existing message class (**no sixth message — the five-message pin still
  holds**)" ⇒ **five messages** (the arm is a payload value, not a variant of
  `WebviewToShell`), zero capabilities, no store growth ("no 'closed' flag
  persists — FR-025's set does not grow").
- **The observables the mechanism must produce (FR-032's aftermath, each
  mapped):** empty view ✓ (the arm), watch released ✓ (the transition drops
  the handle — a disk edit to the closed file cannot resurrect it), title →
  application name ✓ (the seam), nothing written ✓ (C-003), history survives
  ✓ (no departure note; Back from empty re-opens the last entry), inert with
  no document ✓ (disabled entry — "never an error").
- **Pins needed:** (a) round-trip — `{"state":"empty"}` accept on both
  mirrors (DS-027's table); (b) state unit — `close_document` drops the
  watch, keeps `history`, leaves `recent` alone, and the `Empty` payload
  routes through the same presentation gate (`Staged::Emit`/`Held` — the
  held-first-payload case included); (c) menu pin — `close` declared and
  disabled in `Empty`; (d) frontend pin — the empty arm re-clones the
  module-load snapshot (no `innerHTML` literal duplicating the markup) and
  adds `mv-empty`; (e) **negative** — no `closed`/`dismissed` key in any
  store (FR-032: relaunch after closing is an ordinary no-file launch).
- **Owner-run probe (FR-032's oracle):** with a document displayed, File →
  Close ⇒ empty view, window open, title = application name; edit the
  just-closed file on disk ⇒ the view does NOT resurrect it; Back from the
  empty view re-opens the last history entry (if any); File → Open works as
  always; Close with nothing open ⇒ inert (disabled — no error).

### Item 24 — drag-over acknowledgment: branch A CHOSEN, branch B fully specified (FR-015 / AC-020)

- **Requirements left the pick to design, quoted:** "HOW the indication is
  shown is design's decision, cited not solved: the shell already receives
  the drag's Enter/Over/Leave events, so showing the acknowledgment in the
  webview means carrying that state through the existing render envelope (a
  contract widening, explicitly NOT a sixth message) while a shell-drawn
  overlay crosses nothing at all — design picks, states the choice, and never
  a hack."
- **Branch A — CHOSEN: the envelope carries the state.** The shell's
  existing `WindowEvent::DragDrop` arms (the same callback that runs the
  drop chain) emit a view-only `Render` carrying `view.drag`: `Enter` ⇒
  `"enter"`, `Leave` **and `Drop`** ⇒ `"leave"` (the Drop arm is what makes
  "clears … when the drag … completes" hold even where no `Leave` follows);
  the shell holds a `drag_over` guard so repeated Enter/Leave pairs emit only
  on a real change (the page applies either value idempotently, so the guard
  is an emission optimisation, not a correctness requirement). The page shows
  a drop-target acknowledgment in the chrome (a `body[data-mv-drag]` state
  with a visible banner/ring over the view — shape this stage's, printed
  hidden with the chrome), and clears it on `"leave"`. Works in `Empty`
  (view-only updates land in every state — DS-020's rule), which is the case
  FR-015 itself requires ("the same drop into the empty view is the same
  open route"). `Over` is deliberately **not** forwarded (a mouse-move-rate
  emission would re-arm the envelope continuously for no observable gain —
  the guarantee is enter/leave, not hover tracking). Whether the indication
  distinguishes a rejected item is a detail under FR-006's rule (permitted,
  not required — not taken: the drop's own error stays the sole rejection
  signal).
  *Seam:* `main.rs`'s DragDrop arms → `pipeline::menu_view_action`-style
  view-only emit (with the change guard in `ShellState`) → `render-surface`'s
  `applyDrag` in the view-first arm. *Accounting:* **envelope widening, not a
  message** — five messages, zero capabilities, `Over` not counted because it
  never crosses. *Pins:* the two `drag` accepts + the vocabulary reject
  (DS-027); a source pin that the emit sits in the `Enter`/`Leave`/`Drop`
  arms only; the no-`Over`-emit negative. *Probe:* FR-015's item-24 leg
  (owner-run, same run as the drop): drag B over the view without releasing
  ⇒ acknowledgment appears; drag away ⇒ clears; drop ⇒ clears with the drop.
  **Honest dependency:** this rides the same native event stream as the drop
  itself, so T-032/T-024's open delivery question (events arriving at all on
  a target) applies to it identically — if the events do not arrive, no
  acknowledgment can either, and that is the bug ticket's finding, not a
  design hole (requirements carries the same split in FR-015's live-route
  paragraph).
- **Branch B — SPECIFIED, not chosen: a shell-drawn overlay.** If a later
  round flips the pick, the fenceless member is a **shell-side cursor
  acknowledgment**: on `Enter` the shell calls
  `WebviewWindow::set_cursor_icon(CursorIcon::Copy)` (`tauri-2.12.7/src/webview/webview_window.rs:2250`),
  restoring `Default` on `Leave`/`Drop` — zero crossing, zero window, ~6
  lines beside the existing arms. Its honest limits are stated, not hidden:
  during an OLE drag the *source* drives the feedback cursor through its
  `GiveFeedback` response, so whether a host-set icon is visible at all is
  native behavior no source read decides [known, platform-owned] — the probe
  decides it, and a source that overrides the icon makes branch B's cheap
  member fail-visible rather than silently absent. The *strong* shell member
  (a real drawn panel) costs a second always-on-top window — a second
  webview, which puts NFR-MEM-001 in the re-measure and architecture's
  single-window posture in question (architecture.md:590) — **recorded as an
  architecture-shaped ask and not taken**, so branch B never depends on it.
  *Seam:* `main.rs`'s DragDrop arms (cursor calls) — no contract change at
  all (the `drag` field simply stays unbuilt). *Accounting:* zero messages,
  zero capabilities, zero new numbers. *Pins (if B ships):* the negative —
  no `drag` field in the contract (DS-027's table drops two accepts if B is
  the branch **chosen before implementation starts**, so the sample set is
  pinned once, not twice); the cursor calls sit in the three arms.
- **Decision, stated once:** **branch A ships** — it is the only shell-side
  mechanism that produces the acknowledged *panel* FR-015 describes in the
  view, it works in the empty view, its cost is honest (one envelope field,
  mirrors, samples — never a message), and branch B's cheap member may not
  even be visible (the quote above). Branch B remains fully specified so
  implementation is unblocked if the probe or a later round flips it.

### Item 25 — go-to-heading through the TOC pane's filter (FR-036 / AC-044)

- **Mechanism:** DS-029 (2) — filter input at the top of the open TOC pane;
  substring match over the derived heading list; Enter = first match, click =
  chosen match; the jump resolves `getElementById(entry.element.id)` (the id
  is the mechanism — FR-036's consumer statement), falls back to the element
  scroll with one log line if the id were absent. Page-side only.
- **Seam:** `render-surface.ts` (filter + jump inside the TOC module state)
  + `index.html` (the input in `#mv-toc`).
- **Accounting (quoted):** "The jump itself is page-side: scroll to the id's
  target in the displayed document — **no crossing**" ⇒ zero messages, zero
  capabilities, no payload field.
- **The flag FR-036 carries is answered:** the surface fork's third option
  (a menu entry) is **not** taken — "in the last case that entry joins
  FR-017's enumerated set (flagged here, not slipped in)" — so the menu's
  complete enumeration stays true and this row adds no menu id. The chosen
  option is the review's "prefer solving via the TOC" route, which FR-036
  explicitly allows.
- **Pins needed:** (a) frontend pin — the jump calls `getElementById` with
  the heading's id (the id-consumption half of the fence lift is *used*, not
  decorative); (b) no menu id `go-to-heading` exists; (c) mdcore's id
  emission (item 14's unit) is this row's upstream — the two share one pin
  family.
- **Owner-run probe (FR-036's oracle):** invoke go-to-heading, choose a
  deeply placed heading ⇒ the view moves to display it.

### Item 26 — mermaid source-copy affordance (FR-013(ii) / AC-018)

- **Mechanism:** a **second corner control on the diagram figure**, beside
  the existing image-copy button — DS-010's placement family exactly
  (hover-revealed, focus-persistent, plain `button`, corner group on the
  fixed canvas), label `Source` (aria: "Copy mermaid source"). Payload: the
  **fence line included** — the placeholder carries only the fence's body in
  `data-mv-source`, so the button reconstructs
  `` ```mermaid\n{source}\n``` `` (the tag *is* the block kind — a constant,
  never a lookup outside `present`'s output, DS-010's own rule) and dispatches
  `dispatchWriteClipboard({text})` — **the clipboard route is the one copy
  already uses** (FR-013(ii): "this adds no message and no capability"). The
  image copy keeps its own payload untouched (the "SHALL NOT" stays superseded
  *for the source affordance and kept for the image control* — the oracle's
  side-by-side leg).
- **Seam:** `render-surface.ts` — `attachCopyControl` (mermaid branch adds
  the second button) + `onDocumentClick` (`data-mv-copy="source"` arm beside
  the existing `copyFrom`).
- **Accounting (quoted):** "the clipboard route is the one copy already uses,
  so this adds no message and no capability" ⇒ **five messages** (the return
  trip is `WriteClipboard`, unchanged), zero capabilities, no payload field,
  no store key.
- **Pins needed:** (a) frontend pin — the source arm builds the fence text
  from `data-mv-source` + the kind constant and emits through
  `dispatchWriteClipboard` (no second clipboard path — no direct
  `write_clipboard` construct anywhere else); (b) print pin — the new
  control joins the `.mv-copy-corner` / `.mv-copy-chip` hide-list (one
  selector); (c) the image-copy negative stays green — the image payload
  still contains no source text (AC-018's pinned observation).
- **Owner-run probe (FR-013(ii)'s side-by-side leg):** image copy on the
  flowchart ⇒ clipboard holds image data and **no** mermaid source; invoke
  the source control ⇒ clipboard text **is** that diagram's mermaid source
  with the fence line; checksums unchanged (C-003).



## Files - landed state and content shape

Status read on disk this round: **every** entry below reads **exists** -
T-005's scaffold plus part 2 (9e5d049 brought `ipc-contract/` and the TS
mirror; 2f7aaa5 brought `watcher/`, the frontend sources, the bundler wiring
and the zlib pin) - each cell states what the file does, and no entry is
uncreated, so none of them is pending (the Overview's *Landed vs pending*
block reads the same truth). **The O26/O27 delta round (T-044) is the one
exception it introduces:** its two new rows are *designed here, PENDING* -
`tools/gen-credits.mjs` + `src-tauri/credits.txt` and
`tools/capture-baseline.mjs` + `fixtures/baseline/*` do not exist yet and are
created by the O26/O27 implementation (with the single `.gitignore`
exception); every other row reads exists as before. **The O29/O30 round
(T-052) adds a second exception:** its one new row -
`frontend/render-surface/paginator.ts` - is *designed here, PENDING*
(created by the pagination implementation); every other row reads exists as
before. **The T-053 menu-hide round adds no row and no PENDING file**: the
mechanism lives in `src-tauri/src/main.rs` (a function, a closure arm and a
call site - files that already exist), so every row below reads as before.
**The O36 round (T-078) adds no row and no PENDING file either:** every
mechanism its 26 rows design lives in a file that already exists
(`main.rs`, `pipeline.rs`, `state.rs`, `settings.rs`, `render-surface.ts`,
`bridge.ts`, `index.html`, `messages.ts`, `ipc-contract/src/lib.rs`,
`mdcore/src/lib.rs`) — the round's only tree growth is `chrono` in
`src-tauri/Cargo.toml` (an existing file; O9's one motion, credits
regenerated by `gen-credits.mjs`, gate 6 enforcing it), and the committed
baseline needs a **test-stage re-capture** (DS-023 (b)'s tool) because the
chrome grows three controls.

| File | Component | Content shape (what it does) |
|---|---|---|
| `src-tauri/tauri.conf.json` | C7 | **exists** (T-005; read this pass): app identity (`productName` MarkdownViewer - the FR-009 name), window, `app.withGlobalTauri: false` (DS-002), `bundle.fileAssociations` - the **single** `.md` association declaration - LEFT the config with the installer cut: **T-067's landed shape** (no installer is built; the bundle section is now `{ active: false, targets: [], icon: [5 icons] }` - `active:false` closes `tauri build`, `targets:[]` closes `tauri bundle`, `bundle.icon` kept as what feeds the exe's icon resource; `bundle.targets` (the NSIS-only target, AD-002) and `bundle.windows.nsis.*` (installMode, compression pin) gone; the association is the scripts (FR-010)) **Part 2 (2f7aaa5) landed what this pass marked pending:** the build rewiring - `beforeBuildCommand`/`beforeDevCommand` (`npm run build`) and the built static tree as `frontendDist: "../dist"` (superseding the part-1 `../frontend` value this pass read; bundler row below) - and architecture's O9 compliance pin `bundle.windows.nsis.compression: "zlib"` (history: **absent when this document read the file** - the shipped compressor was then the LZMA default - applied by part 2 at 2f7aaa5, then **removed with the installer cut**: O32 — the pin's subject keys die with the bundler, T-067, command 4's `nsis_compression_is_pinned_to_zlib_and_associations_stay_intact` going with them; this row routed it to part 2 per architecture's handoff, part 2 landed it, the O32 cut retires it; O9's gate itself unchanged). |
| `src-tauri/capabilities/default.json` | C3/C7 | **exists** (T-005; read this pass) and **O11 pair APPLIED (implementation's O11 round):** `permissions` reads exactly `["core:default", "core:window:allow-set-fullscreen"]` - `core:default` is the event channel both directions use, the second entry is O11's single fullscreen permission; explicitly no dialog, no HTTP, no frontend filesystem permission (DS-002, Q-003, D4), and the file's floor-describing `description` line was rewritten with the array. Unchanged by O8: the fourth message rides the same channel (DS-009). Applied in ONE motion with the pin test's expected set (DS-002's pair, architecture's handoff) - either half alone fails gate command 4. |
| `registration/register.ps1` | C7 | **exists** (T-005; read this pass): the bare-executable HKCU fallback, user-run, no admin rights [known: HKCU]: writes the `.md` extension key and its `OpenWithProgids` entry under `HKCU\Software\Classes`, the ProgId key (friendly name, icon) and `shell\open\command` = `"<path>\MarkdownViewer.exe" "%1"` — the same command line FR-010's association needs (the pre-O32 NSIS verb's twin). Build-plane tooling; the runtime app never writes the registry (architecture's runtime boundary). |
| `registration/unregister.ps1` | C7 | **exists** (T-005): the mirror — deletes exactly the keys `register.ps1` created and nothing else — the bare path's uninstall-cleanup counterpart (architecture's association table). |
| frontend build config (bundler config) | C8/build | **exists since part 2 (2f7aaa5; read this pass)** - `tools/build-frontend.mjs`, the design this row then marked PENDING: typechecks the TypeScript tree (`tsc --noEmit`), transpiles it (mirror, render-surface, bridge) with the pinned **esbuild-wasm** into the static directory `tauri.conf.json` names (`dist/`), and copies the pinned `mermaid`/`katex` npm dist into the bundle (SW-003/Q-003: offline assets, pinned once in `package-lock.json`). **FR-023 handoff (DS-018):** the copy list gains `highlight.min.js` beside them when the `highlight.js` package enters `package.json` — same pinned-asset pattern, implementation's motion. No network imports; runs via `beforeBuildCommand`, i.e. under `tauri build`/`tauri dev` - not as a seventh gate command. |
| `eslint.config.js` (ESLint 9 flat) | C8 | **exists** (T-005's gate-gap round; read this pass): gate command 5 over `*.js` **and** `*.ts` with typescript-eslint bound — `no-restricted-imports` on `@tauri-apps/*` outside `bridge/` (D4/D5), the global-API ban in all four identifier forms (DS-002), declared path scopes for vendored assets and `node_modules/` (system.md's no-suppression rule), zero-warning semantics matching `--max-warnings=0`. The O8 frontend code (W7–W9) rides this command with no new command. |
| `tools/verify.mjs`, `tools/gen-fixtures.mjs` | C8 | **exists** (T-005; read this pass): behavior fixed by system.md's gate table — the driver carries exactly the six steps (1 fmt, 2 clippy, 3 build, 4 test, 5 eslint, 6 deny + the npm license inventory inside that step) with counted zero/zero; the generator is seeded and size-asserted, and produced the `fixtures/` set (basic, mermaid, math, malformed, 100 KB, 1 MB, 10 MB). Nothing in this design changes them — and DS-018's npm entry is *counted* by them, not added to them: the inventory walks the new `package-lock.json` entry against the same sixteen approved ids (BSD-3-Clause already among them), so the gate runs counted zero without a code change here. **The O26/O27 delta round (T-044) does touch `tools/verify.mjs`** — one credits-freshness check inside step 6 (DS-024, the npm-inventory in-step precedent — the six steps, their order and the exit semantics stay system.md's); `package.json`'s `build` script chains the generator (`build-frontend.mjs && gen-credits.mjs`). |
| `tools/gen-credits.mjs` + `src-tauri/credits.txt` (new this round — **PENDING**) | C8 + C3 | **designed here (DS-024), created by the O26/O27 implementation:** the generator reads the manifests + both locks (`cargo metadata --offline --locked`, package-lock + installed license fields) and writes the committed credits deterministically (sorted, byte-identical re-runs); the shell embeds `credits.txt` with `include_str!` at compile time (no runtime read, no store), gate 6 verifies freshness (regenerate-and-compare ⇒ counted error when stale). |
| `tools/capture-baseline.mjs` + `fixtures/baseline/default-render.{json,png}` (new this round — **PENDING**) | C8 + C5's observable | **designed here (DS-023 (b)), created at the O26 implementation's delta acceptance:** the AC-024 baseline capture — measure-*.mjs-pattern launch (release exe + CDP), viewport pinned to 1280 × 800 (wider than the old cap), raw observables + screenshot recorded into the committed manifest; `--check` re-captures and diffs field-by-field (test-stage tool, never a gate command), `--reference` alone asserts the screenshot hash. The committed subdirectory rides one `.gitignore` exception (`!/fixtures/baseline/`). |
| `frontend/render-surface/paginator.ts` (**new this round — PENDING**) | C5 | **designed here (DS-025), created by the pagination implementation:** the A4 splitter — measure/bin/move pass, the coalesced invalidation queue, the flatten (`unpaginate`), the mode-scoped `@page` print-rule injection and the block→page anchor map; DOM-only (no imports beyond the module it lives beside), move-only by contract (`cloneNode` absent — the one-DOM-copy pin), runs only while `data-layout` is present. Linted by gate command 5 like the rest of the `render-surface` tree (`build-frontend.mjs` already transpiles that directory); no message, no capability, no dependency, no storage. |

## Key workflows

Ordered steps, each naming the types it touches. Every workflow's oracle is
listed under *Verifiability* (W1 → AC-012, W2 → AC-016, W3 → AC-001/AC-002,
W4 → AC-011, W5 → AC-016, W6 → AC-006 and AC-007) — and since the O8 round,
W7 → AC-017, W8 → AC-018, W9 → AC-019 (the three new workflows below), since
O11, W10 → AC-021, and since the drop round, W11 → AC-020; since the
O13–O19 round, W12 → AC-022 (with print/reload owner-run legs), W13 →
AC-027, W14 → AC-023, W15 → AC-024, W16 → AC-025; since the O20–O22 round,
W17 → AC-030 (its restore legs shared with W9/W12/W15); and since the
O26/O27 delta round, W18 → AC-033 — W12/W15/W17 gaining their designed arms
and legs there (DS-023, DS-024); and since the O29/O30 round, W15 → AC-024
**+ AC-034** and W16 → AC-025 **+ AC-034's print leg** (DS-025's
supersessions and its acceptance shape).

### W1 — cold start, no argument

1. The OS starts `MarkdownViewer.exe` with no arguments.
2. shell: `launch::decide(env::args_os())` ⇒ `LaunchDecision::Open([])` (no
   switch, no file argument — the text arms would have exited before the
   builder runs, T-077's landed intake). No file work,
   no mdcore call, no watcher (architecture: zero arguments ⇒ empty viewer;
   QA-001: the shell does no document work before the window shows).
3. shell: window created and shown; **the four menus built** (File = Open… /
   Print / Reload **+ Back / Close / Properties disabled + the recent tail
   built from the record — since O36**, items 11/12/16/23 → DS-028;
   **Edit = Find / Select All / Copy — since O36**, items 5/22 → DS-027;
   View = the two submenus — Skins ×3 with their marks from the
   record, and "the rest" ×8 = Infinite, DIN A4 Portrait, DIN A4 Landscape,
    Full Screen, Zoom In / Out / Reset **+ Fit Width** — W12 step 1, since O13, grouped since O23,
    modes widened since O26, fit-width since O36;
   **Help → About + Keyboard Shortcuts** — W12 step 1, DS-024 / item 17;
   the four top-level labels carry their `&` markers since O36 — item 4);
   single-instance
   plugin registered; `webview-to-shell` listener attached; state =
   `ViewerState::Empty`.
4. webview: loads the bundled static tree (offline, SW-003);
   `bridge.start()` subscribes `shell-to-webview` and wires F5/Ctrl+R, the
   fullscreen chord (W10), and the `mv:block-error`, `mv:write-clipboard`
   **and `mv:escape`** listeners (C6); once the subscription resolves it emits the startup
   `Refresh` (C3's gate fix) — a silent no-op here: `ViewerState::Empty`
   holds nothing to re-present (the path-launch leg is W2 step 9).
   render-surface's
   chrome — find/zoom/print chords **plus, since O36, the Esc-first /
   F3 / Ctrl+G / nav-key arms and the `{passive:false}` wheel listener
   (DS-030), the TOC pane, the n/m control and the zoom readout (DS-029) —**
   the launch-default `data-skin`
   derivation from the OS preference
   — mounted when its module loaded (C5's mounting rule; W9 step 1).
5. render-surface: the initial DOM is the empty state — `present` has not
   been called; the only ways to get a document are the menu and a drop
   onto the window (W11). The skin
   variables are already resolved (system ⇒ the OS preference), so the empty
   surface itself shows the launch skin.

Window shown and interactive within NFR-PERF-003 (AC-012) by construction:
nothing in steps 2–5 touches a file or a parser.

### W2 — shell path-launch (FR-011) — cold and warm

1. The association verb starts `"…\MarkdownViewer.exe" "C:\docs\a.md"`
   [known: `register.ps1`'s command line, architecture's association table] — or a user types the path on
   the command line; the intake is the same.
2. shell: `launch::decide` ⇒ `LaunchDecision::Open([…])` — **Cold:** this process's
   own argv (`select_document` keeps the first file and names any extras on
   stderr; `resolve` folds a relative path onto this process's cwd).
   **Warm:** the process start is intercepted by the
   single-instance plugin, which hands the argv **and the second process's
   working directory** to the running instance;
   that instance re-enters at this step through the same three units — no
   second window, no dialog
   (FR-011, AD-003; T-077's landed shape).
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
7. bridge: routes the message to `present(view)` (DS-020's widened
   signature — `view.layout` applies first, then the payload presents, C5's
   contract); render-surface swaps
   the document (FR-002 replace semantics: the new document *is* the view),
   then resolves mermaid and math blocks.
8. The watcher now covers the new path (absent only if registration failed);
   from here W4 covers changes.
9. bridge/shell: the replay half of the presentation gate (C3's
   first-render fix) — whenever the bridge's `listen()` subscription
   resolves (measured to land right around page load, so before or after
   step 6's flush), the bridge emits the startup `Refresh`; the shell
   answers through the same `Refresh` arm by re-running steps 4–6 on the
   presented state (`Document` ⇒ re-read, `Unreadable` ⇒ the arm's retry
   rule re-runs the recorded entry and re-presents on failure — T-017's
   path-less re-present retired under FR-021, C3's gate — `Empty` ⇒ silent
   no-op) and
   step 7 delivers it to the now-registered listener. If the flush already
   delivered (the subscription won the race), this answer is a second,
   idempotent `present` of the same document — replace semantics, same
   bytes: no user-visible difference.

No dialog at any point (FR-011). The cold leg is measured against
NFR-PERF-003 and NFR-PERF-001 (AC-012, AC-010); the warm leg is a forward,
which architecture explicitly excludes from those measurements.

### W3 — in-app open dialog

1. Two routes reach this one dialog — **both shipping since AR-1's grant
   (T-039)**, one shipping and one designed before that grant:
   **(mouse, shipping)** the user picks **File → Open…** (menu item,
   shell-side; its label carries `Ctrl+O` as text per FR-017's label rule with
   **no declared activator** since this round — W12 step 1; T-023's
   both-sub-causes record is why the old `CmdOrCtrl+O` activator retired);
   **(keyboard, FR-001's demand)** the bridge's keydown handler matches
   **Ctrl+O / Cmd+O** — the proven frontend-chord class F5/Ctrl+R/F11/Ctrl+P
   already ride, and no other handler matches `o`, so no keydown is claimed
   twice — and emits the **field-less** `WebviewToShell::OpenDialog` request,
   whose arm calls this same `open_file_dialog` shell-side. That route's
   growth is exactly one axis: the variant count 4→5, **written up as
   architecture-amendment request AR-1 — GRANTED at T-039** (flag 4's option (iii)); it needs
   **no capability** (the request rides the event channel the other three
   webview→shell messages already ride), **no path crossing** (the pick stays
   shell-side — C4's no-path rule untouched), no dependency. **Until
   architecture granted AR-1 the variant did not exist and the chord shipped
   nowhere** — the mouse route carried FR-001 alone in the meantime, by
   design's explicit sequencing (design proposes, architecture decides),
   never as an omission; the grant (T-039) ended that wait, and this round
   ships the variant and the chord.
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
5. **Manual refresh — the refresh trigger (FR-021's matrix):** F5 **or
   Ctrl+R** → bridge emits the existing `WebviewToShell.Refresh`
   (browser-typical chord per O18; joined into the existing F5 listener —
   same message, no variant) → shell runs the state-derived arm:
   `Empty` ⇒ silent no-op (nothing to present); `Document` ⇒ re-run step 3
   on the current path; `Unreadable` ⇒ **retry** the recorded entry —
   `Open(path)` re-runs the open path (a document that has since become
   readable replaces the error with content; a still-unreadable one
   re-presents the same visible error, never cleared silently — kind
   stability is why the *entry* is recorded: `Open` re-yields the same
   `ReadErrorKind`, and `Gated` re-yields the gate's deterministic
   `NotTextFile`, so the message never flips kind across retries), and
   `retry: None` (multi-item drop — no single document was ever named)
   re-presents the recorded error. The **File → Reload** menu item, if
   invoked, runs this *same* arm shell-side (DS-014 — re-read entirely
   shell-side, "with no crossing at all": the arm's answer travels on the
   existing `Render` emission). File→Open remains the other
   explicit re-open (SW-004), and since the first-render fix the bridge's
   startup request (W2 step 9) is a third source for this same arm (C3
   states the state-derived answer — one rule, no distinguishable intent:
   `Refresh` carries no field to carry one in). Every trigger runs the *same*
   pipeline, which is what makes system.md's confirmation hold: the 100 ms
   debounce counted
   inside the budget, plus single-pass read/parse, one DOM swap and
   per-block resolution, against the breakdown system.md confirmed for
   300 ms [estimate figures: system.md's PERF-002 confirmation] — the budget
   applies to every trigger path equally.

### W5 — association-open from the OS (FR-010 → FR-011)

1. **Build plane — not this workflow's runtime:** the association material
   is the shipped script pair — the owner has run
   `registration/register.ps1` (FR-010, owner-run; no installer exists since
   O32: `bundle.fileAssociations` left the config with the cut, AD-002
   superseded; the Linux/macOS mechanism classes are FR-010's, their
   mechanics undecided). The packaging gate asserts the OS handler
   listing as AC-015's **owner-run** leg (agents never execute
   registration). The runtime app performs no registration
   (architecture's runtime boundary).
2. The user double-clicks a `.md` file (or right-click → Open); the OS
   resolves the handler and starts `MarkdownViewer.exe "%1"` — or, if an
   instance is already running, the single-instance forward delivers the
   path to it.
3. From here it is **exactly W2**: `launch::decide` → `select_document` →
   `resolve` → `open_path` →
   mdcore → `to_payload` → `Render` → `present`. No dialog on either the
   cold or the warm leg (FR-011), and the same renderer as an in-app open —
   "the same rendered state the in-app open produces" (FR-011's own words) —
   within NFR-PERF-003 and NFR-PERF-001 on a cold launch (AC-016).

### W6 — failure paths

**(a) FR-006 — the file cannot be read.** Any entry into `open_path` (W2
step 4, W3 step 3, W4 step 3), and symmetrically a `drop_intake` rejection
(W11 step 4):

1. `fs::read` or the UTF-8 decode fails ⇒ `ReadError { kind: Missing |
   PermissionDenied | NotTextFile | Io }` — the *only* fallible step on the
   open path; mdcore is never reached and never asked to fail.
2. shell: state → `ViewerState::Unreadable { error, retry }` — `retry` is
   `Some(Open(path))` for an open-path failure, `Some(Gated(path))` for a
   single-item drop-gate rejection, `None` only where no single document was
   named (multi-item drop) — the retention FR-021 requires so reload can
   retry *that* document (DS-019); any live `WatchHandle` drops
   (nothing is presented, so nothing is watched).
3. shell: `to_payload(Err(e))` ⇒ `RenderPayload::Unreadable` → emit →
   bridge → `present` renders the error state: a visible message keyed by
   kind, window untouched and responsive (FR-006/AC-006). The payload is
   unchanged by DS-019 - the retry path lives in shell state only, it never
   crosses (C4's no-path rule is about the payload, and holds - bounded
   since O42: FR-039's tab-path display field excepted by AR-5, this
   retry payload unaffected).
4. Recovery is two routes now: **File → Open…** picks a valid file ⇒ W3 step 3 ⇒
   `Document` again (AC-006's "opening a valid file afterwards succeeds"), or
   **reload** (FR-021: Ctrl+R / F5 / File → Reload) — W4 step 5's arm retries
   the recorded entry; if the document has become readable, its content
   replaces the error without a dialog. No modal, no second window, no
   process exit anywhere on this path.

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

### W9 — skins (FR-014/FR-017, O8 + O13) — dark / bright / system

The selector of record moved this round: the header's `#mv-skins` row is
**gone** (FR-017 moves it into the native View menu — W12 owns selection),
so this workflow keeps only what the view itself must do: *derive the
effective skin from `prefers-color-scheme` and apply it*. The choice lives
shell-side (W12: menu mark + `set_theme` pin); the media query carries it.

1. **Launch (FR-025 rewrite):** the shell reads the record at setup and
   applies the stored pin through `set_theme` *before the event loop can
   paint* (W17 step 2's measured order), so render-surface's launch derivation
   `applySkin(deriveSkin())` reads the media query **with the pin already in
   it**; with an empty/absent record nothing is pinned and `tauri.conf.json`
   still carries no `theme` key [measured], so the window opens on OS default
   = system — the launch default, not a rule. This step used to read "**no
   storage is read or written**: every launch begins in system (FR-014's launch
   rule; SW-007)" — FR-025 supersedes it: *restored when remembered, system
   when not* (requirements' own restatement of FR-014's old clause). The
   record is read shell-side; **the surface still reads no storage for the
   skin** (its input stays the media query alone).
2. **The one listener, always on — and attached *before* the first
   derivation:** the
   `matchMedia('(prefers-color-scheme: dark)')` change listener
   (O8's existing listener) re-derives `data-skin`
   **unconditionally now** — no `skin == System` gate, because an explicit
   shell choice arrives *as* a pinned media query (W12's theme chain), not as
   frontend state. The shipped module currently derives first and attaches
   seven lines later — three statements sit between the two
   (`applySkin(deriveSkin())` at render-surface.ts:1102, the keydown/click/
   scroll listeners at :1103–1105, the attach at :1109 — the same "seven
   lines" DS-020's chain quotes); the ordering rule DS-020's first-paint
   proof turns on requires **attach, then derive** (a pin landing before the
   attach is read
   by the derivation; a pin landing after it fires the listener — no
   interleaving leaves an unpinned paint). Flipping the OS preference while unpinned restyles the
   window without a restart (FR-014's live-follow); while the shell has
   pinned a choice, the OS flip does not move the page (the pin short-circuits
   it upstream — W12 step 4), so *the explicit choice wins* holds without the
   frontend ever holding a choice of its own.
3. **User switch:** lives in W12 (menu → theme → media query → this
   listener); what happens *here* is only step 2's derivation: `data-skin`
   swaps ⇒ the CSS custom properties swap ⇒ background, text, chrome,
   controls and find bar restyle **immediately while the document stays
   displayed** — no `present`, no re-read, no reload (FR-014's switch leg; no
   parse work enters either PERF window: a variable swap is a style recalc).
   `SkinState`'s explicit-choice branch is removed with the header row: the
   frontend keeps no session skin (the menu mark is the record — DS-014
   amends DS-012 accordingly).
4. **The figure canvas does not move:** `--mv-figure-canvas` sits outside
   the skin set (DS-012, watch item (a)) — diagram pixels keep their
   contrast in every skin, and formula glyphs follow the surface's text
   color.
5. **Quit writes nothing (FR-025 amendment):** this step read "nothing is
   written anywhere (SW-007 — `set_theme` is runtime window state, never
   config) ⇒ the next launch re-enters step 1 in system mode — AC-019's
   not-remembered leg". What stays true: `set_theme` is runtime window state,
   never a `tauri.conf.json` key, and **this workflow writes no file** — the
   record's `skin` key is written by W12's selection handler *at the moment
   the user chooses* (write-on-select, no quit hook). What is superseded: the
   next launch re-enters step 1 with the stored pin (AC-019's relaunch leg now
   observes the remembered selection), or in system mode when no record exists.

Exactly three skins (`Dark | Bright | System`), no fourth option, and
persistence exactly where FR-025 puts it (the shell record's `skin` key —
DS-020; nothing frontend-side), no contract message, no capability, no dependency. The *native*
OS title bar does not participate as a designed feature — DS-013 defers it
with reason; the incidental native-chrome theming that W12's chain produces
where the platform propagates it is a disclosed side effect, not a
deliverable (W12 step 4).

Traces: AC-019's OS-dark launch ⇒ step 1; the bright / dark / system runtime
switches ⇒ step 2 driven by W12 (selection's observables split: menu mark ⇒
W12, surface colors ⇒ this workflow); the live OS flip ⇒ step 2;
relaunch-restores-the-stored-skin (empty store ⇒ system) ⇒ steps 1 and 5
(AC-019's amended relaunch leg, AC-030) —
each observable as the document surface's computed background/text colors,
which the skin set owns.

### W10 — fullscreen toggle (FR-016, O11; the View-menu route added by O24 → DS-021; the MENU BAR hidden in fullscreen by → DS-026)

The chord handling lives where architecture put it — the bridge (C6 owns the
chord and its `set_fullscreen` call) — and the path crosses no contract type
at any step. Since O24 a **second route** toggles the same window state from
the other side of the boundary (the menu lives shell-side, FR-016: "the shell
owns the window and calls its own fullscreen API directly, so **no message
crosses for it**"), so both routes are drawn below: same getter, same setter,
one toggle — ordered steps with the types they touch:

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
   crossing set stays FOUR** at that pass (five since AR-1's grant, T-039), and the C4 round-trip row ("all four
   messages") is untouched.
4. **Window state only; geometry on exit is the platform's.** The window
   enters or leaves fullscreen; on exit the platform's own un-fullscreen
   behavior restores the pre-fullscreen size and position (architecture:
   not measured in its stage — AC-021's three-OS oracle observes it, and a
   platform that fails to restore sends the answer up, never silent geometry
   bookkeeping in the shell).

   **Status note on this step, OLD → NEW (the menu bar — owner 2026-11-28 →
   DS-026):** **OLD**, as this step read until T-053, **status SILENT**:
   "**Window state only; geometry on exit is the platform's.**" — steps 1–8
   name the title bar, geometry and chrome and say nothing about the menu
   bar (the nine `menu bar` grep hits are skin-theme and W12-drawing rows).
   **NEW:** "the **menu bar hides with the rest of the chrome** — gone on
   fullscreen entry (with the title bar and the taskbar), restored on exit —
   re-derived on the window's own `Resized`/`Moved` events and applied
   directly at the menu route's toggle (step 4a), with a disclosed residual:
   an already-monitor-sized window may deliver neither event on Windows
   (DS-026 (d)'s wording)."

   **4a - the menu bar hides with the chrome (stateless re-derive, DS-026).**
   Two call sites, one function, zero stored state:

   - **Events (both routes).** The shell's `Builder::on_window_event` arm
     (`main.rs:147-154`, the DragDrop consumer) gains matches for
     `WindowEvent::Resized(_)` and `WindowEvent::Moved(_)` →
     `sync_menu_bar(window)`, which reads `is_fullscreen()` then
     `is_menu_visible()` and runs `hide_menu()` (entry) / `show_menu()`
     (exit) — equal ⇒ no-op. Both routes resize the window, so both pass
     through it without a message; macOS delivers `Resized` by direct
     delegate emission (`windowDidEnterFullScreen:` / `windowDidExitFullScreen:` →
     `emit_resize_event()`), Linux through GTK's configure event. Main-thread
     dispatch + inline getters + tao's event buffering ⇒ no deadlock, no loop
     (DS-026 (c)).
   - **Direct apply, both directions (menu route).** `toggle_fullscreen`
     (`main.rs:647-660`) calls the same function after a successful
     `set_fullscreen` — state-first (tao writes `fullscreen` before any
     geometry call), so the getter already reads the new value for entry and
     exit; this is what guarantees the menu route even on the monitor-sized
     edge. The chord route has no shell entry point (step 3) — events only.
   - **APIs.** `hide_menu` / `show_menu` + `is_menu_visible` at the
     *visibility* level (never `remove_menu`, which disturbs the stash the
     skin theme pin reads); Windows = muda `SetMenu`/`GetMenu` + `DrawMenuBar`
     (OS truth), Linux = the GTK trio, **macOS = Unsupported** (all three
     bodies `#[cfg(not(target_os = "macos"))]` ⇒ no-op / constant `false`), so
     on macOS the bar's behavior belongs to AppKit's native fullscreen Space
     — platform behavior [known], **owner-run/platform note** (flag 5).
   - **Fences:** no new message (the set stays five), no timer, no
     capability, no mark/mirror, no record, no new number.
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
7. **The menu route (O24 → DS-021) — a plain action, no mark.** The View
   menu's **`Full Screen`** item (label carries `F11` as text — FR-017's
   label rule; **no declared accelerator**, T-023) lives in FR-017's second
   submenu and is a plain `MenuItem`, **not** a `CheckMenuItem`: the shell
   has no way to learn about a *chord-driven* fullscreen change (tauri's
   `WindowEvent` and tao's both ship no fullscreen variant; muda's
   `MenuEvent { id }` fires on activation only - DS-021's registry evidence),
   so a mark would go stale after the first F11 and the menu would lie.
   **Since DS-026 the shell does learn about that change *after the fact***
   (it re-derives from `Resized`/`Moved`, step 4a) - never *at the moment of
   the toggle*, which is why the mark rejection above still stands while the
   **menu bar's visibility** can follow the state. The
   handler runs the same read-then-toggle the chord runs, in Rust:
   `window.is_fullscreen()` (`tauri window/mod.rs:1599`) ⇒
   `window.set_fullscreen(!current)` (`:2216`) — one call each direction,
   authoritative getter in front of it, so neither route can desync from the
   other (the AC-031 cycle alternates both routes over one and the same
   toggle). No message, no capability, no record write (fullscreen is
   transient — FR-025's fence, step 8), no mark to maintain.
8. **Nothing else grows.** No new message, no new type, no capability
   beyond DS-002's one entry, no dependency, **no new number** — and the menu
   entry added by O24 adds none of those either (a shell-side getter/setter
   pair and one menu item; this line used to read "no menu entry", superseded
   by FR-016's menu route) — (FR-016: no new time or size budget —
   NFR-PERF-001/-002's triggers are
   not re-armed and nothing launches), and fullscreen is never remembered —
   there is nothing to persist (SW-007), so a relaunch starts windowed
   (AC-021's last leg).

**Discoverability — this used to read "is not designed here, on purpose."**
The retired text, quoted then replaced: "**Discoverability is not designed
here, on purpose.** FR-016 as written requires only the chord — requirements
leaves how a reader *finds* the feature *unguaranteed* (a View/menu entry is
not required by FR-016 as written) — so this design invents none; the deferred
note lives under *Open questions*." **Superseded by O24:** FR-016 now *requires*
the second route — "the View menu's fullscreen toggle (O24's route, in the
grouped menu FR-017 states)" — so the entry exists by requirement (step 7),
carries its chord as label text (FR-017's label rule), and the *Open questions*
note that repeated this deferral is retired there. What this design still does
**not** invent beyond the requirement: no status bar text, no first-run hint, no
mark (DS-021 — and the mark is the one addition FR-016 itself flagged and
left to this stage, decided *without*).

Traces: chord entry and exit ⇒ steps 1–2; the exit carried by the chord
alone, with no title-bar or window-chrome button involved ⇒ steps 1–2
(the chord path consults no chrome — DS-013's deferred native title bar
does not participate); document still displayed ⇒ step 5; skin and search
unchanged across the toggle ⇒ step 6; **the menu route toggling the same
window state both ways with no crossing added, and the plain (unmarked)
entry ⇒ step 7 (DS-021's decision + evidence)**; **the menu bar hiding on entry and
restored on exit, on both routes, and the disclosed monitor-sized-edge
residual ⇒ step 4a (DS-026's two-link ruling + disclosure)**; no new numbers, relaunch windowed ⇒
step 8 — all under **AC-021** (its legs — enter, restore, cycle twice,
chord-alone exit, relaunch windowed — unchanged) **and AC-031** (FR-016's
menu-route scenario: menu in / chord out / chord in / menu out over one
toggle, document displayed throughout, relaunch windowed — plus its owner-run
note asking whether design chose a mark or a plain action: DS-021's answer is
*plain action* - **and, since DS-026, AC-031 additionally observes the MENU
BAR: gone on entry, restored on exit, following every step of the cycle on
both routes - the leg added to its oracle row**).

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
   cursor. **The mid-drag claim, OLD → NEW (O36 item 24 supersedes it):**
   *old* "this design shows nothing of its own mid-drag — FR-015/AC-020
   observe only the drop's outcome — so architecture's offered drag-over
   highlight ('design's polish call') is deliberately **not spent**: no
   listener, no highlight, nothing invented the requirement does not ask for
   (Q-006 discipline, the same stance DS-013 takes)" → *new (from here on):*
   O36's pick **spends** that call — requirements now *requires* "a visible
   indication that the gesture is recognized … clear when the drag leaves the
   view or completes" (FR-015's drag-over bullet), and design chose **branch
   A** in item 24: the shell's existing `Enter`/`Leave`/`Drop` arms emit the
   one-shot `view.drag` field (DS-027) and the page shows the acknowledgment —
   **a contract widening, explicitly not a sixth message**, with `Over`
   deliberately not forwarded (enter/leave is the guarantee; hover tracking is
   not) — while **branch B** (the shell-side `set_cursor_icon` class, and the
   overlay-window member recorded as an architecture-shaped ask) stays fully
   specified in the row so implementation is unblocked if the pick is flipped.
   The acknowledgment changes no acceptance, failure or outcome rule — the
   drop's own rules in steps 3–7 stand untouched, and the honest dependency
   (T-032/T-024's event-delivery question governs the acknowledgment exactly
   as it governs the drop) is disclosed in the row.
2. **Native paths arrive shell-side.** The runtime delivers
   `tauri::DragDropEvent::Drop { paths: Vec<PathBuf> }` to the shell's
   builder callback (`Builder::on_window_event` matching
   `WindowEvent::DragDrop` - the delivery path T-032's double-verified chain
   (the closure's other arms, since DS-026, are the menu-hide sync of W10
   step 4a - unrelated to this path):
   tauri-runtime-wry's kind switch routes a window's own `WindowContent`
   webview's drag as `SynthesizedWindowEvent` → `WindowEvent::DragDrop` →
   `window_event_listeners` (`tauri-runtime-wry-2.12.5/lib.rs:4812-4816`,
   `:1411-1415`), disjoint from `webview_event_listeners` — so the
   `Builder::on_webview_event` callback this workflow first cited (the one
   architecture's drop section also names — its fix is T-035's file) **never
   fires for the normal stable window**, the Tauri docs example behind that
   reading matching only `WindowChild`/unstable webviews; T-032, review-
   confirmed 2026-11-28 — the callback move itself lands in T-035, and this
   round corrects the citation only, the workflow's steps and counts
   unchanged) where `open_path` and the dialog already
   live). The webview never sees a path: relaying one would be the fifth
   crossing message, and reading the file webview-side would be the second
   open pipeline — both rejected in architecture's drop section, which also
   measured the contract grep-clean of `drag`/`drop` types. **Since O36
   (item 24 → DS-027)** the same callback's `Enter`/`Leave`/`Drop` arms also
   carry the acknowledgment: each emits a **view-only `Render`** with
   `view.drag` = `enter`/`leave` (the shell's guard skips a no-op change;
   `Drop` always emits `leave`, so "clears … when the drag … completes"
   holds where no `Leave` follows) — and the grep-clean claim stands in the
   sense architecture made it: no `drag` **message or type** crosses, no path
   crosses; the new token is a field *value* on the counted envelope (five
   messages), and `Over` is deliberately never emitted.
3. **The count check — shell, before any open.** `drop_intake(paths)` runs
   the acceptance gate: exactly one item (`paths.len() == 1`), the item is a
   file rather than a directory, and its extension is `.md` — the dialog's
   accepted set restated, nothing added (FR-015: one rule for both routes,
   "drag-and-drop introduces no new accepted type"). The gate sits ahead of
   `open_path` because the paths are *first held* in this shell callback (D1:
   only the shell may touch Tauri), file access is shell-owned (C3, DS-002's
   no frontend `fs:*` floor), and the render side holds no path to count
   against — a check there would require a fifth message at that pass — a sixth since AR-1's grant (T-039) — the contract
   closes. Checking shape and extension *before* the read is also what keeps
   the rejection deterministic: `fs::read` on a folder maps to different
   `std::io::ErrorKind`s per platform (IsADirectory on Unix,
   PermissionDenied on Windows) **[known: std::fs on a directory]**, while
   the gate yields one kind everywhere. It is a pure
   `Vec<PathBuf>` → `Result<PathBuf, ReadError>` function, so gate command 4
   tests it headlessly beside the
   `launch::decide`/`open_path` units — architecture's conformance row
   already parks "the FR-015 filter rule" in shell's drop-intake lane.
4. **Rejected ⇒ W6(a), unchanged.** The gate's `Err` is
   `ReadError { kind: NotTextFile }` — this design's kind for "not a single
   accepted document", which covers multi-item, folder and wrong type with
   one honest word; a `.md` path that passes the gate and then fails to read
   keeps the kind `open_path` gives it in step 5 (missing / permission /
   I/O), exactly as today. No new kind and no enum change: `Diagnostic` is mdcore's
   parse-level machinery (FR-007) and never runs on this route, and
   architecture measured the existing surface as AC-020's error — the
   rejected drop rides `ViewerState::Unreadable { error, retry }` (single
   item ⇒ `retry: Some(Gated(path))`, multi-item ⇒ `retry: None` — DS-019)
   → `to_payload(Err(e))` →
   `RenderPayload::Unreadable` → visible message keyed by kind. The payload
   is untouched by that retention (C4's no-path rule stands; the retry path
   never crosses). The error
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
   keeps its checksum (C-003; AC-020's last leg). **No fifth message for the drop** (a sixth since AR-1's grant, T-039): the
   drop never crosses — architecture measured the set at FOUR at that pass (five since AR-1's grant, T-039) and grep-clean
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

### W12 — menu dispatch (FR-017/020/021 menu entries, O13 — grown and labelled by FR-024/FR-017's label rule, O20/O22; grouped into two submenus by O23 and given the fullscreen + zoom ids by O24/O25 — O23–O25; the Help submenu + About arm by O27 — O26/O27 delta round; **the O36 set by T-078 — the Edit home (Find / Select All / Copy), File's Back / Close / Properties + the recent tail, View's Fit Width, Help's Keyboard Shortcuts, the four `&` mnemonics and the inert-entry rule — items 5/11/12/16/17/18/21/22/23 → DS-027, DS-028**; DS-014, DS-020, DS-021, DS-022, DS-024)

The menu lives in the shell; the effects split by owner. Ordered steps:

1. **Build (shell, at setup — W1 step 3 gains these):** `File` submenu =
   Open…, **Print**…, **Reload**, then — **since O36 (T-078)** — a
   separator, **Back / Close / Properties** (built *enabled or disabled* from
   `ViewerState` and the history's emptiness — DS-028 (4)'s inert rule), a
   second separator and the **recent tail** (up to ten `recent-{i}` items
   built from the record, item 11); `Edit` submenu = **Find / Select All /
   Copy** (the O36 home, items 5/22 → DS-027's `action`); `View` submenu =
   **two submenus** per
   FR-017's O23 grouping; **`Help` submenu = About (one leaf — O27 →
   DS-024/W18, designed this round; FR-026 fixed the placement, this step
   draws it) + Keyboard Shortcuts (since O36, item 17)**. This step used to read "`View` submenu = **Dark /
   Bright / System** as three `CheckMenuItem`s **plus Infinite / DIN A4 as
   two more** (FR-024's entries joining the same submenu — five entries
   total, each set exclusive within itself; `tauri menu/check.rs:49 with_id`,
   no radio type in this Tauri — the handler keeps the checks exclusive)" —
   **quoted, then replaced by the exact menu this round draws** (FR-017 fixes
   *which* items live in *which* group; the labels, order and separators are
   this stage's detail, exactly as FR-017 delegates):

   The View menu as a mermaid tree — two submenus, eleven leaves and both separators, in menu order:

   ```mermaid
   flowchart TD
       view["View"]
       view --> skins["Skins ▸            (submenu name = design's label, requirements says #quot;a skin submenu#quot;)"]
       skins --> dark["Dark           CheckMenuItem — exclusive within the set"]
       skins --> bright["Bright         CheckMenuItem — exclusive within the set"]
       skins --> system["System         CheckMenuItem — exclusive within the set"]
       view --> display["Display ▸          (the second submenu = #quot;the rest#quot;; name = design's label)"]
       display --> infinite["Infinite             CheckMenuItem — exclusive within the set   (FR-024)"]
       display --> din["DIN A4 Portrait      CheckMenuItem — exclusive within the set   (FR-024, O26's mode set)"]
       display --> din_2["DIN A4 Landscape     CheckMenuItem — exclusive within the set   (FR-024, O26's mode set)"]
       display --> sep["─────────      separator (layout | window)"]
       display --> full["Full Screen     MenuItem, NO check — DS-021's plain action   (FR-016)"]
       display --> sep_2["─────────      separator (window | zoom)"]
       display --> zoom["Zoom In        MenuItem, NO check — DS-022                    (FR-018)"]
       display --> zoom_2["Zoom Out       MenuItem, NO check — DS-022                    (FR-018)"]
       display --> reset["Reset          MenuItem, NO check — DS-022                    (FR-018)"]
       display --> fit["Fit Width      CheckMenuItem — since O36 (item 18 → DS-027: the mark reads the shell's SESSION fit flag — single commander, so the mark cannot go stale)"]
   ```

   **Eleven leaf entries across two submenus since O36** (3 skins + 3 layout
   + 1 fullscreen + 3 zoom **+ Fit Width** — the layout pair grew to O26's three-mode set in
   requirements' final FR-017 text, read at the end of this round; Fit Width
   joins this round's own build — item 18), both mark
   sets built **from the settings record**
   (the fit-width check is the one exception: it reads the shell's *session*
   flag — FR-035(d) keeps it out of the record, so a launch marks it off),
   and the two *stored* mark sets still come from `view_settings()`
   (W17 step 2), so on a stored launch the View menu
   already reads dark and the stored layout mode when the window appears. Judgments stated:
   the two submenu **names** (`Skins`, `Display`) are design's wording —
   requirements enumerates membership, not labels; the **separators** split
   layout / window / zoom so the one "rest" group still reads in three
   moves; and a **nested Zoom submenu was judged and not taken** — FR-017
   names the three entries as members of the second submenu, three items
   read flat beside the others, and one more level costs a click for no
   information (FR-017 itself lists "a nested zoom group" as optional
   design detail). The grouping is **structure only**: skins still ride the
   theme chain, layout the view field (T-037), fullscreen the shell-side
   window call, zoom this round's field — **no new crossing is claimed for
   the regrouping itself** (FR-017's own clause; the zoom reach is DS-022's,
   the fullscreen toggle is DS-021's).
   **Labels carry their chord as text, no activators (FR-017's rule, O22):**
   `Open…\tCtrl+O`, `Print…\tCtrl+P`, `Reload\tCtrl+R` — "the text is a
   label, never an accelerator" (the macOS arm spells `Cmd+…`, FR-001's own
   pairing), the platform renders no accelerator column of its own, and
   **no accelerator is declared on any File item** — including Open, whose
   previously declared `Some("CmdOrCtrl+O")` retires here (T-023's both-
   sub-causes record: it does not dispatch while the page holds focus, and it
   double-drew the chord beside any label we add). This step used to read
   "**The View entries carry no text** (neither selection has a keyboard
   route — FR-017's rule is conditional on one existing)" — true then for
   the skins and layout (neither has a chord, so neither takes text: their
   entries stay bare), **superseded by O24/O25**: the fullscreen entry carries
   `Full Screen\tF11` (macOS `Ctrl+Cmd+F` — FR-016's chords and FR-017's
   rule applied literally: the rule binds *any* entry whose feature has a
   keyboard route) and the three zoom entries carry `Zoom In\tCtrl++`,
   `Zoom Out\tCtrl+-`, `Reset\tCtrl+0` — label text only, **no declared
   accelerator on any of them** (the acting route stays the frontend chord:
   W10's F11 listener, W14's zoom chords). The shortcut route is the
   frontend-chord class (W3's Ctrl+O, W4 step 5, W10, W14, W16).
   **The menu bar's *third* menu — designed this round (O27 → DS-024):**
   requirements' O27 round added **FR-026 (Help → About)** with its route
   cited-not-solved; this delta round decides it (the shell-side message
   dialog — DS-024), so this build step draws it:

   The Help menu as a mermaid tree — its single About leaf, in menu order:

   ```mermaid
   flowchart TD
       help["Help"]
       help --> about["About        MenuItem, NO check, NO chord — About has no keyboard route, so FR-017's label rule yields the bare label #quot;About#quot;"]
   ```

   Judgments stated: the submenu **name** (`Help`) is FR-026's placement
   decision (the desktop convention — File keeps document-I/O, View keeps
   presentation), not a mechanism claim; the dispatch **id** is `about`; it
   carries **no mark and no record value** (About displays, never selects —
   there is no state a check could track, same reasoning as DS-021's plain
   action); and FR-017's two-submenu **View** structure stays exactly as drawn
   above (About is a bar menu, not a View entry). The dispatch arm is step
   3e; the generation and dialog flow are W18.
   **The O36 build (T-078) — File's growth, the Edit home and the four
   mnemonics** (items 4, 5, 11, 12, 16, 17, 22, 23 → DS-027 / DS-028):

   The File, Edit and Help menus as mermaid trees — every entry in menu order:

   ```mermaid
   flowchart TD
       file["File"]
       file --> opentctrlo["Open…\tCtrl+O      MenuItem (unchanged)"]
       file --> printtctrlp["Print…\tCtrl+P     MenuItem (unchanged)"]
       file --> reloadtctrlr["Reload\tCtrl+R     MenuItem (unchanged)"]
       file --> sep["─────────  separator"]
       file --> back["Back               MenuItem — enabled iff history non-empty        (item 12)"]
       file --> close["Close              MenuItem — enabled iff a document is presented  (item 23)"]
       file --> properties["Properties         MenuItem — enabled iff a document is presented  (item 16)"]
       file --> sep_2["─────────  separator"]
       file --> recent0["recent-0 … recent-{n}   MenuItem ≤ 10, labels = file names, from the record (item 11)"]
       edit["Edit"]
       edit --> find["Find               MenuItem, label #quot;Find\tCtrl+F#quot;        (item 5  → action:#quot;open_find#quot;)"]
       edit --> select["Select All         MenuItem, label #quot;Select All\tCtrl+A#quot;  (item 22 → action:#quot;select_all#quot;)"]
       edit --> copy["Copy               MenuItem, label #quot;Copy\tCtrl+C#quot;        (item 22 → action:#quot;copy#quot;)"]
       help["Help (gains one leaf)"]
       help --> keyboard["Keyboard Shortcuts MenuItem, NO check, NO chord — static text dialog (item 17)"]
   ```

   **Labels and mnemonics:** the Edit entries carry their chords as label
   text exactly as File's do (FR-017's rule — "the text is a label, never an
   accelerator"; no activator joins them, A7's never-intercepted chords stay
   frontend), Back/Close/Properties/recents/Keyboard Shortcuts carry **no**
   chord text (Back has no chord while item 13 is ungranted; Close none while
   item 21's arm is — the truth floors), and the **four top-level labels are
   built with their mnemonic markers** — `&File`, `&Edit`, `&View`, `&Help`
   — passed through muda verbatim (registry evidence in item 4's row: Win32
   reads `&`, GTK receives muda's `&`→`_` conversion, macOS strips it);
   submenus and leaf labels take no `&` (requirements fixes exactly the
   top-level set). **The enabled flags and the recent tail are (re)built at
   the one seam** — `sync_file_menu(record, state)` runs inside `present`
   after the transition, beside the title (DS-028), so no flag can describe a
   state the seam has not already seen.
2. **Mouse dispatch (the guaranteed route):** the user clicks an item with
   the mouse ⇒ muda delivers `MenuEvent` ⇒ the shell's `on_menu_event`
   (the `build_open_menu` pattern, main.rs:92) routes by id. T-023's
   disclosure rides here: the popup opening on click was evidenced, but
   *item-dispatch was never cleanly observed* — **AC-022's owner-run step
   verifies this leg end-to-end**, with T-023's step-2 title-bar
   discriminator carried to T-020 as written.
3. **Skin id ⇒ mark + write + pin:** `set_checked(true)` on the chosen
   `CheckMenuItem`, `false` on the other two (the menu always reads true
   about the current skin), `store_view_settings` persists `skin` (write-on-
   select — W17 step 4), then `Window::set_theme(Some(Dark) |
   Some(Light) | None)` — `None` = system, the Linux handler's own wording
   (`tao linux/event_loop.rs:976-985`). Plain Rust-side call: **no
   capability** (capabilities gate frontend IPC; main.rs:217's pin test
   stays exact), **no new message variant**, **no eval** — the three
   rejections of DS-014's
   candidate table.
3b. **Layout id ⇒ mark + write + a view-only `Render` (FR-024 → DS-020):**
   the same exclusive mark over the layout set (Infinite + the A4 modes — the pair FR-024 opened, three since O26), `store_view_settings`
   persists `layout`, then the shell emits `RenderView { payload: None,
   view: { layout: <chosen> } }` on the existing `shell-to-webview` channel —
   the message the page already listens to, in its widened shape: **the
   variant count stays five, the floor stays two, no eval**. The bridge routes
   it to `present`, which applies `view.layout` with W15 step 4's anchor rule
   and swaps nothing (no file read, no parse, no `present` of unchanged
   content). In `Empty` the flip is invisible (no content) and still applied,
   so the surface's derived value can never drift from the record.
3c. **Fullscreen id ⇒ read + toggle, NO mark, NO write (O24 → DS-021):** the
   handler reads `Window::is_fullscreen()` (`tauri window/mod.rs:1599`) and
    calls `Window::set_fullscreen(!current)` (`:2216`) — the same
    read-then-toggle the chord performs (W10 step 2), the same API the
    capability-gated command invokes, executed here as plain Rust. **No
    `set_checked` call exists for this item** (it is a `MenuItem`, not a
    `CheckMenuItem`) and **`store_view_settings` is not touched** (fullscreen
    is transient window state — FR-025's fence): no mark to go stale, no
    record growth, **no message** — the route adds exactly what FR-016 says
    it adds: "no crossing and no capability". The chord route (W10 steps 1–3)
    and this one drive *one and the same toggle* (AC-031's alternating
    cycle), each consulting the authoritative getter before writing.
3d. **Zoom ids ⇒ a view-only `Render` carrying a one-shot step (O25 →
   DS-022):** `Zoom In` / `Zoom Out` / `Reset` write **nothing** — no mark
   (DS-022's three reasons; the scale is never reported shell-side), no
   `store_view_settings` (the shell owns no zoom), no `set_theme` — and emit
   `RenderView { payload: None, view: { layout: <record layout>,
   zoom: In | Out | Reset } }` on the existing `shell-to-webview` channel,
   the message the page already listens to, in its widened shape: **the
   variant count stays five, the floor stays two, no capability, no eval**
   (the three rejections of DS-014's table — this id is candidate (a) for the
   second time, riding the field DS-020 added). `layout` goes along unchanged
   (the record's value — single writer, so nothing can drift); `zoom` is
   present **only on this click's emission** and never on a document render
   (step 1's build and W4's re-render emit `view` without it — `None` +
   `skip_serializing_if` ⇒ byte-identical to today's wire). The bridge routes
   it to `present`, which runs the **same functions the chords run** — `In` ⇒
   `stepZoom(+1)`, `Out` ⇒ `stepZoom(-1)`, `Reset` ⇒ `resetZoom()` — each
   applying the scale and writing `localStorage`'s `zoom` key in that same
   motion (FR-025's one value, one writer: the page), clamped and reset by
   the code that already implements W14 step 3. FR-018's oracle — "the same
   measured step the chord produces", "exactly as Ctrl+0 does", "the clamp
   holds on the menu route too" — is satisfied by construction: one
   implementation, two triggers.
3e. **About id ⇒ the shell's native message dialog (O27 → DS-024, W18):**
    `MenuAction::About` routes to W18's arm — a plain `MenuItem` (no mark:
    nothing selects), **no `store_view_settings`** (no record value — step 8's
    write-on-select covers skin and layout only), **no view-facing message of
    any kind** (the dialog is a native shell window; the page is untouched —
    the document stays displayed, `Empty` stays empty): the arm calls
    `app.dialog().message(<credits>).title("About MarkdownViewer").show(|_| {})`
    over the very plugin this same handler already drives for File→Open — the
    async `show`, **never `blocking_show` on the main thread** (DS-024 quotes
    the plugin's own rule). Every count statement below is untouched by this
    arm because it crosses *nothing*: five messages, two entries, six commands,
    no eval, no dependency — DS-024's accounting.
3f. **The O36 ids ⇒ their arms (T-078; items 5/11/12/16/17/18/21/22/23):**
    - `find` / `select-all` / `copy` ⇒ `pipeline::menu_view_action`, the
      **view-only `Render` with DS-027's one-shot `view.action`** — the same
      emit path step 3d already uses, so the variant count, the capability
      floor and the eval ban are untouched; `present`'s view-first arm runs
      `applyViewAction` (`openFind()` with item 20's prefill / select the
      document / dispatch the copy), and **copy's answer returns on the
      existing `WriteClipboard` message** — envelope out, message back, five
      messages the whole way (FR-017's quoted class).
    - `fit-width` ⇒ flip the shell's **session** fit flag, `set_checked` on
      the entry (no record write — FR-035(d)), and emit the same view-only
      `Render` carrying `view.fit_width` = `on`/`off` (DS-027); the page
      applies `data-fit`, scoped to infinite by CSS.
    - `back` ⇒ `pipeline::open_back` — pop the history, `Keep` mode, the one
      open pipeline re-runs (watch re-arms, FR-002 switch); inert (disabled
      entry) when the history is empty. No mark, no record, no crossing.
    - `close` ⇒ `pipeline::close_document` — drop the watch, state →
      `Empty`, `present` stages `RenderPayload::Empty` (the seam then
      re-titles and re-syncs this menu); disabled when nothing is presented.
    - `properties` ⇒ `show_properties` (`std::fs::metadata` → name / bytes /
      local modified time, `chrono`) and `shortcuts` ⇒ `show_shortcuts`
      (`SHORTCUTS_HELP` constant) — both DS-024-pattern dialogs, both
      crossing nothing.
    - `recent-{i}` ⇒ bounds-checked `run_open` on the session list's i-th
      entry (an unknown id is ignored, step 2's rule); the pick re-enters
      the normal open, so FR-006 owns a dead entry unchanged.
    None of these arms writes the record except through step 8's existing
    write-on-select (recents ride it), and none adds a variant, a capability
    or a store key of its own.
4. **The chain to the view:** theme change ⇒ `ThemeChanged`
   (`tao windows/event_loop.rs:2249`) ⇒ runtime-wry forwards to
   `webview.set_theme` (`lib.rs:4243-4254`, cfg windows) ⇒
   `COREWEBVIEW2_PREFERRED_COLOR_SCHEME` (`webview2/mod.rs:2053-2061`, wry's
   own doc `lib.rs:1816`: "This affects things like `prefers-color-scheme`")
   ⇒ the page's media query re-evaluates ⇒ **O8's existing change listener**
   (render-surface.ts:874) re-derives `data-skin` ⇒ variables swap. macOS:
   `set_ns_theme` pins `NSAppearanceNameDarkAqua/Aqua` app-wide
   (`tao macos/window_delegate.rs:360`); Linux: the GTK prefer-dark flag;
   both app-wide by Tauri's own doc (`webview_window.rs:2420`). The
   document stays displayed — no `present`, no parse, no envelope re-armed.
5. **The pin rule (FR-014's "explicit wins"):** while a choice is pinned,
   OS flips return early — `tao windows/event_loop.rs:2239-2241`
   `if from_settings_change_event && preferred_theme.is_some() { return; }`
   — unpinned (`None`), the same flips re-drive the chain (system follows the
   OS live). Disclosed side effect: the same call refreshes the native title
   bar (`tao windows/dark_mode.rs:134,165` `refresh_titlebar_theme_color`,
   `try_window_theme` `:118`) and menu bar
   (`window/mod.rs:2007`) where the platform propagates it, and it re-skins
   the page's native scrollbars and form controls (they ride
   `prefers-color-scheme` — arguably inside FR-014's "controls" scope) — more
   of FR-014's stated scope, delivered with no capability; DS-013's declined
   frontend route stays declined. Platform honesty: the Windows chain is
   registry-verified end-to-end; macOS/Linux propagation to WebKit's media
   query is app-wide platform behavior [known] — **owner-run AC-022** on the
   reference machine, FR-008 matrix elsewhere.
6. **Print id ⇒** `WebviewWindow::print()` (`webview_window.rs:2430-2435`) —
   the platform print dialog opens (W16; wry implements it per backend:
   `webview2/mod.rs:1932` / `webkitgtk/mod.rs:781` / `wkwebview/mod.rs:949`).
   Cancel changes nothing.
7. **Reload id ⇒** the shell runs **W4 step 5's arm directly** — same
   state-derived re-read, no message crossed to trigger it (FR-021: "with no
   crossing at all"); the answer travels out on the existing `Render`.
8. **Persistence is write-on-select, not write-on-quit (FR-025 supersedes
   this step):** this step read "**Nothing persists:** no config write
   (`set_theme` is window state; `tauri.conf.json` has no `theme` key
   [measured]) ⇒ quit ⇒ relaunch in system — the mark starts on **System** at
   build (step 1) because launch is always system". What stays true: no
   `tauri.conf.json` write, no `theme` key [measured] — the pin remains
   runtime window state. What is superseded: every selection writes the
   settings record in the same handler (steps 3/3b), the mark at build comes
   from that record, and a relaunch restores the stored skin and layout with
   both marks rebuilt (step 1); **only** a launch with an empty or absent
   record starts system + infinite (FR-025's defaults).

No new contract variant (the set stays five — five since AR-1's grant, T-039; C4's note; the `render` *shape*
widens under FR-024/DS-020 — `layout` — and again under FR-018/DS-022 — the
one-shot `zoom` — and **a third time under O36/DS-027** — `action`,
`fit_width`, `drag` plus the `empty` payload arm, item rows and DS-027's
sample table; restated in C4), no capability
entry, no eval, no dependency in this step — the round's one shell dependency
(`chrono`, item 16) is DS-028's disclosure, entering under O9's one motion —
and the **About** arm (step 3e, O27) crosses
nothing at all (a native dialog is not a message), so this accounting is
untouched by it too (DS-024). A menu feature whose value is **not
shell-owned** used to name a zoom menu entry as the declined example (W14) —
**that example is gone (O25 → DS-022)**: what remains of the rule is that such
a feature needs either a sanctioned *field* on the existing message (this
round's zoom: candidate (a), stated openly with its mirrors and samples) or an
explicit **architecture-amendment request**, never a message on this side of
it beyond the closed set (a fifth at that pass, a sixth since AR-1's grant,
T-039).

Traces: the menu source declaring **the two submenus with their eleven leaf
entries since O36** (three skin checks, three layout checks, the unmarked fullscreen item,
the three unmarked zoom items, **+ the Fit Width check**) **+ the bar's four
menus — File's growth (Back/Close/Properties disabled-or-enabled + the recent
tail), the Edit home's three leaves, and `Help` with its `About` and
`Keyboard Shortcuts` leaves (step 1's drawings — AC-033's headless declaration
half, plus the new AC-035/038/041/042 headless halves) + the four `&`
mnemonic markers (item 4's construction pin)**
+ the File titles
carrying their chord text + `Full Screen` and the zoom titles carrying theirs
+ the header losing
`#mv-skins` and `#mv-layout` ⇒ step 1 (AC-022's and AC-029's headless source
checks, AC-031's and AC-032's "entries are declared in the second group" pins,
plus AC-001's label check); item dispatch ⇒
step 2 (AC-022 owner-run — T-023's step 1); the mark moving with each
selection ⇒ steps 3/3b; the fullscreen toggle reaching the same window state
from the menu with no crossing ⇒ step 3c (AC-031 — DS-021's plain-action
answer observed there); the menu zoom step matching the chord's measured step
⇒ step 3d (AC-032 — DS-022); the About arm reaching the native dialog with
its credits and no crossing at all ⇒ step 3e (AC-033 — DS-024, W18); **the
O36 arms — Edit's three reaching the page on `view.action` (owner-run:
click Find opens the bar; click Select All selects; click Copy writes the
clipboard — AC-022's Edit legs), Fit Width's round trip (AC-043), Back's
steps (AC-039), Close's empty re-present with the watch released (AC-040),
Properties' and Keyboard Shortcuts' dialogs (AC-041/AC-042), the recents'
click-through (AC-038) ⇒ step 3f and its headless pins**; the
surface switching while the document stays
displayed ⇒ steps 3–4 (AC-022); the layout mark moving with the sheets
following ⇒ step 3b (AC-029); explicit-wins and system-follows legs ⇒
step 5; relaunch restoring both stored values with the marks agreeing (empty
store ⇒ system + infinite) ⇒ steps 1 and 8 (**AC-022's amended relaunch leg,
AC-030**; zoom's restored scale has no mark to agree with — DS-022) —
all under **AC-022**, **AC-029**, **AC-030**, **AC-031**, **AC-032**, plus print's
owner-run leg ⇒ step 6 (AC-025) and reload's error-view legs ⇒ step 7
(AC-026).

### W13 — link activation (FR-022, O18; DS-015)

1. **The surface (registry-verified):** the shell registers an inline Tauri
   plugin with `on_navigation` (`tauri-2.12.7/src/plugin.rs:442-463` —
   "Returning false cancels the navigation"; the example's own allow-rule is
   quoted there). The manager installs it on **every** webview regardless of
   how the window was created — `manager/webview.rs:601-629` wraps
   `pending.navigation_handler` so the builder handler and the plugin hooks
   both decide (config-created main window included). Tauri's builder-side
   surfaces exist too and are quoted for completeness:
   `WebviewBuilder::on_navigation` (`webview/mod.rs:535`,
   `F: Fn(&Url) -> bool`) and `WebviewWindowBuilder::on_navigation`
   (`webview_window.rs:266`). wry backs all three platforms:
   `with_navigation_handler` (`wry lib.rs:1309-1315`), Windows
   `add_NavigationStarting` → `SetCancel(!allow)` (`webview2/mod.rs:790,803`),
   GTK `connect_decide_policy` (`webkitgtk/mod.rs:562-565`), WKWebView's
   navigation policy delegate (`wkwebview/mod.rs:642`). This is requirements'
   mechanism (a) verified, not assumed — the frontend-relay fallback (b)
   stays T-003's rejected class, archived with its architecture flag.
2. **Href classification (mdcore, at render — pure):** pulldown-cmark emits
   `<a href>` verbatim; mdcore rewrites every href that has **no scheme and
   is not fragment-only and is not protocol-relative** — including
   leading-`/` paths, which requirements folds into "local hrefs … resolved
   against the source document's directory" — to
   `"/__mv_open/?h=" + encodeURIComponent(raw_href)`; `http(s):`, other
   schemes (`mailto:` …) and `#…` pass through untouched. The marker is
   origin-relative (mdcore stays origin-agnostic, D2) and the query form
   survives URL dot-segment normalization — **the page-origin problem this
   solves**: left raw, the browser would resolve a relative href against the
   app origin (`wry lib.rs:1824-1830` `with_https_scheme` doc: Windows
   `http://<scheme>.path`, macOS/Linux `<scheme>://path`) and clamp `..`
   against the *origin* root, destroying the source-relative meaning before
   the shell ever sees it.
3. **Click ⇒ the handler decides (every navigation, one place):** same-origin
   marker ⇒ shell percent-decodes the raw href, resolves it against
   `ViewerState::Document.path`'s parent directory (the state C3 already
   holds — shell-side resolution is the AC's chosen side: mdcore never sees a
   path, C4's no-path rule holds because the payload carries only the
   author's own link text), then gates it like W11's drop (is a file, `.md`)
   ⇒ pass: `run_open` re-entry — the *same* pipeline, old watch released,
   new path watched (FR-022's watch-switch rule restated); fail: cancel +
   the external default (below). `http/https` ⇒ cancel + spawn the default
   browser shell-side. Fragment `#…` ⇒ cancel. Any other scheme ⇒ cancel +
   system handler. App origin (the initial document load) ⇒ allow; every
   other navigation is decided — the page never navigates away.
4. **External default = `std::process`, no crate:** Windows
   `rundll32 url.dll,FileProtocolHandler <target>`, macOS `open <target>`,
   Linux `xdg-open <target>` — argument-array spawn, no shell string, so a
   document-authored URL cannot inject commands; **no dependency enters
   either tree** (architecture's D1 enumerates the shell's allowed edges —
   architecture.md:215 — so a new direct edge would be an architecture
   change, and `std` is not an edge; the local registry has no
   `open`/`webbrowser` crate to verify offline anyway), so O9's motion is
   vacuously clean — if
   implementation ever swaps in a helper crate, its license row lands in
   `deny.toml`/`system.md`/`verify.mjs` in one motion and the gate re-runs
   counted zero (requirements mechanism (a)'s own sentence). A spawn failure
   logs and ends the workflow — no invented error UI (Q-006; FR-022 defines
   no failure oracle).
5. **Anchors are routing-only, exactly as requirements states:** cancel
   where the platform delivers the navigation to the handler; where a
   platform does not deliver same-document fragment navigations, the outcome
   is observably identical — no heading id exists (Scope's fence (vi)), so
   there is no scroll target, no re-read, no re-render, the view stays
   unchanged. Scroll-when-target stays a prospective rule, vacuous today.

Traces: the resolution side's unit (raw href + source dir ⇒ target path)
and mdcore's marking unit (relative ⇒ marker; `http(s)`/`#…` untouched) ⇒
headless command 4 (AC-027's exact headless legs); the decision table
⇒ step 3's shell unit (`url, state ⇒ Allow | OpenLocal | OpenExternal |
Cancel` — QA-003: decision logic in Rust); the owner-run legs ⇒ step 3 —
click a local link (renders + the watch follows), click an http link
(default browser opens with that URL), click an `#…` anchor (view unchanged)
— all under **AC-027**.

### W14 — zoom (FR-018, O14/O18; DS-017 — the menu route added by O25, W14 step 6's decline superseded → DS-022)

1. **The chords:** frontend `keydown` in render-surface's existing handler
   (the class find's Ctrl+F rides — self-mounted, C5) —
   **Ctrl/Cmd + `+` or `=`** (browsers accept both; the shifted `+` and the
   unshifted `=`), **Ctrl/Cmd + `-`**, **Ctrl/Cmd + `0`** — each
   `preventDefault()`ed, browser-typical per O18. The modifier rule composes
   with W7's: those chords hold *exactly one* of ctrl/meta and no shift on
   `f`; zoom matches on ctrl-or-meta with `key` in the set, so no keydown
   satisfies both handlers, and none collides with the bridge's F11
   (both modifiers on macOS) or F5/Ctrl+R (no modifier) listeners.
   **The menu is a second trigger, not a second mechanism (O25, step 6).**
2. **The mechanism: the CSS `zoom` property on `#mv-document` only** — the
   content scales, the chrome (`#mv-chrome`, find bar) and the native menu
   do not (FR-018's scope sentence). Judged against the three named
   candidates: **`transform: scale`** rejected — layout does not reflow, so
   scroll extents and the find overlay's document coordinates desynchronize
   from the scaled paint, and print pagination computes from the unscaled
   layout; **root font-size scaling** rejected — mermaid SVGs carry fixed
   pixel geometry, so diagrams (FR-018 names them) would not scale;
   **`zoom`** chosen — it is layout-affecting (scroll extent, find rects and
   print all stay consistent), scales replaced SVG content with the box, and
   leaves text selectable and copyable unchanged.
3. **Bounded, clamping, exact reset:** design's numbers — range **50%–300%**
   in **10% steps** (FR-018 delegates the figures to this stage); a step past
   the bound holds the current scale — no error, no wrap, no growth.
   **Ctrl/Cmd + `0` restores `zoom: 1` exactly** — the same computed scale
   and layout as before the first step (the property at its default is not
   "close to" default, it *is* default).
4. **Remembered, frontend-owned (FR-025 supersedes this step):** this step
   read "**Session-only:** the scale is frontend state over a style property —
   nothing written, every launch starts at 100% (SW-007; FR-018's
   not-remembered leg)". The O21 owner word reverses it: the scale stays
   frontend state (no crossing — the shell never sees a chord), but every
   clamped step writes `localStorage`'s `zoom` key, and the module reads it at
   load and applies it before any content can exist (DS-020's ownership row:
   zoom is the one value *only* the page ever sees, so it is the one value the
   page stores). A launch with an empty or absent key starts at 100%
   (FR-025's default); nothing else about the property changes.
5. **Native hotkeys stay off the road:** WebView2's zoom hotkeys are
   disabled at their defaults — wry's `WebviewAttributes` ships
   `zoom_hotkeys_enabled: false` (`wry lib.rs:876`) and Tauri's config
   default is `false` (`tauri-utils config.rs:2456`, no key in
   `tauri.conf.json` [measured]) — so the frontend chords are the only
   **keyboard** zoom trigger (no menu accelerator can act either — T-023);
   page keydowns arrive despite WebView2's browser accelerator keys
   (`wry lib.rs:1772` default `true`) — *measured in this repo*: F5's chord
   works today (`bridge.ts:78-84` preventDefaults its keydown) and T-023's
   capture saw page keydowns under focus.
5b. **The wheel trigger (O36 item 7 → DS-030 (4)) — one zoom system:** a
   module-load `wheel` listener registered `{passive: false}`: Ctrl/Cmd held ⇒
   `preventDefault()` + `stepZoom(±1)` (the chord's own clamped, persisted
   step — one implementation, three triggers), otherwise return so a plain
   wheel still scrolls. Design's figure: **one wheel event with Ctrl held =
   one step** (the reference platform delivers one event per notch [estimate] —
   the signed 100-unit accumulation is the documented fallback if a target
   bursts; no budget either way). The *other* half of the one-zoom ruling is
   step 5's own quote, and it is decisive on Windows:
   `SetIsZoomControlEnabled(false)` follows from `zoom_hotkeys_enabled: false`,
   so WebView2's own Ctrl+wheel / Ctrl+± cannot act there at all ("the user is
   not able to zoom using Ctrl++, Ctrl+-, or Ctrl+mouse wheel" [known]) —
   leaving exactly one scale. macOS/Linux: wry marks that knob "Unsupported"
   on those targets, so the listener's `preventDefault` + steps are the whole
   mechanism there (quoted, never assumed) — if a platform still zooms
   natively, the Ctrl+0-after-wheel oracle fails and the finding carries
   **up**, never a second silent scale.
5c. **The readout (O36 item 19 → DS-029 (4)) — page-side only:** a single
   `#mv-zoom` span in `#mv-chrome` written **inside `applyZoom()`** — the one
   function every trigger passes (chord, wheel, menu step), so "updates with
   every zoom change" and "reads exactly 100 % after Reset" hold by
   construction; the module-load restore sets the launch value before any
   content. Always visible, no timer (a fade would cost a new number —
   DS-021's ruling applied), and **nothing reports the value shell-side** —
   DS-022's no-scale-crosses ruling honored, not reopened, so the menu
   construction still carries no zoom figure (the existing pin stays green and
   grows a negative: `mv-zoom` is referenced only from render-surface).
6. **The menu route (O25) — this step's decline, quoted then replaced:**
   **What it read (verbatim, the post-O20–O22 record):** "**No zoom menu entry
   (declined — reason updated, verdict unchanged):** FR-018 *may* offer one
   riding FR-017's mechanism, but the theme surface carries a color scheme,
   not a scale — and DS-020's view field carries only what the **shell** owns
   (`layout`), while zoom's steps happen page-side: a menu-driven zoom would
   need a webview→shell report *and* a shell→view push, i.e. exactly the
   count growth DS-014 refuses without an architecture amendment, paid twice.
   Declined with that reason recorded; the required chords stand — and because
   zoom is frontend-stored, no menu entry exists for it to disagree with (no
   split-brain mark by construction)."
   **O25 — "also, where is the zoom?" — overrides the verdict, and FR-018
   re-examines the reason under DS-020-shipped reality; the re-examination
   (both reasons quoted and judged) is DS-022, and its verdict is LIFTED.**
   What replaces the decline, in this workflow's terms: the View menu's three
   plain items (`Zoom In`, `Zoom Out`, `Reset` — labels carry their chords,
   no marks: 26 values cannot be marked, and nothing ever reports the scale
   shell-side) emit a **view-only `Render`** carrying the one-shot field
   `view.zoom: In | Out | Reset` (W12 step 3d), and `present` consumes it with
   the functions the chords already call — `stepZoom(+1)` / `stepZoom(-1)` /
   `resetZoom()` — so the clamp (step 3), the exact reset (step 3) and the
   `localStorage` write (step 4) all apply **unchanged on the menu route**.
   What the decline got right, kept: the shell still never learns the *scale*
   (no report, no mark, no store — the split-brain note above survives as a
   statement about the *value*, not about an entry), and the required chords
   still stand as the keyboard route.

**Compose rules (the three named):**
*zoom × mode* — orthogonal state: zoom scales the A4 presentation like any
other content (sheets keep their A4 proportions and scale with it —
FR-019's own sentence), switching mode never touches the scale and
switching zoom never re-chunks anything (W15's grouping is computed in
unscaled layout units); *zoom × find* — the overlay is drawn from
`getClientRects()` of live nodes in the same visual space the overlay is
painted in, so rects and highlight boxes scale together — no index rebuild
(the index holds node references, which zoom does not touch — DS-011's
invariant); *zoom × mermaid* — the resolved SVG is replaced content scaled by
the same layout property; no re-run, no re-render, and the copy control
rides along (W8 is unaffected); *zoom × persistence × print* — the stored
scale is a screen value only: **this used to read "the view-only `render`
carries no zoom field (the shell never learns the scale — DS-020)" — DS-022
supersedes it**: the view-only render now carries a zoom **step** on the one
click that asks for it (never a percent, never a persisted field — the shell
still never learns the *scale*, which is the part DS-020 protects), and the
print rules still pin
`zoom: 1` at `@media print` (DS-019 / W16 step 5), so a restored non-default
zoom changes nothing on paper, a menu-delivered step changes nothing on paper
either (the print stylesheet pins regardless of how the scale was set), and a
layout restore never re-scales.

Traces: chords and clamping have **no headless home in this project (no JS
unit runner — the honest-limit row below)**: lint + typecheck counted zero
with the handler present (AC-023's headless leg), **source inspection of the
three declared menu entries + their chord-as-text labels (AC-032's headless
leg) and the round-trip samples that pin the `view.zoom` vocabulary (DS-022's
accepts/rejects — the "stays inside the closed message set" half of that leg)**,
and the owner-run steps — press each chord in the live
application reading the scale before, between and after, confirming clamp
and exact reset, then quit and relaunch for the **remembered-scale leg
(AC-023's amended relaunch observation: the stored scale is back; empty
store ⇒ default — AC-030)** — and, since O25, **AC-032's menu leg**: choose
each entry in the live application and read the same scale steps, confirming
the menu route matches the chord route exactly and that a menu-set zoom
survives the relaunch (FR-025's one value) — and, **since O36 (items 7/19 →
DS-030 (4) / DS-029 (4))**: the wheel legs (Ctrl+wheel steps through the same
measured scale, clamp at the top, **Ctrl+0 after wheel activity restores
EXACTLY the pre-wheel default — the one-system proof**, plain wheel still
scrolls) and the readout leg (the percentage updates on every chord, wheel
notch and menu choice, reads `100 %` after Reset, observed **page-side** with
no zoom figure in the menu construction) — headless = the `{passive:false}`
wheel-listener pin, the `mv-zoom`-inside-`applyZoom` pin and its
shell-side negative — all under **AC-023**,
**AC-032** and **AC-030**.

### W15 — layout modes: infinite / DIN A4 portrait + landscape (FR-019, O15; trigger and persistence amended by FR-024/FR-025 — O20/O21; DS-016, DS-020; O26's mode set adopted at menu level by T-043 and its MECHANICS designed here by T-044 — DS-023)

1. **Where it renders: the frontend, not mdcore.** Mode *application* stays
   frontend (the attribute on the container); the mode *value* is now
   shell-owned view state, persisted in the settings record (FR-025 — this
   step's "session-only, not persisted" wording is retired: the requirement
   itself narrowed SW-007 to these three values — a set that reads five since
O36, this paragraph's judgment untouched). Putting sheets in the payload
   would make the *default* markup carry A4 structures (violating
   FR-019's zero-regression sentence — the default view must contain no
   sheet wrapper and no fixed page width) or require a second payload
   (two DOM copies — MEM-001 forbids the duplicate). mdcore stays
   `&str → html`, mode-independent (A-002's determinism unchanged: the same
   document always yields the same payload, in either mode).
2. **The switch, its trigger and its crossing (FR-024 supersedes this step's
   original text):** render-surface sets `data-layout` to the mode's wire
   string **verbatim** (`a4_portrait` / `a4_landscape`) or removes the
   attribute — infinite, the untouched default (DS-023 (a)'s vocabulary, one
   spelling end to end: no mapping table between the message and the
   attribute) on the document container. The
   trigger is the **View menu's layout entries — Infinite, DIN A4 Portrait,
   DIN A4 Landscape** (the pair FR-024 opened, widened to O26's three-mode set
   in requirements' final text), in FR-017's
   second submenu (O23's grouping is structure only: same ids, same marks, same
   crossing — and O26's mode set has since landed in requirements' own final
   FR-017/FR-019 text, so the three entries named above *are* the enumeration;
   the ids, labels and per-orientation geometry O26 additionally asks for —
   landscape sheet geometry, the window-width infinite rule, the AC-024 oracle
   flip and `LayoutMode`'s widened vocabulary — are **designed this round in
   DS-023**, woven into these steps) (the
   marking pattern FR-017's skins use), and the header's `#mv-layout` toggle
   **retires**: "the control leaves the header and the menu becomes the layout
   selector of record" (FR-024, per O20). This step used to prescribe "a small
   layout toggle in the app header" and to decline the View entry — "a
   View-menu A4 entry is declined for the reason DS-017 records for the zoom
   menu entry: the theme surface carries a color scheme, not a layout flag, and
   menu entries live shell-side" — **O20's owner word overrides that decline**
   (requirements records the override and both quotes side by side; the owner's
   requirement decides what design may pick from), so the header toggle is out
   and the View's layout entries are in (two then, **three since O26**); the rest of this workflow — the CSS sheets,
   the anchor rule, the default mode — is untouched. The click reaches the page
   on DS-020's pick (candidate (a)): the shell marks the entry, writes the
   record, and emits a **view-only** `Render` (`payload: None`,
   `view.layout` set) → the surface records the anchor, flips the attribute,
   re-scrolls (step 4) — no message *variant* added, no capability, no re-parse,
   no DOM swap; the shell never needs a payload to answer a menu click, and the
   page keeps no layout store of its own (single writer: the shell — no
   split-brain mark).
   **Infinite (default), as O26 restyles it (FR-019's rule, DS-023 (b)):**
   the attribute is absent **and the base rule is now the window's width** —
   the committed `max-width: 60rem` cap leaves `#mv-document` (`margin: 0
   auto` and the padding stay), so the content column follows the window
   wherever the content area was wider than the old cap; **narrower windows
   look as they did** (below the cap the two rules coincide — FR-019's own
   nuance). Same content, same order, same styling otherwise, continuous
   scroll; no sheet element exists in the markup at all (AC-024's static leg
   now reads: source inspection finds no wrapper and **no fixed or capped
   width — the base rule follows the window** — enforced in-gate by the
   command-4 no-cap source pin, with DS-023 (b)'s baseline manifest anchoring
   the shipped default from the first build that carries this rule).
3. **The A4 presentation is CSS over the same nodes, per orientation
   (DS-023 (a)):** two value selectors set the figures — **portrait: sheet
   width 210 mm, band pitch 297 mm** (FR-019's figure of record, O15's) and
   **landscape: sheet width 297 mm, band pitch 210 mm** (O26's "landscape"
   made measurable) — and ONE shared `[data-layout]` rule consumes them
   (`width: var(--mv-sheet-width)`; the visible separator is the same
   repeating background band one sheet height apart, now over
   `var(--mv-band-pitch)`), both figures defined at default zoom (FR-019:
   both widths are measured there), centered with the sheet gap outside the
   column — screen-scoped
   styling: the print stylesheet re-derives the column at page width and
   neutralizes both values in a single `[data-layout]` rule, so
   bands never double-print (W16 step 5). Content flows
   continuously across the bands — nothing is clipped or hidden at a sheet
   edge *by construction* (there is no edge that can clip: no box fences the
   content), scrolling reaches the document's end, every part stays
   present. **Judged against content-visibility, the one-DOM-copy mandate
   and MEM-001:** the CSS-only sheet wins on all three — the presented DOM
   is byte-for-byte the infinite-mode DOM (one copy, replace-never-merge
   untouched), `content-visibility` keeps culling off-screen blocks exactly
   as before (bands are backgrounds, not contain boundaries — no size
   containment to fight), and MEM-001's bound sees no new subtree. The
   alternatives were judged and rejected: **JS chunking** into real sheet
   wrappers moves the same nodes but re-runs on every async block settle
   (mermaid/katex heights change post-present → visible re-chunking), adds a
   measurement pass to maintain, and puts a wrapper element in the markup
   that AC-024's static leg has to keep excluding; **mdcore-side sheets**
   are rejected under step 1.
4. **The content-anchor rule (the round trip):** switching modes reflows
   the column width, so render-surface records the content region at the top
   of the view — the topmost visible block and its pixel offset — before
   applying the attribute, and re-scrolls to that block after layout settles.
   A4 → infinite → A4 (or either direction — an **orientation change
   included**, portrait ↔ landscape: same rule, same anchor — FR-019's
   three-mode round trip) lands on the same
   content region, nothing lost, nothing duplicated (the same nodes moved through
   one layout change — FR-019's round-trip sentence).
5. **Restored, not session-only (FR-025 supersedes this step):** this step
   read "the attribute lives for the session; relaunch starts in infinite
   (SW-007; FR-019's not-remembered leg)" — the owner's O21 reverses it: the
   relaunch restores `StoredSettings.layout`, the menu's marks are rebuilt
   from the same record at setup (W17 step 2), and a launch with an empty or
   absent record starts **infinite** (FR-025's launch default). **And since
   O26 a record written by an earlier build reads too:** the legacy stored
   `"a4"` restores as **A4Portrait** — the one A4 that existed when it was
   written (DS-023 (d)'s read-side mapping, with its reason; distinct from
   the malformed arm, which still yields the defaults). Nothing else
   about the attribute changes: it is still set only by `present`/the
   view-only update, never read from anywhere but the record-fed message.

**O26 supersession — RESOLVED (the follow-up touch is designed: DS-023, this
document's O26/O27 delta round; the block's old "deliberately NOT designed"
stance is what T-043 recorded and this round closes).** Requirements' final
FR-019 / FR-024 / AC-024 / AC-029 text (committed at 30461b5) superseded
three parts of the steps above, and each is now designed, quoted old → new:
**(i) three modes, not two** — `DIN A4 Portrait` (210 mm width, 297 mm band
pitch) gained `DIN A4 Landscape` (297 mm width, 210 mm band pitch — same
vertical stack, sheet geometry swapped): step 3 now draws **both** figure sets
as two `data-layout` values over one parameterized rule (DS-023 (a));
**(ii) infinite uses the window's width** — O26's own words "infinite uses
the size of the window" replace the base style's `max-width: 60rem` cap
(old: a fixed column capped at 60rem; new: the column follows the window,
narrower windows unchanged), which *changes the default rendering on purpose*
and flips AC-024's comparison basis (requirements restated it: the baseline
going forward is the **new** window-width default) — step 2's Infinite
paragraph carries the rule, and DS-023 (b) specifies the baseline capture
that pins it; **(iii) `LayoutMode`'s vocabulary widens** — the enum lives in
the contract's `ViewSettings` (C4): old wire `"infinite" | "a4"`, new wire
`"infinite" | "a4_portrait" | "a4_landscape"`, with the settings record's
stored value, both mirrors, the menu ids/labels and the round-trip samples
moving with it (the same class as T-037's shape move — DS-023 (c) enumerates
every site, (d) decides the legacy record's restore, (e) fixes the one-motion
sample re-pin beside DS-022's field). What T-043 itself took from O26 — the
**menu enumeration** (W12 step 1's three entries) — stands as written.

**O29/O30 supersession — TRUE PAGINATION (FR-019 rewritten + FR-020's
print-match clause, committed at 0d1433d; designed as DS-025).** Steps 1, 2,
4 and 5 stand (frontend application, the attribute + view-only flip, the
anchor rule, the record restore, the mdcore rejection). Step 3's **band
presentation and the constraint set it rested on are superseded**, and the
override is written on FR-024's recorded precedent:

- **The constraint override — quoted, with both anti-creep edges intact.**
  W15's decision carries the constraint verbatim: "CSS bands over the same
  nodes, **no wrapper elements, one DOM copy, `content-visibility`
  untouched**, the anchor re-scroll" (T-049's three-way quote: "no wrapper /
  no DOM mutation / content-visibility untouched", with its construction rule
  "no box fences the content"). FR-019 releases exactly two of them:
  "**'no wrapper elements' and 'no DOM mutation' are hereby overridden for
  the A4 modes** — page containers (or a fragmentation mechanism that
  structures the document) are permitted" — on the precedent this document
  already recorded for W15 under O20, quoted as requirements quotes it:
  "O20's owner word overrides that decline (the owner's requirement decides
  what the design stage is free to pick from)" (FR-024 — the same pattern,
  the same design decision reopened by the owner's requirement). **Both edges
  requirements draws so the release cannot creep bind this design unchanged:**
  (a) "the released constraints are the BAND design's — **the one-DOM-copy
  guarantee is not W15's to release** and stands absolutely" (DS-025
  invariant 1: the splitter MOVES, never clones — the copy count never
  moves); (b) "**infinite mode is untouched** — no pagination element and no
  page width enters the default view … so the override binds the A4 modes
  only, exactly as O29 scopes it: A4-only" (no pass, no container and no
  width exist in infinite — its zero-regression legs below are unchanged by
  this round). `content-visibility`'s constraint is **not** in the released
  pair: its fate is requirements' re-derivation, honored here — the spelling
  moves to page granularity (DS-025 invariant 2), the behavior never relaxes.
- **Old (step 3, quoted):** "The A4 presentation is CSS over the same nodes,
  per orientation (DS-023 (a)): two value selectors set the figures —
  **portrait: sheet width 210 mm, band pitch 297 mm** … and ONE shared
  `[data-layout]` rule consumes them (`width: var(--mv-sheet-width)`; the
  visible separator is the same repeating background band one sheet height
  apart …) … Content flows continuously across the bands — nothing is
  clipped or hidden at a sheet edge *by construction* (there is no edge that
  can clip: no box fences the content)". **New (from here on):** the A4
  presentation is **real page containers** — `--mv-band-pitch` leaves with
  the bands and its two numbers return as the sheet's own second dimension,
  FR-019's "real DIN A4 sheets (210 × 297 mm)", spelled
  `--mv-sheet-height` (portrait 210 × 297 mm, landscape 297 × 210 mm — the
  same figures, now box geometry instead of a repeat pitch, which is exactly
  what "the band-pitch figures leave with the bands (the widths stay; a pitch
  has no referent once content ends at the page end)" means); ONE shared
  `[data-layout]` rule still sets the container's width, and `.mv-page`
  boxes — created at RUNTIME by DS-025's pass, fixed height = the sheet —
  carry the content: a page's content ENDS at the sheet's bottom edge and
  resumes on the next sheet, **the separator IS the page boundary**, and the
  **gap between boxes** is the visible separation (sheet-versus-gap contrast
  ≥ 3:1 on both skins — T-049's measured bar carried over, measured by
  implementation with T-049's method). Clip-prevention moves from "no edge
  exists" to DS-025's binning guarantee ("content SHALL NEVER CROSS A PAGE
  END" plus the oversized-element rule — never silently clipped; no
  `overflow: hidden` may be introduced as a fallback). The zero-regression
  legs hold untouched: infinite has no container, no sheet width and no pass.
- **The interim stands until this motion — stated plainly.** T-049's
  strengthened separator CSS (the 10 px edge band with the centered 2 px
  `--mv-muted` rule, measured 6.11:1 bright / 6.15:1 dark) and T-050's
  margins-only fix (the tile pinned by `background-size: 1.5rem
  var(--mv-band-pitch); background-repeat: repeat-y; background-position:
  left top` so the mark paints in `[0, 1.5rem)` and never crosses text) remain
  the A4 presentation **until pagination ships** (FR-019's own words: "they
  stand for the current build, their gate pins stay green, and nothing here
  asks anyone to revert them early"); when DS-025's pass lands, this block
  supersedes them **in the same motion**: the `repeating-linear-gradient`
  band block leaves the shared `[data-layout]` rule, the container's side
  padding question leaves with it (T-050 coupled the tile width to
  `padding: 2rem {strip} 4rem` — the sheet boxes now own their geometry and
  carry the content inset themselves), and the gap takes over the
  separation duty.
- **`a4_page_edge_pin` (state.rs) — re-derived in that same motion, never
  left behind.** FR-019's own instruction: the band-era source pins "must be
  **re-derived to the new truth in the same motion**, never left behind
  asserting a mechanism this requirement no longer describes (implementation's
  round; the re-derivation is cited here, not performed)". Cited here in
  full so the re-derivation is a transcription, not a judgment:
  - **OLD assertions (band-era, quoted):** the shared `[data-layout]` body
    contains `background-image: repeating-linear-gradient(`, `var(--mv-muted)`,
    `var(--mv-border)`, `background-size:` coupled to the base rule's side
    padding (`padding: 2rem {strip} 4rem;`), `background-repeat: repeat-y`
    with `background-position: left top`; no box property
    (`box-shadow`/`border:`/`border-`/`outline` forbidden); one `<main>` and
    no sheet wrapper in the markup (`id="mv-sheet"`, `class="mv-sheet"`,
    `class="sheet"` absent); `content-visibility: auto` present.
  - **NEW assertions (pagination truth):** the band declarations are ABSENT
    from `[data-layout]` — a `repeating-linear-gradient` there now FAILS the
    pin, so the negative controls' direction flips (re-introducing the band
    is the regression) — while `--mv-sheet-width` + `--mv-sheet-height` and
    the `.mv-page` sheet rule (fixed height, the inter-sheet gap, the ≥ 3:1
    separation) exist; the print arm carries `break-after: page` for
    `.mv-page` with `break-after: auto` on the last and carries **no**
    `width: auto` / `background-image: none` flatten for `[data-layout]`
    (FR-020's reconciliation); the mode-scoped `@page { size: A4 …; margin: 0 }`
    rule exists print-scoped; `content-visibility: auto` present (reaching the
    page containers through `#mv-document > *`); still ONE `<main>` and still
    **no STATIC sheet wrapper in the markup** (containers are runtime —
    AC-024's leg unchanged); PLUS the new move-only pin: `cloneNode` absent
    from `frontend/render-surface/paginator.ts` (FR-019's one-DOM-copy made
    checkable). The census delta is recorded when it lands (updated in place
    vs. one added unit — never a silent swap).
- **T-063 STATUS NOTE (W15/DS-025) — THE SHEET-SHADOW FORK, OLD → NEW
  (quoted), owner's word on FR-024's recorded precedent.** **OLD:** this
  block ships the A4 sheet under "no box property (`box-shadow`/`border:`/
  `border-`/`outline` forbidden)" on both bodies — with the header's ground
  "the reference's own `.page { box-shadow: none }` says the same" (that
  quote is the reference's PRINT rule, `leistungsnachweis1_uebung1.html:657–697`)
  — and DS-025's separation is "the **gap between boxes** … (sheet-versus-gap
  contrast ≥ 3:1 on both skins)". **NEW (the owner's comparison, T-063,
  verbatim):** "check our rendering against the one from leistungsnachweis.
  in leistungsnachweis, a clean dina4 page is visible." — the reference's
  SCREEN rule is `.page { … box-shadow: 0 3px 14px rgb(0 0 0 / 45%) }` over
  its desk `html, body { background: #6d7278 }` (sheets inset from the
  window, desk visible left, right AND between), so the clean-page look the
  owner asks for INCLUDES the drop shadow and the mid-gray surround.
  **Shipped:** `.mv-page` (A4, screen) carries that value verbatim —
  decoration-only per css-backgrounds-3 §6.1.3 ("Shadows do not influence
  layout … Shadows do not trigger scrolling or increase the size of the
  scrollable overflow area"), so the exact-fit chain and DS-025's binning
  guarantee stand untouched — and the body outside the stack paints the desk
  (`body[data-mv-a4] { background: var(--mv-muted) }`, mirrored from
  `data-layout` by render-surface's `applyLayout` in the SAME flip: same
  record, no new message, no shell change; `data-mv-a4` is the name because
  `data-mv-layout` is AC-029's banned markup token, and a plain attribute
  selector holds at every Q-001 webview floor where `:has()` does not —
  Safari/WebKit ≥ 15.4 only, which macOS 12.0–12.2 and the Debian 11+-class
  WebKitGTK floors predate). `border:`/`border-`/`outline` stay forbidden on
  both bodies (layout — the exact-fit reason stands), `box-shadow` stays
  forbidden on the stack container, and the gap keeps its separation duty —
  the desk paints the SAME tone, so surround and gap read as one desk and
  T-049's measured 6.11:1 / 6.15:1 pair carries sheet-versus-gap AND
  sheet-versus-desk. `@media print` neutralizes BOTH additions beside the
  reference's own print rules (`box-shadow: none` on `.mv-page`; the desk
  returns to `var(--mv-bg)`), so paper stays white-on-white. **Both
  anti-creep edges intact:** infinite never carries `data-mv-a4` (applyLayout
  deletes it with `data-layout`), the base rule and infinite's reads stay
  byte-unchanged (P8), and `a4_page_edge_pin` re-derives in place — same
  test, census delta 0 — with the old/new quote and the new block (7)
  recorded on T-063.
- **Step 4 (the anchor) and step 5 (the restore) stand, with step 4 extended
  by DS-025:** after a pass the anchor restores through the `blockPage` map —
  the topmost visible block's page is scrolled into view first, then the
  offset inside it — so the round trip lands on the same content region
  *through the split* exactly as it did through the reflow, and "page breaks
  are re-derived at each switch, never remembered" is satisfied because every
  switch rebuilds the pages from the moved nodes (FR-019's O29 clause).
- **Step 3's screen-scoped print sentence is superseded on FR-020's point:**
  "the print stylesheet re-derives the column at page width and neutralizes
  both values in a single `[data-layout]` rule, so bands never double-print
  (W16 step 5)" → the screen's page boxes ARE the print pages (DS-025's
  same-model route; W16 step 5's new text below), and the old sentence's aim
  — nothing double-prints — is met by the band no longer existing.

Traces: the zero-regression leg (default markup/styles: no wrapper, **no
fixed or capped width — the base rule follows the window**, DS-023 (b)'s
command-4 source pin) ⇒ headless source inspection (AC-024's static leg) +
the shipped-default anchor ⇒ the baseline manifest's test-stage re-capture
(DS-023 (b)); both orientations' sheet widths (portrait 210 mm / landscape
297 mm), visible separation, end-reached scrolling, round-trip anchoring ⇒ the
owner-run step; **the menu listing the layout entries (Infinite, DIN A4 Portrait,
DIN A4 Landscape) with the current mode
marked, each selection moving the mark and the sheets, and the header
carrying no `#mv-layout` control ⇒ AC-029's owner-run step (its headless leg
is the source pin of the menu entries + the retired button in
index.html)**; relaunch-restores-the-stored-mode + empty-store ⇒ infinite,
legacy `"a4"` ⇒ portrait ⇒ **AC-030** (the settings unit pins the legacy read
— DS-023 (d)) — all under **AC-024**, **AC-029** and **AC-030**; and, since O29/O30,
real breaks at the sheet edges (both orientations), the no-empty-tail rule,
content never crossing a page end (default and zoomed geometry) and the find
round trip ⇒ **AC-034**'s headless source pins plus its owner-run step
(DS-025 states that acceptance's shape).

### W16 — print (FR-020, O16/O18; DS-019)

1. **The chord (the required route):** **Ctrl/Cmd + `P`** in
   render-surface's keydown handler (W14's class) ⇒ `preventDefault()` ⇒
   the page's own `window.print()` — the zero-crossing option FR-020
   makes required, browser-typical per O18. **Availability, split by what
   headless evidence can and cannot show:** WebView2's in-page entry is
   *proven by wry's own implementation* — wry's shell-side print on
   Windows **is** `self.eval("window.print()", …)`
   (`webview2/mod.rs:1932-1937`), so the platform wry ships supports it
   [measured]; Tauri's doc asserts the same cross-platform
   (`webview/mod.rs:1623-1626`: "`window.print()` works on all platforms")
   [known]; **WebKitGTK's in-page entry cannot be verified headlessly from
   this machine** (no WebKit source in the local registry; wry's GTK path
   deliberately uses the native `PrintOperation` instead — `webkitgtk/mod.rs:781-784`
   [measured]) → **flagged for owner-run design-verification**: FR-020
   already names it the unknown, and the fallback below is registry-solid on
   exactly that backend.
2. **The fallback and sibling: File → Print (the menu route).** W12 step 6
   calls `Webview::print()` shell-side — zero crossing, rides the one menu
   mechanism by construction. wry implements it on all three backends
   [measured: `webview2/mod.rs:1932` (in-page entry), `webkitgtk/mod.rs:781`
   (**native GTK dialog — independent of the in-page entry**, which is
   why it is the FR-020 fallback for the named unknown),
   `wkwebview/mod.rs:949`]. So: chord where in-page print is confirmed,
   menu everywhere; where in-page print turns out unavailable on the
   WebKitGTK owner-run, FR-020's rule ("falls to the menu route … still no
   fifth crossing") lands with evidence already in hand.
3. **The stylesheet (frontend, `@media print` — the chrome list is
   FR-020's enumeration, verbatim):** a rule hiding **`#mv-chrome` as a
   whole** — which contains the find bar `#mv-find` (query field
   `#mv-find-query`, match count `#mv-find-count`, Previous/Next/Close) and
   the skin row `#mv-skins` (defensive: the row left the header under
   FR-017 — the selector stays so the printed surface can never carry it
   if markup ever regresses); a rule hiding **`#mv-find-overlay`**; a rule
   hiding the per-block copy controls **`.mv-copy-corner`**
   and **`.mv-copy-chip`** (the classes render-surface creates —
   render-surface.ts:719); and **`#mv-document` stays shown** for printing.
4. **The color rule (judged and stated):** the print rules force the
   **bright surface** — white background, dark text, content colors as
   defined for that skin's variable set — regardless of the on-screen
   `data-skin`, and they set print backgrounds explicitly
   (`print-color-adjust: exact`) rather than relying on the browser's
   background-printing option: paper is a light medium and most printers
   drop fills, so pinning the light surface is what keeps dark-skin output
   legible and identical on every platform. The on-screen skin is
   unaffected (print rules are `@media print`-scoped — the same isolation
   the screen rules have).
5. **Pagination:** multipage documents paginate naturally across print
   sheets — no fixed print heights, no dropped content at a page break
   (the browser's own fragmentation; the layout adds no `break-inside`
   games the requirement didn't ask for — Q-006 discipline). The print rules
   also pin `zoom: 1` — the screen scale never leaks into pagination
   (DS-017's print-interaction judgment) — and re-derive the document
   column at page width, so the A4 screen bands (W15) never double-print as
   separators. Printing writes no file of its own — the destination belongs to the
   platform dialog (C-003 stands; this is not Q-006's export-to-PDF).

   **O29/O30 supersession of step 5 (FR-020's print-match clause — quoted
   old → new; DS-025's same-model route).** *Old (the step above):* "the
   browser's own fragmentation … re-derive the document column at page width,
   so the A4 screen bands (W15) never double-print as separators" — print
   chained its OWN breaks while the screen showed the bands. *New, in an A4
   mode:* **the screen's page boxes are the printed pages** — one page model
   for both media: each `.mv-page` box prints as one sheet
   (`break-after: page`, last box `break-after: auto`), the screen's
   inter-sheet gap is zeroed under print (`margin: 0` — the reference zeroes
   `.page`'s margin for the same reason), the shared `[data-layout]` rule
   keeps its sheet width (no `width: auto`, no `background-image: none` —
   neither has a referent once the boxes exist), and render-surface injects
   `@page { size: A4 portrait|landscape; margin: 0 }` **while — and only
   while — an A4 mode is active** (the dialog preselects A4; no user-agent
   margin can push a 297 mm box onto a second sheet ⇒ AC-034's "no blank and
   no double-paginated sheets"). `zoom: 1` stays for the reason DS-017 gives
   and now *supports* the match: the split is measured under uniform zoom, so
   the `zoom: 1` sheet carries the same block set as the screen sheet — same
   N, same breaks at any screen zoom (O30's goal). What survives of step 5
   verbatim: "no `break-inside` games … Q-006 discipline" (a `break-after`
   between whole boxes invents no fragmentation), the no-dropped-content
   floor, `zoom: 1` itself, and "Printing writes no file of its own" (C-003
   stands). What survives *because of the scoping*: outside an A4 mode
   nothing changes — no `.mv-page`, no injected `@page`, the browser's
   natural fragmentation exactly as written (FR-020: "Outside an A4 mode
   nothing changes … the headless `@media print` checks above stay exactly
   as they are").

Traces: the stylesheet's coverage (every enumerated element appears in a
print-hidden rule, `#mv-document` shown) ⇒ headless source inspection
(AC-025's quoted check); the chord, the light-surface preview with no
chrome, and natural multipage pagination ⇒ the owner-run step (press
Ctrl/Cmd + P with a multi-page document open) — all under **AC-025**; and, since O29/O30, the printed match itself — same N,
same breaks as the screen's A4 sheets ⇒ **AC-034**'s print leg (owner-run
preview oracle; headless = the source reconciliation of the band-era
flattening DS-025 quotes old → new);
WebKitGTK's in-page availability ⇒ the owner-run design-verification flag
above (never executed here).

### W17 — view settings: the stored record, startup restore, live switches (FR-024/FR-025; DS-020; **widened by O36 → items 11/15, DS-028/DS-029**)

The one workflow that owns storage end to end; W9/W12/W14/W15 cite it for
their restore legs — and since O36 it owns FR-025's **five** kinds: the
shell record's three (`skin`, `layout`, `recent`) and the page's two
(`zoom`, `positions`). Ordered steps, with the types they touch:

1. **Read (shell, once):** `view_settings(app)` → `StoredSettings` from
   `app_config_dir()/…` (tauri `path/desktop.rs:239` — the "suggested
   directory for your app's config files … `config_dir()/${bundle_identifier}`"
   [measured]); absent, unreadable or malformed ⇒ **launch defaults**
   (`skin = System`, `layout = Infinite`, **`recent = []`**) with one log line — never an error
   surface, never a retry loop (Q-006 discipline); **a record written before
   O36 simply lacks the `recent` key** (`#[serde(default)]`) and reads as an
   empty list — not malformed (the same "the record has history" reasoning
   DS-023 (d) applies to `layout`). **One value between
   malformed and default, decided by DS-023 (d):** a record whose `layout`
   holds the **legacy `"a4"`** written by pre-O26 builds is *not* malformed —
   it reads as **A4Portrait** (the only A4 that ever existed when it was
   written), by the read-side mapping in `settings.rs`; the write side always
   emits the new spelling, so the record upgrades on the next selection. Any
   other off-vocabulary string still falls to the defaults exactly as before.
2. **Marks and pin, before anything can paint (W17's ordering claim):** in
   the setup closure — which the registry places *after* the config windows
   are built (`tauri app.rs:2691` then `:2695`) and *inside* the event
   loop's `Ready` arm (`:1443`), i.e. before any further event or frame is
   processed — the menu is built with **both mark sets from the record**
   (three skins, one check per layout mode — the pair FR-024 opened, three since O26) and the stored skin pin is applied via
   `set_theme`. The owner therefore opens the View menu onto marks that
   already read true (**AC-030's "the View menu's marks read dark and DIN A4 Portrait"** — the O26-widened wording; the store still holds one `layout` value)).
   Since O23–O25 the same build also emits the **four unmarked items**
   (the fullscreen toggle and the three zoom entries — DS-021/DS-022): they
   read no record value, so they change this ordering claim not at all —
   there is no state for them to disagree with at startup (fullscreen starts
   windowed by FR-016's rule; the scale is the page's own at module load,
   step 3). **Since O36 the same build also reads `recent` and draws the
   File menu's recent tail from it** (item 11: "the shell rebuilds the menu
   from its own store at startup" — FR-025's widening, one read, one build),
   with Back/Close/Properties enabled-or-disabled from the (empty) startup
   state — DS-028 (4)'s rule, correct by construction because the state
   *is* `Empty` at build.
3. **First paint (page):** zoom comes from `localStorage` at module load
   (before any content exists); skin comes from the media query, which the
   step-2 pin set *before* the document's first evaluation (DS-020's measured
   chain + the attach-before-derive rule, W9 step 2); layout comes from the
   `view` field of the **first `render`** the presentation gate delivers
   (payload `Some` + `view` in one message) — so the first paint that shows
   content shows it in the stored layout (**AC-030's sheets/zoom legs**).
4. **Write-on-select (shell):** every skin or layout menu selection writes
   the record in the same handler that moves the mark (W12 steps 3/3b), and —
   **since O36** — every successful open writes it too when `recent` moves
   (`retain` + `insert(0, …)` + `truncate(10)` inside `open_succeeded`, then
   the same `store_view_settings`; item 11) —
   no quit hook, no periodic flush; a killed process loses only what was never
   chosen. Zoom steps write `localStorage` in the same frontend step that
   applies them (W14 step 4) — **including a menu-delivered step**: the View
   menu's instruction reaches `stepZoom`/`resetZoom`, which perform that same
   write (W12 step 3d; FR-025's one value whatever the route), while the
   fullscreen toggle writes nothing at all (it is transient window state —
   FR-025's fence, W10 step 8). **The page's second key (O36 item 15 →
   DS-029 (5)):** the reading position writes `localStorage["positions"]`
   coalesced to at most one write per animation frame on scroll (offset +
   span + layout under the content digest), and is read **once** in
   `present`'s document arm (hit ⇒ one-shot restore after final geometry;
   miss ⇒ top) — the store's bound (20 entries, least-recently-written) and
   its malformed-value drop follow the `restoreZoom` precedent. The shell
   never touches this key and never holds a digest (the path stays shell-side,
   the content stays page-side — the boundary the corrected cost names).
5. **Quit:** writes nothing (step 4 already did) — `set_theme` stays runtime
   window state, `tauri.conf.json` keeps no `theme` key [measured]; the
   position's last scroll write already landed (the rAF-coalesced window is
   one frame, disclosed in the row).
6. **Empty store ⇒ defaults everywhere:** system skin, default scale,
   infinite layout, **an empty recent list and no position records**, and the
   marks say so (FR-025's WHERE-clause; AC-030's
   second Given).

Traces: the record read + defaults + **the legacy `"a4"` ⇒ portrait restore**
+ both mark sets at build + **the recent tail rebuilt from the store at
startup** ⇒ headless source pins (the settings unit — with
DS-023 (d)'s legacy-read pin **and O36's `recent` round-trip / absent-key /
no-content pins** — the menu-entry and label pins —
*Verifiability*); the three restore legs with the marks agreeing, then the
cleared-store launch ⇒ **AC-030's owner-run step** (set the values, quit,
relaunch, read back; clear the store, relaunch, read the defaults) — **plus
AC-030's two O36 legs**: the recents survive a relaunch (open two, quit,
relaunch, click) and the position restores on a **hash hit** / opens at the
top on a **hash miss** (item 15's row names the store-shape pins);
NFR-PERF-003/001 re-run unchanged with persistence present (no new number —
one small file read and two `localStorage` reads, both off any measured
envelope's trigger).

### W18 — About: build-time credits → embedded text → menu arm → native dialog (FR-026, O27; DS-024)

1. **Generate (build plane, before the binary exists):** `npm run build`
   chains `tools/gen-credits.mjs` after the bundler — read the manifests and
   the two locks (`cargo metadata --offline --locked --format-version 1`;
   `package-lock.json` with each license read from the installed package,
   the same read step 6's inventory performs) → deterministic
   `src-tauri/credits.txt` (header + `npm` / `npm dev` / `Cargo` sections,
   every entry `name version — license` verbatim from the tree). A manifest
   edit made without a regeneration is caught by gate command 6 (freshness:
   regenerate-in-memory vs the committed file ⇒ counted error, remedy
   printed) — the file cannot drift from the locks while the gate is green.
2. **Embed (compile):** the shell compiles the file in with `include_str!` —
   the credits are binary data, not state: no store, no runtime read, no path
   (FR-025's five records stand and none of them is this file; C-003 untouched). A missing file fails at
   compile time — the honest failure point, before any dialog can lie.
3. **Build (setup — W12 step 1):** the menu bar gains its **Help** menu (its
   third *then*; the bar carries four since O36's Edit home) —
   `Help ▸ About` — a plain `MenuItem` with id `about`, bare label (About has
   no keyboard route, so FR-017's label rule yields no chord text). No mark,
   no record value, nothing to rebuild at startup.
4. **Click (dispatch — W12 step 2 → 3e):** muda delivers the id ⇒
   `menu_action("about")` ⇒ `MenuAction::About` ⇒ the arm:
   `app.dialog().message(CREDITS).title("About MarkdownViewer").show(|_| {})`
   — `kind: Info` + `buttons: Ok` by the plugin's own defaults, the async
   `show` the plugin's docs sanction for the main thread (never
   `blocking_show` there). The dialog is a native shell window: **no message,
   no capability, no eval, no crossing** — the page is untouched (a presented
   document stays displayed; `Empty` stays empty), no record write, no mark.
5. **Close:** the callback is a no-op — About is pure display. FR-026's rule
   in one line: it reads and displays, it never writes; nothing persisted,
   nothing re-rendered, no envelope re-armed (no new number either — a menu
   click re-arms no envelope).

Traces: the generation + freshness ⇒ gate 6's in-step check (C8) and the
*Verifiability* credits row; the menu declaration + the no-crossing arm ⇒
command-4 source pins (W12 step 1/3e — AC-033's headless half); the live
dialog ⇒ **AC-033**'s owner-run step (credits visible with a document open
and with none). Error behavior: stale credits ⇒ gate failure naming the file
and the remedy; missing credits ⇒ compile failure at the embed; the message
API offers **no failure signal** (fire-and-forget callback — the plugin's own
design, read this round), so the dialog's actual appearance is precisely what
AC-033's owner-run leg observes, on the same API File→Open already ships on
all three platforms (DS-024's evidence).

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
| `Refresh` with no current state | `Empty`: silent no-op (nothing to present); `Unreadable`: the arm's retry rule — re-run the recorded entry (`Open`/`Gated`), a still-broken file re-presents the same visible error, a healed one replaces it, `retry: None` (multi-item drop) re-presents the recorded error; no field distinguishes startup from manual, so one state-derived rule serves both (FR-021, AC-026) | SW-004; DS-019; C3 presentation gate; W4 step 5 |
| bridge `listen` subscription rejects | logged console-local; no startup request goes out and no message can reach a page with no listener — no retry loop, no invented UI | Q-006 discipline; C3's presentation-gate fix |
| Find query matches nothing | count reads zero with a no-match indication; the bar stays open — a result, not an error | FR-012, AC-017 |
| Diagram rasterization fails (`toBlob` yields null / the SVG will not decode) | no `mv:write-clipboard` event, no message, no crash; the control no-ops and no error UI is invented | FR-013 has no failure oracle; Q-006 discipline; W8's containment note |
| Clipboard write fails in the shell (plugin `Err`, decode failure) | `ClipboardError` logged, workflow ends; document and files untouched | FR-013 (write-only, AD-006); Q-006 discipline |
| Skin selected, then the OS preference flips (or the reverse) | the pinned theme short-circuits the OS update upstream (`tao windows/event_loop.rs:2239-2241` early-return) so the explicit `dark`/`bright` choice wins; unpinned (`system`), the same OS events re-drive the chain — one computed skin at a time, on the media query | FR-014, AC-019, W12 step 5 |
| Menu item clicked but its dispatch does not reach the shell (T-023's open question: child-HWND refusal vs empty-at-runtime `HACCEL` affects *accelerators*; click dispatch was confounded, never cleanly observed) | owner-run AC-022 closes the leg on the reference machine; nothing in the design depends on accelerators, and a dispatch failure changes no state silently — the menu mark and the surface simply stay where they were | T-023 both-sub-causes record; AC-022's owner-run step |
| External open spawn fails (`rundll32`/`open`/`xdg-open` missing or exits non-zero) | logged, workflow ends; no crash, no invented error UI, document untouched | FR-022 defines no spawn-failure oracle; Q-006 discipline |
| Local link target fails the gate (not a file, not `.md`) or the open fails | navigation cancelled + external default for gate failures; an accepted target that fails to read enters the `Unreadable` retry path exactly like any open (W6(a)) | FR-022, AC-027, W6(a) |
| Anchor activated — platform may or may not deliver same-document fragment navigations to the handler | cancelled when delivered; where not delivered, no heading id exists (Scope's fence (vi)) so nothing scrolls, nothing re-reads, nothing re-renders — observably identical, view unchanged | FR-022, AC-027, W13 step 5 |
| Zoom step beyond the clamp (50 % / 300 %) | the scale holds at the bound — no error, no wrap, no growth past the bound | FR-018, AC-023 |
| Print dialog cancelled | no state change, no message, document untouched | FR-020 (the dialog is optional input) |
| Unknown language tag on a fenced block | the block stays plain code with no badge — an unhighlighted block is not a rendering failure | FR-023's rule (FR-007 stays reserved), DS-018 |
| `setFullscreen` rejects (capability absent, platform refuses) | the bridge logs it and the workflow ends; no message, no crash, no invented error UI; window state unchanged — a platform that fails the toggle or the geometry restore is a finding that carries up, never shell bookkeeping | FR-016 has no failure oracle; Q-006 discipline; architecture's fullscreen section |
| The **menu** route's fullscreen call rejects (`is_fullscreen`/`set_fullscreen` `Err` shell-side) | logged, workflow ends; no mark and no record exist for this item to leave wrong (DS-021), window state unchanged — identical containment to the row above, on the second route | FR-016 (no failure oracle for either route); Q-006 discipline; DS-021 |
| A view-only `render` arrives carrying `view.zoom` | the step applies through the same `stepZoom`/`resetZoom` the chords call — clamped, persisted, `layout` compared so nothing else moves; in `Empty` it behaves exactly as the unconditional chord handler does today (scale on an empty surface, no error, no invented UI) | FR-018 (the trigger behaves the same in the named case); AC-032; DS-022 |
| Settings record written by a pre-O26 build (`layout: "a4"`) | reads as **A4Portrait** (DS-023 (d)'s read-side mapping) — never the malformed arm, never a silent downgrade to infinite; the next selection writes the new spelling and the record is upgraded | FR-019/FR-025; AC-030 (the settings unit pins both halves) |
| About credits stale or missing (`src-tauri/credits.txt` out of step with the locks) | caught **before any runtime exists**: stale ⇒ a counted error inside gate 6 (freshness check, remedy named); missing ⇒ compile failure at `include_str!` — never a dialog showing wrong credits, never a runtime surface | FR-026's consistency rule; AC-033 (gate 6); DS-024 |
| `Window::set_title` rejects (platform refuses) | logged where it happens, the workflow ends, the title keeps its previous value — fail-visible to the title reading, never a crash; presentation itself is untouched (the payload was already staged) | FR-027 has no failure oracle; Q-006 discipline; DS-028 (1) |
| A recent entry's file has since vanished / been renamed | the pick re-enters the ordinary open path ⇒ FR-006's visible error, window responsive, nothing crashes; **the entry stays in the list** (kept, not dropped — design's stated choice under FR-030, so a healed path is pickable again and only the cap/MRU rule ever removes it) | FR-030's dead-entry rule; AC-038's last leg; DS-028 (3) |
| A history entry's file no longer reads (Back to a stale path) | the same open path ⇒ FR-006's visible error — "a stale entry never fails silently"; history keeps its entries (nothing is popped twice) | FR-031's interaction clause; AC-039; DS-028 (2) |
| Back / Close / Properties delivered with no referent (defensive: a platform dispatching a disabled item) | no-op — no dialog, no state change, no error surface (the menu already prevents it by being disabled) | FR-031/032/033's "inert … never an error"; DS-028 (4) |
| `fs::metadata` fails for Properties (the displayed file vanished underneath) | one log line, no dialog opens — this design invents no error dialog for an edge no requirement covers (FR-033's floor is a *displayed* document's facts); the visible error for the vanished document itself is the watcher's FR-006 path | FR-033 has no such oracle; Q-006 discipline; DS-028's dialog clause |
| Go-to-page entry outside `1…m` (or `m == 0`) | clamped to the existing sheet (`0`/empty ⇒ last valid or no move); never a crash, never a blank view — and with zero sheets the control is hidden | FR-019 allows clamp *or* visible refusal; AC-024's position leg; DS-029 (3) |
| The positions record is malformed, or the digest key is absent | the bad entry is dropped with one log line and the open proceeds as a **miss** (top) — the `restoreZoom` precedent, never a partial guess | FR-025's miss rule; AC-030's hash-miss leg; DS-029 (5) |
| `localStorage` unavailable (page store) | default scale + no position restore, each with its existing log line — the surface keeps working (the zoom row's failure rule, now covering both keys) | DS-020's Failures row; DS-029 (5) |
| A platform still zooms natively under Ctrl+wheel (macOS/Linux exposure) | the one-system proof fails observably (**Ctrl+0 after wheel activity does not restore the pre-wheel default**) → a finding carried **up** to requirements/architecture; this design never tolerates a second live scale and never patches it with a mirror of either value | FR-018's one-zoom ruling; AC-023's wheel legs; DS-030 (4) |
| F3 / Ctrl+G (or Alt+← after a grant) never reach the page on a target | the probe records the datum (browser accelerator, quoted); the requirement's guarantee stands and the fix (if any) is an architecture-shaped ask — never a silently dead arm and never an unlisted chord in the shortcuts dialog | FR-012's repeat floor; FR-034's truth floor; DS-030 (2), row 3/13/17 |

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
| `launch::decide` + `text_command` + `select_document` + `resolve` — **OLD row until T-077: `LaunchArgs::parse` \| shell units \| 0 args ⇒ `None`; first argument wins; OsString-safe; no flag grammar** | shell units | `Open([])` ⇒ the empty viewer with no document work; the **first switch token** decides (each help/version signature pinned; an unknown switch ⇒ `UsageError` + exit `2` + **no window**); the first file argument wins and the extras are named on stderr; path-shaped `/docs/x.md` and `.\x.md` arguments stay file arguments; OsString survives byte-for-byte (classification runs on the lossy view only); a relative path resolves against the **launching** process's directory | 4 |
| `open_path` error mapping | shell units | missing / permission / non-UTF-8 / I/O ⇒ the right `ReadErrorKind`; read-only | 4 |
| **`drop_intake` acceptance gate (W11)** | shell units, the FR-015 filter rule's lane | one path only, file-not-directory, `.md` extension ⇒ accepted set identical to the dialog filter; every rejection ⇒ `NotTextFile` before any read; gate never writes | 4 |
| **`to_payload` (DS-001)** | shell units | field-by-field projection; both `RenderPayload` arms; span dropped, block id preserved; enum variants equal across crates | 4 |
| `ViewerState` transitions | shell units | watcher armed only in `Document`; disarm on every exit from `Document`; `block_errors` reset per presentation | 4 |
| **presentation gate + `Refresh` arm (C3, since the first-render fix; retry rule since FR-021)** | shell units | `stage` holds before page load and flushes once, emits straight out after; the `Refresh` arm re-derives per state — `Document` ⇒ re-run the open path, `Unreadable` ⇒ re-run the recorded retry entry (`Open`/`Gated` re-yield the same kind; `retry: None` re-presents), `Empty` ⇒ no-op — so a post-subscription startup request yields an emission whenever the state holds a presentation (`Empty` stays a no-op) and startup/manual need no intent field (the live ordering itself is W2's AC-010 run; the two retry cells are AC-026's new units) | 4 |
| contract round-trip (architecture's C4 check) | ipc-contract units driving the mirror under Node | sample JSON for every variant parses on the Rust side and against the TypeScript mirror, byte-identically; drift fails. Sample set = **all five messages**: webview→shell = the four unchanged (`refresh`, `block_error`, `write_clipboard` with both `text` and `image_png`) plus AR-1's field-less `open_dialog` (T-039) = **five accepts**, and shell→webview = **three accepts on the new render wire** — `payload: Some(<document-form>)`, `payload: Some(<unreadable-form>)` (**both `RenderPayload` arms kept** — the crate's own "plus both `RenderPayload` arms" rule, lib.rs:156-159/:226-228, is spent by nothing here), and `payload: None` + `view` (the view-only update) — so the driver runs **eight accepts** (**nine since O23–O25**: the zoom-carrying view-only form joins as DS-022's fourth shell→webview accept, the other three byte-identical; **ten at the combined O23–O25 + O26 endpoint — one motion, DS-023 (e)**: DS-023's landscape view-only accept joins, `{"render":{"payload":null,"view":{"layout":"a4_landscape"}}}`, so every layout value crosses byte-exactly — `infinite` in both payload-carrying samples, `a4_portrait`/`a4_landscape` in the view-only forms, the zoom form re-pinned in the same pass); rejects: the three constants the shape change cannot misread (`"open"`, the cross-channel sample **re-cast to the new render wire** so it fails on direction, `{"write_clipboard":{"clip":"x"}}`), **two re-shaped so each fails for its intended fault** — `BAD_DIAGNOSTIC_KIND` now carries a valid `payload` + `view` and fails on `kind: "mystery"`, and the unknown-state sample is now `{"render":{"payload":{"state":"nonsense"},"view":{"layout":"infinite"}}}` failing on the `state` tag (not on missing fields) — **plus one new reject** `{"render":{"payload":null,"view":{"layout":"nonsense"}}}` pinning the new `layout` vocabulary cross-mirror: **five Node rejects / seven Rust closed-set asserts** — **six Node rejects / eight Rust closed-set asserts** since O23–O25, the `view.zoom` vocabulary reject joining (`{"render":{"payload":null,"view":{"layout":"infinite","zoom":"nonsense"}}}`, layout valid so it fails on `zoom` only — DS-022 counts the movement) — **and one more at the O26 endpoint (DS-023)**: the legacy `{"render":{"payload":null,"view":{"layout":"a4"}}}` fails on the layout vocabulary on BOTH mirrors — the wire refuses the old string while the settings record reads it as A4Portrait (DS-023 (d)) — giving **seven Node rejects / nine Rust closed-set asserts** in the same single motion (AR-1's grant adds an accept, not a reject — it "touches neither reject"; a non-object `payload` is rejected by serde's type check itself, so it earns no pin of its own). The crate's count and shape texts ("six accepts … four out-of-contract payloads must be rejected" as this round first found them, plus "both `RenderPayload` arms", its diagram and canonical-payload lines) moved **in the same implementation motion** — same-file shape texts per the review hand-off, explicitly NOT an architecture hand-off — and AR-1's grant (T-039) moved the count texts once more (**eight accepts / five rejects / five variants** — and **nine accepts / six rejects / five variants** since O23–O25's `zoom` field); and **ten accepts / seven rejects / five variants** at the combined O26 endpoint (DS-023's widened layout vocabulary landed with that field in ONE motion — the legacy `"a4"` wire reject is the seventh) — while the claim under test is unchanged in kind: the closed set is tested at its current size, **five variants** — and **eighteen accepts / ten Node rejects / twelve Rust closed-set asserts** at the **O36 endpoint** (DS-027, one motion): shell→webview gains the `action` accept per value (`open_find`, `select_all`, `copy`), the `fit_width` accepts (`on`, `off`), the `drag` accepts (`enter`, `leave`) and the empty payload accept `{"render":{"payload":{"state":"empty"},"view":{"layout":"infinite"}}}` — 13 shell→webview + 5 webview→shell = **18**; the reject side gains the three vocabulary rejects (`action: "nonsense"`, `fit_width: "toggle_now"`, `drag: "hover"` — each failing on its own string with `layout` valid) = **10 Node rejects**, the same three asserted in Rust = **12 closed-set asserts**; five messages, five variants throughout at the O36 endpoint - **and twenty-three accepts / twelve Node rejects / fourteen Rust closed-set asserts at the O41/AR-4 endpoint** (DS-031(f)'s one-motion census, T-099): shell→webview gains the tab-list state accept (+1 = 14 renders accepts, 23 total), webview→shell gains `tab_action`'s two accepts (+2 = 9) plus its `action`-vocabulary reject (+1) and the `TabInfo`-shape reject (+1 = 12 Node rejects), the same two asserted in Rust = 14; **eight messages, eight variants throughout** (render + the seven webview→shell variants, AR-4's seven→eight flip at T-095) - **and twenty-four accepts at the O42/AR-5 endpoint** (T-107's sample arithmetic, one motion): the tabs sample gains its sibling carrying `TabInfo`'s optional `path` (+1 render accept), Node rejects stay **12** and Rust closed-set asserts stay **14** (BAD_TABS still fails on its missing `label`/`active`; a non-string `path` fails the mirror's type check inside the same accept) | 4 |
| **`withGlobalTauri` pin (DS-002)** | shell unit reading `tauri.conf.json` | `app.withGlobalTauri == false` | 4 |
| **capability-floor pin, expected set (DS-002, since O11)** | shell unit reading `capabilities/default.json` | the permissions array is exactly `["core:default", "core:window:allow-set-fullscreen"]` — no `dialog:*` / `http:*` / `fs:*` creeps in; the set change and the config land in one round, so this unit is what fails if either half moves alone | 4 |
| **`ClipboardPort` write mapping (DS-009/DS-010)** | shell units with a recording fake port | `Text` ⇒ exactly one `write_text`; `ImagePng` ⇒ exactly one `write_image`; **no read call ever**; a tiny fixture PNG decodes through `Image::from_bytes` to its pinned width × height | 4 |
| **`WriteClipboard` listener dispatch (C3)** | shell units over the deserialized message | a `{"write_clipboard": …}` payload reaches the port byte- and string-identical; unknown/garbled payloads never reach it (the enum is closed) | 4 |
| **menu dispatch routing (W12, DS-014/DS-020/DS-021/DS-022)** | shell units over the id→action map | each id routes to exactly one action (skin ⇒ mark + record write + `set_theme`; **layout ⇒ mark + record write + a view-only `Render` with `payload: None` and `view.layout`**; **fullscreen ⇒ `is_fullscreen`-read + `set_fullscreen` toggle, NO mark, NO record write**; **zoom ⇒ a view-only `Render` with `payload: None` + the one-shot `view.zoom` step carrying the record's layout, NO mark, NO record write**; print ⇒ `Webview::print`; reload ⇒ the refresh arm); an unknown id is ignored; no path crosses for any of them and no variant is added | 4 |
| **fullscreen menu-hide sync (W10 step 4a, DS-026)** | shell units over the builder source + the sync's own body (the `config_pin`/source-pin precedent) | **positive**: the `.on_window_event(` closure matches `tauri::WindowEvent::Resized` **and** `tauri::WindowEvent::Moved` and calls the sync, whose body contains `is_fullscreen()`, `is_menu_visible()`, `hide_menu()`, `show_menu()` — and `toggle_fullscreen`'s region calls the same sync **after** `set_fullscreen`; **negatives**: the sync body carries **no mirror** (no `static` / `AtomicBool` / `Mutex<bool>` / `OnceLock`), **no timer** (no interval/sleep loop — DS-021's new-number fence) and **no crossing** (no `.emit(` / `emit_to(` / `invoke(` — already covered on the same region by `drop_arms_add_no_new_crossing_route`) | 4 |
| **`StoredSettings` read/write (W17, DS-020; legacy restore since O26 → DS-023 (d))** | shell units over a temp config dir | read ⇒ the stored `skin`/`layout` (the three-value layout vocabulary); **the legacy `"a4"` record reads as A4Portrait — a fourth unit pins that read beside it**; absent/unreadable/malformed (any layout string off all four spellings) ⇒ launch defaults (System/Infinite/**empty `recent`**) with one log line, no error surface, **and a pre-O36 record without the `recent` key reads as empty (not malformed)**; write ⇒ the enum strings round-trip (`layout` emitted as `infinite`/`a4_portrait`/`a4_landscape`) — **OLD claim until O36:** "the record never contains a path or document bytes (C-003)" → **NEW:** the record also carries `recent` (item 11 — order preserved, capped at 10, `to_string_lossy` strings) and **still never document bytes, window geometry or window state** (C-003 stands: paths and nothing else, FR-030's own words) — while the page-side `positions` store is pinned by DS-029 (5)'s own unit (digest keys only, `offset`/`max`/`layout` values, cap 20, malformed entry ⇒ drop + log) so the **no-path pin binds both stores, each in its own lane** | 4 |
| **`route_navigation` decision (W13, DS-015)** | shell units, pure function over `(url, state)` | marker ⇒ resolve vs the source dir + gate; `http(s)` ⇒ external browser; fragment ⇒ cancel; app origin ⇒ allow; every other scheme ⇒ external system open; the app page is never allowed to navigate away after the initial load | 4 |
| **relative-href resolution (W13)** | shell units | a raw href from a document in a subdirectory joins onto that directory (`./x`, `../x`, `docs/x` all land right — *including* `..`, which origin-resolution would have clamped); an absolute `http(s)` href and an in-page anchor are untouched (mdcore's marking unit pins the same triple on the parse side) | 4 |
| **href marking (DS-015)** | mdcore units | scheme-less non-fragment hrefs ⇒ marker form with the raw text recoverable; `http(s):`, other schemes and `#…` byte-identical; output stays deterministic (A-002) and path-free (D2) | 4 |
| **`language-*` emission (DS-018)** | mdcore units | a fence tagged `rust`/`ts` ⇒ `class="language-…"` on the `pre>code` (the surface highlight.js consumes); a mermaid fence stays a placeholder without it (existing assertion `mdcore/src/lib.rs:602`) | 4 |
| **source pins: markup + menu + labels + print stylesheet + the window-width base + About + the pagination path (AC-001/AC-022/AC-024/AC-025/AC-029/AC-031/AC-032/AC-033/AC-034)** | shell units reading files, the config-pin pattern (`main.rs config_pin` precedent) | `frontend/index.html` carries no `id="mv-skins"` row **and no `id="mv-layout"` control**, and **the base `#mv-document` rule carries no `max-width` and no fixed `width` (the window-width default — AC-024's static leg, DS-023 (b)) with both `[data-layout="a4_portrait"]`/`[data-layout="a4_landscape"]` value selectors present**; the menu-building source declares the View menu's **two submenus with their eleven leaf entries since O36** — the skin submenu's three skin checks, the second submenu's three layout checks (Infinite, DIN A4 Portrait, DIN A4 Landscape), the **unmarked fullscreen item** (handler a shell-side `is_fullscreen`/`set_fullscreen` call — no message for the route) and the **three unmarked zoom items** — **plus the bar's `Help` menu (its third at O27; the bar's fourth since O36's Edit home) with its `About` and `Keyboard Shortcuts` leaves (ids `about`, `shortcuts`), and the About arm containing the dialog call and NO emit/channel write (DS-024's no-crossing pin)**; the three File titles carry their chord text (`Ctrl+O`/`Ctrl+P`/`Ctrl+R`) **and the fullscreen/zoom titles theirs** (`F11`, `Ctrl++`, `Ctrl+-`, `Ctrl+0`) with **no declared accelerators** (About carries no chord text — it has no route); the stylesheet's `@media print` block contains each element of FR-020's hide-list and keeps `#mv-document` shown**, and since O29/O30 (AC-034's headless legs + DS-025) the shipped frontend source carries the pagination path for BOTH A4 values (the pass keyed to `a4_portrait`/`a4_landscape`, `unpaginate` on the infinite arm), `frontend/render-surface/paginator.ts` contains no `cloneNode` (the move-only pin — FR-019's one-DOM-copy made checkable), the band-era `a4_page_edge_pin` is re-derived to the pagination truth (no `repeating-linear-gradient` in `[data-layout]`; `--mv-sheet-width`/`--mv-sheet-height` + the `.mv-page` rule present; the print arm carrying `break-after: page` / `:last-of-type` `auto` and the mode-scoped `@page { size: A4 …; margin: 0 }` present; `content-visibility: auto` still present; no `width: auto` / `background-image: none` flatten on the A4 arm) with the census delta recorded**, and since O36 (T-078 → DS-027…DS-030) the O36 pin set: the menu-building source declares the **four `&`-marked top-level labels** (`&File` `&Edit` `&View` `&Help`), the **Edit trio** with chord text (`Find\tCtrl+F`, `Select All\tCtrl+A`, `Copy\tCtrl+C`) and **no accelerator object anywhere**, **File's Back / Close / Properties + the recent tail**, **Help's Keyboard Shortcuts**, and **Display's Fit Width**; `SHORTCUTS_HELP` covers FR-034's floor list, carries **no pending chord** (`Ctrl+W`, `Alt+←` absent) and every listed chord has a shipping arm — with `Ctrl+C`/`Ctrl+A` pinned the other way (no interception anywhere in `frontend/`); `present` contains the `set_title` call in its transition section and `frontend/` writes **no `document.title`**; the query's Escape branch **stops propagation** and the document arm checks `findState.open` before dispatching `mv:escape` (bridge: the listener + `isFullscreen` gate, no new import); the F3/`g` arms call `openFind`/`moveCurrent` and claim those keys exactly once; the nav keys are claimed once each, `preventDefault`ed, with the input-focus guard; the wheel listener registers `{passive:false}` and calls `preventDefault` before `stepZoom`; `#mv-toc` (+ toggle + filter), `#mv-pagepos` and `#mv-zoom` exist in the markup with **`mv-zoom` referenced only from render-surface** (never the shell); the TOC derivation reads **elements, not ids**; the fit rule is `:not([data-layout])`-scoped while the base `#mv-document` rule stays uncapped (AC-024's pin scoped to the base rule); the go-to jump calls `getElementById`; the source-copy arm rebuilds the fence from `data-mv-source` + the kind constant and joins the `.mv-copy-*` print hide-list; the heading-link button's text content is **empty** (`::before` glyph); `positions`' stored shape carries only `offset`/`max`/`layout` (no path, no file name); the `drag`/`action`/`fit_width`/`empty` wire spellings appear only in the contract samples and their two mirrors | 4 |

**Beside command 4 — the gate's other lanes for this round (no seventh
command):** the **credits-freshness check** runs *inside* gate command 6
beside the npm license inventory (DS-024: regenerate-in-memory vs the
committed `src-tauri/credits.txt`, stale ⇒ counted error with the remedy
named — system.md's step-6 description gains this check at its next sync,
flagged verbatim in C8), and the **AC-024 baseline re-capture** is a
**test-stage tool**, never a gate command (`tools/capture-baseline.mjs
--check`: field-by-field manifest diff, screenshot hash asserted only
`--reference` — DS-023 (b)); the gate's piece of AC-024 is the command-4
source pin named above.

**By lint — gate command 5:** the D4/D5 import denial and the DS-002
global-API ban, as configuration of `eslint.config.js`, exactly where
architecture's conformance table places them — and, since the gate-gap round
landed the TypeScript parser, the same config lints the O8 code (W7's find,
W9's skin derivation, W8's controls and rasterizer), O11's chord handler
(W10, incl. its `@tauri-apps/api/window` import inside `bridge/`), and —
since FR-018/FR-020/FR-023 — the zoom/print chords, the layout switch, the
anchor re-scroll and the highlight pass, with **no
seventh command**; the npm side adds nothing to the command itself: the
inventory step already walks `package-lock.json`, so the `highlight.js`
entry is counted where every other package is (DS-018's one motion).

**Honest limit (architecture's, restated so this design does not pretend
otherwise):** the six-command gate has no JavaScript unit runner. The
webview's own behaviour — badges, replacement, paint-first ordering, and
since O8 the find walk (W7), the skin derivation (W9) and the copy controls with
their rasterization (W8), since O11 the fullscreen chord handler (W10), and
since FR-018–FR-023 the zoom chords and clamp, the A4 switch and its anchor
re-scroll, the print chords and the highlight token pass —
is covered by that lint, by the fixture-driven
packaging and performance gates and by the test stages; keeping decision
logic in Rust (QA-003, AD-004) is what keeps that gap small — `ClipboardPort`
(DS-010) exists precisely so the clipboard edge does not sit in the gap, and
`route_navigation` (DS-015) exists for the same reason: link *decisions*
are pure shell units, only their execution is live.
End-to-end wiring (the right event names, the right payload shape —
`write_clipboard` among them — in the real app) is exercised by those same
fixture runs.

**Webview-side homes — where W7/W8/W9/W10 and the O13–O19 frontend rows get
checked (and why W11's
drop has no webview home at all), stated as homes (the no-JS-unit-runner
limit stands):**

| Behaviour | Test home (honest) | Gate lane |
|---|---|---|
| W7 find — indication, count N, document-order walk with wrap, zero-match | AC-017's fixture-driven run (planted term, known N); its non-regression clause = AC-010/AC-011 re-run with search present | 5 (lint of the TS), packaging/performance runs, test stages |
| W8 copy — three payloads reaching the clipboard | AC-018's real-app run (selection text / diagram PNG / exact markup / checksum); the Rust seam (port mapping, listener dispatch) is command 4 above | 4 (Rust seam), 5 (lint), test stages |
| W9 skin derivation — launch = stored pin (or OS default with no record), media-driven switches, live OS flip, restore-on-relaunch | AC-019's run over the document surface's computed colors (its relaunch leg now observes the remembered skin); the *selection* half (mark + record write + theme pin) is W12/AC-022 | 5 (lint), test stages |
| W10 fullscreen - chord enters and exits (F11 / Ctrl+Cmd+F), chord-alone exit, document stays displayed, skin/search untouched, **and the MENU BAR hidden on entry / restored on exit on both routes (since T-053 → DS-026)** | AC-021's real-app run on all three OSes (enter, restore geometry, cycle twice, relaunch windowed - **unchanged by FR-025**: fullscreen is not one of the three remembered values); the chord *handler* itself has no JS unit home - lint only. **The O24 menu route has no webview home either - it is shell-side by decision (DS-021), so its observations are AC-031's owner-run step and its no-crossing/no-mark claims are the command-4 dispatch unit + source pins above. The menu-hide sync (W10 step 4a) is shell-side the same way: headless = the command-4 pin row above (positive + no-mirror/no-timer/no-crossing), live = AC-031's / AC-021's owner-run legs plus the P-corner probe (DS-026 (f))** | 4 (shell seam), 5 (lint of the TS), test stages |
| W11 drag-and-drop open — switch, watch follows the dropped path, rejected drop visible, recovery, checksums unchanged | AC-020's real-app run (drag fixtures onto the view; native events are consumed shell-side, so there is **no frontend file to lint or unit** — that absence is the architecture decision, AD-009); the gate itself is the command-4 shell unit above | 4 (Rust gate), test stages |
| W12 menu dispatch + theme chain — item mark moves, surface switches, document stays displayed, explicit-wins / system-follows, marks true after relaunch (+ the two-submenu View menu with its eleven leaf entries since O36 (Fit Width joins), the layout ids, the unmarked fullscreen + zoom ids, **the O36 ids — Edit's trio, Back/Close/Properties, `recent-{i}`, Fit Width, `shortcuts` — and the four `&` top-level markers**, chord-as-text labels) | AC-022's / AC-029's owner-run step (mouse selection in the live app, surface colors + menu mark + sheets — the step that also closes T-023's item-dispatch leg), plus **AC-031's and AC-032's menu legs** (the fullscreen toggle and the three zoom entries clicked in the live app); the id→action map, the settings write and the no-cross/no-capability accounting are command 4 + source pins above | 4 (map + source pins), 5 (lint), test stages |
| W14 zoom — scale steps, clamp, exact reset, remembered-scale restore, **and (since O25) the three menu entries driving the same steps** | AC-023's owner-run step (chords pressed in the live app, scale read before/between/after, relaunch read-back) **+ AC-032's owner-run step (the menu route clicked, same readings — and the relaunch leg with a menu-set zoom)**; headless = lint/typecheck counted zero with the handler present, plus the `localStorage` key's presence in the source, **the three entries declared with their chord labels (source pin) and the round-trip samples pinning `view.zoom`** | 4 (round-trip), 5 (lint), test stages |
| W15 A4 layout — portrait 210 mm / landscape 297 mm sheets, **true pagination (since O29/O30: content breaks at the sheet ends, the gap is the visible separation)**, end-reached scroll, round trip, menu-driven switch, stored-mode restore, **and the window-width infinite default (since O26)** | AC-024's static source inspection (default markup/styles carry no wrapper and **no fixed or capped width — the base rule follows the window**, the in-gate no-cap pin of DS-023 (b)) + AC-029's headless pins (View entries in the menu source, `#mv-layout` gone from index.html) + the **baseline manifest's test-stage re-capture** (DS-023 (b) — geometry/fields portable, screenshot hash `--reference`) + their owner-run geometry/mouse steps (both orientations) **+ the O29/O30 pagination legs — headless: the shipped source carries the pagination path for both A4 values, the band-era `a4_page_edge_pin` re-derived to the pagination truth with the census delta recorded, the move-only (`cloneNode`-absent) pin, and FR-020's print reconciliation present in source (AC-034's named headless legs; DS-025 states the whole acceptance shape — what pins headlessly vs what the owner runs, print-preview oracle included); owner-run: AC-034's geometry, no-crossing, tail, zoom and find legs** | 5 (lint), source inspection, test stages |
| W16 print — chrome hidden, light surface, multipage pagination **(in an A4 mode: the screen's sheets = the printed pages, since O29/O30)** | AC-025's stylesheet source pin (command 4 above) + owner-run Ctrl/Cmd+P step **+ AC-034's print leg (DS-025): headless = the A4 print arm reconciled in source (no `width: auto` / `background-image: none` flatten, `break-after: page` + the injected `@page { size: A4 …; margin: 0 }` present) beside AC-025's untouched checks; owner-run = the print-preview oracle (same N sheets, same breaks as the screen, no blank/double sheets — both orientations, both skins)**; WebKitGTK's in-page `window.print()` availability = the owner-run design-verification flag (DS-019), never executed here | 4 (source pin), 5 (lint), test stages |
| Highlight pass (inside `present`, DS-018) — token colors on tagged fences, unknown tag plain, copy unchanged | mdcore's `language-*` emission unit (command 4) + AC-028's owner-run step (colored tokens, three skins legible via DS-012's contrast method, exact text copied); the npm inventory counts the engine's license | 4 (emission unit), 5 (lint), npm inventory (step 6), test stages |
| W13 link decisions (the pure part) | command 4's `route_navigation` + resolution units above; the live legs (click opens, browser spawns, anchor unchanged) are AC-027's owner-run step | 4 |
| Find/skin/copy *control* code obeying D4/D5 + DS-002 | command 5's configuration (import denial, global-API ban) over the `.ts` tree — same rules, new files | 5 |
| The figure-canvas rule (DS-012) holding across skins | visual/fixture review of the rendered diagram in each skin (contrast is the observable; no new number) | test stages |

**Workflow oracles:**

| Workflow | Oracle (requirement AC id) |
|---|---|
| W1 cold start, no argument | **AC-012** (NFR-PERF-003: window shown and interactive ≤ 1.5 s) |
| W2 shell path-launch | **AC-016** (FR-011: rendered, no dialog); the cold leg also **AC-012** and **AC-010** (NFR-PERF-001) |
| W3 in-app open dialog | **AC-001** (FR-001 render + **this round's keyboard-route leg**: Ctrl+O opens the same native dialog — design's proposal is W3 step 1's field-less `OpenDialog` request, live since architecture granted **AR-1** (T-039); headless: the label text `Ctrl+O` on the File title; the dialog legs are owner-run) + **AC-002** (FR-002 replace); its failure leg **AC-006** |
| W4 re-render on disk change | **AC-011** (NFR-PERF-002 ≤ 300 ms with the 100 ms debounce inside it) |
| W5 association-open | **AC-016** (FR-011 runtime leg); the registration half **AC-015** (FR-010, packaging gate) and **AC-009** (FR-009 artifact) |
| W6(a) unreadable file | **AC-006** (FR-006: visible error, responsive window, recovery) |
| W6(b) malformed mermaid/math | **AC-007** (FR-007: both spots badged, rest renders, no crash), plus **AC-003 / AC-004 / AC-005** for the healthy mermaid/math legs the same pipeline serves |
| W7 in-document search | **AC-017** (FR-012: indication + count N, document-order walk with wrap, zero with a no-match indication) — and its non-regression clause is **AC-010 / AC-011** running unchanged with search present |
| W8 copy, three payloads | **AC-018** (FR-013: selection text as plain text, diagram as image data with no mermaid source, exact `$$\int_0^1 x\,dx$$` markup; file checksum unchanged ⇒ C-003) |
| W9 skins | **AC-019** (FR-014 + **FR-025's amended relaunch leg**: OS-dark launch surface, runtime bright/dark/system switches with the document displayed, live OS flip, **relaunch restores the stored skin with its mark — and an empty/absent record starts system**; the old "relaunch in system — not remembered" wording is superseded) |
| W10 fullscreen toggle | **AC-021** (FR-016: chord enters, the same chord alone exits with no title-bar/chrome button, document stays displayed with no reload, skin and search unaffected, geometry restored, cycle twice, relaunch windowed - no new numbers **(and, since T-053 / DS-026, this run also observes the MENU BAR gone on F11 entry and restored on exit - no new AC text: FR-016's "the view fills the screen" carries the rule)**. **FR-025 leaves this row's relaunch leg untouched by decision**: fullscreen is transient window state, not one of FR-025's remembered records (three values then, five since O36) - "FR-016's fresh-launch-windowed rule stands untouched" (requirements), so AC-021 still observes *windowed* on relaunch) **+ AC-031** (FR-016's menu leg, since O24: the View-menu toggle enters and exits the same window state, both routes alternating over one toggle with the document displayed throughout and no crossing added for the route — the owner-run step also records design's mark-vs-action answer: **plain action, DS-021** - relaunch still windowed. **SINCE T-053 / DS-026, AC-031 GAINS THE MENU-HIDE LEG**: the menu route's fullscreen state **arrives with the menu bar GONE (File/View/Help absent)** and the second choice **RESTORES it**; over the alternating cycle (menu in / chord out / chord in / menu out) **the bar follows every step on both routes** - headless legs = the existing menu-building / no-crossing pins **plus the new sync pin (W10 step 4a) and its no-mirror / no-timer / no-crossing negatives**; live legs = the N-menu step and the re-keyed P-corner probe (DS-026 (f)). The requirements AC-031 sentence does not yet carry this clause - **flagged for requirements' next touch** (DS-026 (f)(i); non-blocking, this row routes the observation meanwhile) - relaunch still windowed) |
| W11 drag-and-drop open | **AC-020** (FR-015: B replaces A with none of A's content or badges left, a change to B on disk refreshes — the watch follows the dropped path, a `.png` or folder drop shows a visible FR-006 error with a responsive window and no silent swallow, a later valid drop opens it, checksums unchanged before and after) |
| W12 menu dispatch (skins / layout / fullscreen / zoom / print / reload) | **AC-022** (FR-017: View opens onto **the two grouped submenus** — the skin submenu listing dark/bright/system with the active skin marked, the second submenu carrying the rest — choosing bright switches the surface while the document stays displayed and the mark moves, system follows the OS, **relaunch restores the stored skin with the mark agreeing (empty store ⇒ system)**, header has no skin row — plus the headless source pins and the File-title label pins, and this step also closes T-023's item-dispatch leg) **+ AC-029** (FR-024: the layout entries **in the second submenu**, both selections moving mark and sheets together, header carries no `#mv-layout`) **+ AC-030** (FR-025's mark-agreement legs) **+ AC-031** (the fullscreen id's shell-side route) **+ AC-032** (the three zoom ids' view-only route); its print half **AC-025**'s owner-run, its reload half **AC-026**'s error-view legs, its Ctrl+O label half **AC-001**'s headless check, and its **About arm (step 3e) half ⇒ AC-033's declaration + no-crossing pins** (the live dialog half is W18's row) |
| W13 link activation | **AC-027** (FR-022: relative href resolves against the source document's directory headlessly, `http(s)`/anchor untouched, license row if a dependency enters — here none does; owner-run: local link renders with the watch following, http opens the default browser, anchor leaves the view unchanged) |
| W14 zoom (chords **and**, since O25, the View menu's three entries) | **AC-023** (FR-018: two distinct measured scales, stepping down, exact reset to the pre-zoom default, clamped at the maximum with no error, **relaunch restores the stored scale — empty store ⇒ default scale** (FR-025's supersession of "relaunch at default") — the scale/chord observations are the owner-run step; headless = lint/typecheck counted zero) **+ AC-032** (FR-018's menu leg: `Zoom In` scales by the same measured step as Ctrl++, `Zoom Out` steps back, `Reset` returns exactly to the pre-zoom default, the clamp holds on the menu route, and a menu-set zoom survives relaunch as the same single value — owner-run step; headless = the three entries + their chord labels in the menu source and the round-trip samples that keep `view.zoom` inside the closed message set — DS-022's field plus DS-023's vocabulary land in ONE motion, so the sample set this leg rides is the combined **ten-accept / seven-reject** endpoint, DS-023 (e)) |
| W15 layout modes | **AC-024** (FR-019's **restated** basis: the default follows the window — no sheet wrapper, **no fixed or capped width** — static source inspection + DS-023 (b)'s in-gate no-cap pin; portrait sheets **210 mm** wide and landscape sheets **297 mm** wide at default zoom, each with visible separation and end-reached scroll, the round trip portrait → landscape → infinite → portrait on the same content region — owner-run geometry; the zoom × mode legs; **relaunch restores the stored mode, empty store ⇒ infinite, legacy `"a4"` ⇒ portrait** — FR-025 + DS-023 (d) — and the **baseline manifest** anchors the shipped default from the first window-width build, re-captured headlessly at the test stages (DS-023 (b))) **+ AC-029** (FR-024's menu legs: **the three layout entries** listed in the second submenu and marked with their `layout-*` ids, selections swap sheets and marks together, no `#mv-layout` control in the header — headless source pins + owner-run mouse step). **O26's supersessions — landscape geometry, the window-width infinite rule, AC-024's restated basis and the widened `LayoutMode` vocabulary — are DESIGNED this round (DS-023); this row quotes them as designed, closing the earlier "follow-up touch" flag** **+ AC-034** (FR-019's true-pagination scenario since O29/O30 — designed as DS-025: **headless** legs = the shipped frontend source carries the pagination path for both A4 values, the band-era `a4_page_edge_pin` re-derived to the pagination truth with the gate's census delta recorded, and the move-only (`cloneNode`-absent) pin; **owner-run** legs = no rendered content crosses a sheet's bottom edge (both orientations, and again at a non-default zoom), the sheets displayed are exactly those the content needs — every sheet carries content, no empty trailing sheet, a partially filled last sheet is the expected tail — plus the find leg: same match set and count as infinite, next/previous landing on the match, re-derived after the switch and never stale) |
| W16 print | **AC-025** (FR-020: every enumerated chrome element appears in a print-hidden rule with `#mv-document` shown — source pin; owner-run: Ctrl/Cmd+P opens the platform dialog with the light-surface preview, chrome absent, paginating with all content present) **+ AC-034's print leg (since O29/O30, DS-025)** — headless: the A4 print arm reconciled in source (no `width: auto` / `background-image: none` on `[data-layout]`, `.mv-page`'s `break-after: page` + `:last-of-type`'s `auto`, the mode-scoped `@page { size: A4 …; margin: 0 }` injection) beside AC-025's untouched checks; owner-run: **the print-preview oracle** — an A4 paginated mode ⇒ Ctrl+P ⇒ the preview shows the same N sheets with the same page breaks as the screen, content never crossing a page end on paper, no blank and no double-paginated sheets, both orientations and both skins (O30's goal made observable) |
| W17 view settings (store → restore → live switches) | **AC-030** (FR-025: set skin/zoom/layout in one session, quit, relaunch — surface dark, stored scale, portrait DIN A4 sheets **and** the View marks agreeing; then clear the store ⇒ system + default scale + infinite with the marks saying so; headless: the settings unit (read ⇒ values or defaults **+ the legacy `"a4"` ⇒ portrait read, DS-023 (d)**) + the menu/label/button source pins; NFR-PERF-003/001 re-run unchanged) |
| **W18 About (credits → embed → arm → dialog)** | **AC-033** (FR-026: **headless** — the credits source `src-tauri/credits.txt` exists and names every direct dependency of both manifests with its license, matching the locked tree: executed by gate 6's freshness check (regenerate-and-compare — coverage + consistency by construction) + the menu-source declaration pins (`Help`, its `About` leaf, the no-crossing arm); **owner-run** — open Help → About live with a document open and with none, the components and licenses visible) |
| Reload retry cells (inside W4/C3's arm) | **AC-026** (FR-021: disk edit + Ctrl+R and F5 show the changed content, empty-view Ctrl+R is a silent no-op, an error over a healed document replaces with content, a still-broken one keeps its visible error — units for the two new cells + the existing `refresh_with_a_presented_document_re_runs_the_open_path` anchor) |
| Highlight pass (inside `present`, DS-018) | **AC-028** (FR-023: tagged fences token-colored and unknown tags plain — mdcore's emission unit + owner-run color/copy legs; gate counted zero with the engine's dependency and license recorded — the npm inventory step; NFR-PERF-001/002 re-measured with highlighting ON, unchanged) |

The gate's own zero/zero outcome remains **AC-014**'s and is not re-tested
here.

**O36 row oracles (T-078):** the index table in *O36 mechanism rows (items
1–26)* is this round's workflow-oracle surface — each item mapped to its
requirement site, its AC (the new AC-035…AC-044 and the amended AC-017,
AC-018, AC-020, AC-021, AC-022, AC-023, AC-024, AC-030, AC-039, AC-040) and,
per row, the headless pins it needs plus the owner-run probe requirements
named. No new W-row is split for them: every O36 mechanism lands in an
**existing** workflow's seam — `present` (title, close, position restore),
`build_open_menu`/`dispatch_menu_action` (Edit, Fit Width, Back, Close,
Properties, recents, shortcuts), the drag callback (acknowledgment),
`onDocumentKeyDown`/the wheel listener (Esc, F3, nav keys, wheel) and
`applyZoom` (readout) — which is exactly what each row's *Seam* line states.

## Architecture-amendment requests (design proposes, architecture decides)

Written for architecture's next touch; nothing here was implemented or
assumed **before a grant** - **AR-1 is GRANTED (T-039) and the
implementation round (T-041) ships it** (the variant, the chord, the shell
handler and the counts below), while AR-2 remains a wording note. Design
took the axes it owns (the `render` shape - AR-2 is a
*note*, the type is design's per architecture's own Interfaces bullet); the
axes architecture owns arrive as explicit requests.

**AR-6a REQUEST + RULING (O44, 2026-12-01, T-133):** DS-034 (b) picked the
shell-side ureq fetcher per AR-6's G2 — implementation findings refused
the dependency on the gate's own ground (the rustls stack drags
ring/OpenSSL-class licenses OFF the approved mirror; the native-tls
alternative breaks the portable Linux/macOS story; tokio-class weight for
a display feature). **RULED: the carrier is the OS WEBVIEW's own network
stack** — while the security setting ALLOWS, a remote img keeps its
native https src and the webview fetches it (images are data, no script
can run); while BLOCKED (the delivery default), the trusted page strips
the src before any request can exist. The security property moved to the
layer that owns it and is STRONGER: no remote fetch from untrusted
documents by default, user-gated to allow. D1: NO dependency edge (the
AR-6 G2 dependency line is superseded); EIGHT messages; the capability
floor untouched. DS-034 (b) above is the amended record.

**This round (O36 / T-078) writes no AR.** Every O36 row rides an
already-counted surface (the `render` envelope's fields — DS-027) or crosses
nothing (shell-side calls, page-side listeners, DS-028…DS-030); and the one
ask this file once would have carried (item 13's chord, held PENDING by
requirements) was **ruled by architecture itself — AR-3, T-079, committed
`26bbdc2`**: both chords granted as the sixth `back` and seventh
`close_document`, five → seven, "design's amendment round follows". Rows 13
and 21 record that grant and hand the build spec over; the amendment that
restates C4's picture and counts belongs to AR-3's own design round, not to
this one.

**AR-1 — FR-001's keyboard route: add the fifth `WebviewToShell` variant
`OpenDialog` (field-less) — GRANTED (T-039), shipped by the implementation
round.** Flag 4 said what the chord needs ("a dialog
capability and/or a fifth message — an architecture-amendment-shaped ask for
a requirements round first"); FR-001 is that round ("This is that round:
design proposes and architecture decides"). Design's recommendation among
flag 4's three options, judged against the local registry:

- **(iii) the fifth message — RECOMMENDED.** `WebviewToShell::OpenDialog`,
  wire `"open_dialog"` (snake_case, like `Refresh`), emitted by the bridge's
  Ctrl+O keydown arm; the shell's arm calls the existing
  `open_file_dialog` (DS-006 unchanged: the dialog, the filter and the path
  all stay shell-side — **C4's "No path crosses" untouched**). It rides the
  event channel the other three webview→shell messages already ride, so it
  needs **no capability entry** — the floor stays
  `["core:default", "core:window:allow-set-fullscreen"]`.
- **(i) dialog capability + frontend chord — rejected.** The frontend route
  is `plugin:dialog|open`, whose permission is **absent from the floor** (the
  capability file's own `description`: "no dialog:*, no http:*, no fs:*";
  main.rs:217's pin test expects the exact two entries) ⇒ floor growth — and
  then the **returned path has to reach the shell**, because `open_path` is
  shell-owned and the window holds no frontend `fs:*`: that is either a
  path-carrying message (T-003's rejected relay / FR-022(c)'s class, C4's
  no-path rule) or a seventh command (the six-command gate is system.md's).
  Two axes of growth to deliver one key — worse than (iii) on every axis.
- **(ii) the global-shortcut plugin — rejected.** `tauri-plugin-global-shortcut`
  is **absent from the local registry** (the pinned graph carries only
  `tauri-plugin`, `-clipboard-manager`, `-dialog`, `-fs`, `-single-instance`)
  ⇒ nothing verifiable offline (Q-003's posture), plus a **new direct
  dependency edge**, and D1 is architecture's enumerated allow-list ("the
  three Tauri plugin crates", architecture.md:215) ⇒ an architecture change
  *before* any design question — and the mechanism is OS-global by nature: it
  would capture Ctrl+O system-wide while the viewer runs (stealing the chord
  from other applications), which no requirement asks for.

**What AR-1 amends:** ipc-contract's `WebviewToShell` (+1 variant) and its
doc line "Closed set: no fifth message exists"; the tests'
counts (`all_four_messages_round_trip_on_the_rust_side` → five messages;
`typescript_mirror_parses_the_same_payloads_round_trip` → **eight accepts**
(the seven of this round's shape, plus `"open_dialog"` joining the
webview→shell side) and **five rejects** — AR-1 touches neither reject
(`{"open":null}` and the re-shaped set stand) — *counts at the combined endpoint those texts move to: **ten
accepts / seven rejects** — O23–O25's `zoom` field (DS-022) and O26's widened layout vocabulary (DS-023) landing in ONE implementation motion, five variants throughout*); the TS mirror's `parseWebviewToShell`; architecture.md's
Interfaces bullet ("ipc-contract messages — FOUR" → FIVE, with `OpenDialog`
named), its C4 row and conformance row ("all four messages" → five), its
diagram labels ("FOUR messages in total"), and this document's C4 enum block
and count restatements (every site this round already restated as "four
*today*, AR-1 pending"). **What AR-1 does NOT touch:** the capability floor
and its pin test, the six commands, DS-006's shell-side dialog, C4's no-path
rule, D1–D7, `mdcore`, storage/network scope, no eval, no dependency in
either tree, no new number (a keydown re-arms no envelope), and AD-009's drop
intake. Grant or refusal, the mouse route ships either way (W3) — and architecture granted AR-1 at T-039.

**AR-2 — documentation note on the `render` message's shape (no decision
sought).** Architecture.md:167 reads "shell → webview `render(payload)`
(initial paint and every replacement)"; after FR-024 the same message also
carries the view state and may arrive as a view-only update
(`RenderView { payload: Option<RenderPayload>, view }` — DS-020), and since
FR-018 the same `view` may also carry the one-shot zoom step
(`ViewSettings { layout, zoom: Option<ZoomCommand> }` — DS-022, O23–O25).
Requested note: that parenthetical gains "+ the view-state carry/apply
(FR-024/FR-018 — the settled `layout` plus the one-shot `zoom` step)". No
count, direction, D-rule or floor changes — and the same bullet already
delegates the type to design ("the precise type and serde spelling is
design's"), so this is a wording sync, not a decision. Until it lands, this
document's own C4/DS-020 statements are the operative description of the
shape (architecture.md is not edited by this round — the same discipline
DS-018's "NFR-row hand-off flagged verbatim" and T-035's architecture-citation
lane follow).

## Open questions

None blocking this stage. **Closed by O32** (previously "deliberately
untouched, as upstream left them": installer formats beyond NSIS,
distribution channels, package-manager packaging and auto-update — SW-010 /
Q-005): with no installer there is no packaging story; requirements' Q-005
closes them, deferred nowhere. **Still untouched, as upstream left them:**
the **remaining** Q-006 extras — **export to PDF only**: the table of
contents and the recent-files list **came in with O36** (FR-029/FR-030 —
designed in DS-029 (1) and DS-028 (3)), and the dark theme is no
longer among them either: it is in scope as FR-014 and designed in W9/DS-012.
Two micro-decisions are explicitly *implementation's* within these contracts
rather than open questions: the badge and error strings (owned by
render-surface, keyed by kind) and the concrete frontend build tool behind
the bundler config named above.

**Flagged for owner-run / design-verification (written here, never executed
in this headless round — the owner's no-popups rule):**

1. **WebKitGTK's in-page `window.print()`** (FR-020's named unknown): not
   verifiable from this machine — no WebKit source in the local registry,
   and wry's GTK print path uses the native `PrintOperation` rather than the
   in-page entry (`webkitgtk/mod.rs:781` [measured]). Evidence in hand for
   the other platforms: WebView2's in-page entry is what wry's own Windows
   print evaluates (`webview2/mod.rs:1932` [measured]) and Tauri's doc
   claims all platforms (`webview/mod.rs:1623-1626` [known]). The
   verification step: press Ctrl/Cmd+P on the Linux build — dialog opens ⇒
   in-page entry available; nothing ⇒ FR-020's fallback applies and the
   **File→Print menu route** (W16 step 2, registry-solid on GTK) carries the
   requirement. Never executed here.
2. **The theme chain's macOS/Linux propagation into the page's media
   query** (W12 step 4/5): the Windows chain is registry-verified
   end-to-end; `set_ns_theme` and the GTK prefer-dark flag are measured, but
   WebKit's media-query follow-through on those platforms is platform
   behavior [known]. Verification: AC-022's owner-run step on the reference
   machine; the FR-008 matrix legs observe macOS/Linux. Never executed here.
3. **CSS `zoom` at the platform floors** (DS-017): the property is
   standardized and shipped by Chromium and modern WebKit/Gecko [known], but
   Q-001's exact floors (notably the earliest macOS 12 WKWebView) sit near
   WebKit's shipping boundary — the owner-run AC-023 step measures the live
   scale, and a floor platform where zoom does not apply is a finding that
   carries up to requirements, never a silent mechanism swap.
4. **Ctrl+O's route — resolved by this round into AR-1, GRANTED at T-039.**
   This flag used to say "no requirement currently demands the
   chord" and pointed at "a dialog capability and/or a fifth message — an
   architecture-amendment-shaped ask for a requirements round first". FR-001
   *is* that round now: the chord is required, design's recommendation is
   flag 4's option (iii) — the field-less `OpenDialog` variant — and the
   request is written out in *Architecture-amendment requests* (AR-1: what
   amends, what stays, options (i)/(ii) rejected with registry quotes). What
   remained open here was **architecture's grant** — GRANTED at T-039 — plus T-023's unchanged
   accelerator record (both sub-causes live; the title-bar-focus discriminator
   still rides T-020's owner-run steps) — which matters less every step,
   because this round retires `File → Open…`'s declared activator to a
   **label** (FR-017: "the text is a label, never an accelerator"): no menu
   feature depends on accelerator dispatch, the chord is the frontend's, and
   until AR-1 lands the mouse route alone carries FR-001 — stated, not
   silent. Never a hack, never eval.

5. **macOS's menu bar in the app's fullscreen Space** (DS-026's platform
   note, T-053): the registry establishes the *route* — tao drives AppKit's
   own fullscreen (`window_delegate.rs:954` "programmatically by
   `toggleFullScreen:`", called from `set_fullscreen` at `:1184`/`:1188`) —
   and that tauri's `hide_menu` / `show_menu` / `is_menu_visible` are
   **Unsupported** there (all three bodies `#[cfg(not(target_os = "macos"))]`
   → a no-op `Ok(())` and a constant `Ok(false)`,
   `tauri window/mod.rs:1458`/`:1490`/`:1522`/`:1547`), and it shows tao
   adding `HideMenuBar` only for **Exclusive** fullscreen
   (`window_will_use_fullscreen_presentation_options`, `:1845-1848`); it
   does **not** attest that AppKit hides the menu bar in a *Borderless*
   fullscreen Space — that is macOS system behavior [known]. Verification:
   the AC-031 / AC-021 owner-run leg on a macOS machine — bar GONE on entry
   (pointer-to-top may reveal it, the platform's own affordance), RESTORED
   on exit. A macOS build that keeps the bar visible in fullscreen sends the
   answer up through W10's platform-residual rule; no API on this tauri
   build could fix it (see the Unsupported quote), so it would be a
   requirements/design round — never a silent `cfg` branch. Never executed
   here.

6. **The O36 round's owner-run probes (T-078) — enumerated per row, never
   executed in this headless round.** Each probe lives in its item row with
   its exact observation and its record-keeping rule (the P-corner pattern:
   the probe's answer is written down, never assumed): the title readings
   (row 1), the Esc priority cycle (row 2), F3/Ctrl+G **delivery** per target
   (row 3), the Alt mnemonic probe (row 4), the **context-menu branch** probe
   that decides A vs B (row 6), Ctrl+wheel + the **Ctrl+0-after-wheel**
   one-system proof (row 7), the nav-key probe across both layout families
   with the delivery path recorded (row 8), n/m + go-to (row 9), TOC choose +
   go-to-heading (rows 10/25), recents / Back / Close / Properties /
   shortcuts live legs (rows 11, 12, 16, 17, 23), hash hit/miss (row 15),
   the fit-width round trip (row 18), the readout (row 19), selection
   prefill (row 20), Select All/Copy click-through (row 22), the drag-over
   acknowledgment (row 24) and the source-copy side-by-side (row 26) — plus
   the two platform questions already quoted in their rows (WebView2's
   browser-accelerator list for F3/Ctrl+G and the conditional chords; the
   "Unsupported" zoom knob off Windows).

Three further carriers, not open questions
when this stage wrote — **two** since delivered: the **native title bar** is
*decided* deferred (DS-013 — with its escalation
path to requirements if the owner wants it), and architecture's O9 compliance
pin `bundle.windows.nsis.compression: "zlib"` — **genuinely pending part-2
implementation** when this document read the file (then absent), applied in
`tauri.conf.json` (part 2, 2f7aaa5), and **gone with the installer since
O32: T-067's cut removes the key with the bundler** — this document tracked
the pin's whole life: absent → applied → removed with the cut. The third is **fullscreen
discoverability (O11)** — and it is **retired by O24 in this round**. The
text it used to carry, quoted then replaced: "FR-016 as written requires only
the platform chord, so requirements leaves how a reader *finds* the feature
**unguaranteed** — a View-menu entry is *not* required, and W10 deliberately
invents none. If the owner wants one, it is a requirements-round ask first
(it would add menu chrome FR-016 never asked for, and architecture rejected
exactly that as the chord-grab route); nothing in W10, DS-002 or AC-021's
oracle depends on it. Deferred, not designed." **Superseded:** O24 *is* that
requirements round — FR-016 now requires "the View menu's fullscreen toggle
(O24's route, in the grouped menu FR-017 states)", so the entry exists by
requirement (W10 step 7 / W12 step 3c), carries `F11` as label text
(FR-017's label rule), and its form is decided in DS-021 (plain action — the
*mark* is the one part of it this round declined, with the price list
recorded for the owner there). AC-031 observes the route end to end;
AC-021's chord legs and DS-002's floor are untouched.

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
  enum — D6 manifest-checkable, message set fixed at architecture's **five**
  (`render`, `refresh`, `block_error`, `write_clipboard`, `open_dialog` — the wire spellings
  C4 pins; three before O8's copy round, five since AR-1's grant, T-039).
- **DS-004** FR-006's visible error rides `RenderPayload::Unreadable`
  rather than a message of its own — O8 added `write-clipboard` as the
  fourth crossing message and the error is deliberately not part of it: one
  `present` entry, D5's edge list stays literal.
- **DS-005** the shell is a three-state machine (`ViewerState`); watcher
  arming and refresh eligibility fall out of the states instead of ad-hoc
  flags — since FR-021 that includes `Unreadable`'s retained retry entry
  (DS-019), so the refresh arm stays state-derived for every trigger.
- **DS-006** the open dialog is triggered by the native File→Open menu, not
  a webview control: the dialog stays in C3 (architecture), opening a file
  adds no crossing message (the boundary holds at architecture's set — five
  at that pass, seven since AR-3, **eight since AR-4** with `tab_action`,
  which opens still do not use — a
  webview Open button would still have been a message outside the closed set), and the capability floor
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
- **DS-012** skins are a `SkinState` over CSS custom properties
  with `prefers-color-scheme`, launch = the stored pin or system when no
  record exists, persistence = the record's `skin` key only (FR-025's
  narrowing of the original "session-only … nothing persisted (SW-007)") —
  and **watch item (a) decided: the diagram figure keeps a fixed
  light-neutral canvas outside the skin set**, honoring FR-014's content
  fence while guaranteeing contrast in all three skins. **Amended by FR-017
  (DS-014):** the session choice moved to the shell's View menu + theme pin;
  the frontend keeps the variable sets, the `data-skin` attribute and an
  always-on media listener only — and it *still* keeps no storage of its own
  (**FR-025/DS-020**: the record is the shell's; the page's input stays the
  media query).
- **DS-013** **watch item (b) decided: native OS title-bar theming stays
  deferred as a deliverable** — the capability floor grants neither
  `allow-set-theme` nor the chrome controls (`allow-start-dragging`,
  `allow-minimize`, `allow-close`) [measured: scaffold ACL manifest], and a
  webview-drawn bar would redesign window chrome (three capability grants,
  macOS traffic lights redrawn) for a requirement that asks for skins. The
  O13–O19 amendment supplies what route 1 lacked — the shell-side signal
  (FR-017's menu event, DS-014) — so the skin's `set_theme` now propagates
  to native chrome *incidentally* where the platform carries it (W12 step 5,
  disclosed); that side effect is not a designed guarantee, and the
  escalation path to requirements is recorded with the decision.
- **DS-014** **menu dispatch (O13/O16/O17): every menu action runs
  shell-side** — skins pin `Window::set_theme` and the page's *existing*
  `prefers-color-scheme` listener (render-surface.ts:874) re-derives
  `data-skin`; print calls `Webview::print()`; reload re-runs the refresh
  arm and answers on the existing `Render`. Zero fifth message (the
  contract test pins unknown payloads out — `ipc-contract lib.rs:174-175,
  :267`), zero capability entry (Rust-side calls; main.rs:217 pin stays
  exact), no eval — each rejected candidate is quoted with its registry
  line in C3's table. Frontend holds no session skin (W9 amended);
  `File→Open`'s accelerator retired to a **label** this round (FR-017's
  label rule + T-023's both-sub-causes record, both kept; the acting chord is
  the frontend's, gated on AR-1); the dispatch now also covers the layout
  ids (two at FR-024, three since O26's mode set;
  mark + record write + view-only `Render` — DS-020), the **fullscreen**
  id (read + toggle, no mark, no write — DS-021) and the **three zoom** ids
  (view-only `Render` with the one-shot `view.zoom`, no mark, no write —
  DS-022), all under FR-017's **two-submenu** build;
  a menu effect whose *value* is not shell-owned
  now reaches the page through a sanctioned *field* on the existing message
  (zoom since O25 — DS-022) or still triggers an architecture-amendment
  request, never a hack. Cost: one menu-dispatch map + its unit, no
  contract-variant/capability/config change (two shape changes — DS-020's
  `layout`, DS-022's `zoom`).
- **DS-015** **links: one shell-side `on_navigation` handler decides every
  navigation** — Tauri's plugin hook (`plugin.rs:442-463`, applied to all
  webviews by `manager/webview.rs:601-629`; builder surfaces quoted
  alongside) over wry's three platform backs; mdcore marks scheme-less
  hrefs at render (pure, path-free — D2) so the author's raw href survives
  origin clamping (the page-origin problem), and the shell resolves it
  against the held source path at activation (C4's no-path rule holds — only
  document text crosses); local ⇒ gated `open_path` re-entry with the watch
  switch, http/`mailto`/other ⇒ cancel + `std::process` system open (no
  crate), fragment ⇒ cancel (vacuous-when-undelivered), app origin ⇒ allow.
  The frontend-relay fallback stays T-003's rejected class with its
  architecture flag — never taken. Cost: one decision function + resolution
  units, zero dependency, zero crossing.
- **DS-016** **layout modes: frontend CSS over the same nodes** —
  `data-layout="a4"` toggles a 210 mm column (the figure of record) with a
  297 mm visible sheet separator; infinite is the untouched default
  (AC-024's static leg is structural); no DOM wrapper ever (JS chunking
  rejected — async re-measure churn; mdcore sheets rejected — payload
  would carry mode, breaking zero-regression and one-copy), one DOM copy
  and `content-visibility` untouched (W15's three-way judgment block);
  content-anchor re-scroll preserves the place across switches; the value is
  shell-owned and **persisted in the record** since FR-025, delivered with
  each `render`'s `view` field (the original "session-only" and "no message"
  wording is superseded — DS-020: no *variant*, no capability).
  **Amended by O26 → DS-023:** the figures become per-orientation values on
  the same attribute (portrait 210/297 mm, landscape 297/210 mm over one
  parameterized rule) and infinite's base rule loses the 60rem cap
  (window-width — FR-019's owner word); the anchor rule and every rationale
  above stand.
  **Amended by O29/O30 → DS-025:** the *band* half of this entry is
  superseded for the A4 modes — the 297 mm **separator** returns as the
  sheet's *height* and the breaks become real (`.mv-page` containers created
  at runtime by the splitter — FR-019's rewrite), so "no DOM wrapper ever"
  now reads **no wrapper in the markup and none in infinite** (the A4-only
  override on FR-024's precedent; AC-024's static leg unchanged) and "JS
  chunking rejected" is quoted then re-examined in DS-025 (premise changed,
  reasons kept as managed costs); one DOM copy and the `content-visibility`
  *behavior* stand as written (the spelling re-derived at page granularity).
  The anchor rule, the shell-owned persisted value and the mdcore rejection
  above stand untouched as well.
  Cost: stylesheet rules + one anchor bookkeeping routine, no message
  variant.
- **DS-017** **zoom: the CSS `zoom` property on `#mv-document`** —
  layout-affecting (scroll, find rects, print stay consistent), scales
  mermaid SVGs with the box; `transform: scale` and font-scale rejected on
  the record (scroll/print desync; fixed-px diagrams); 50–300 %, steps of
  10 % (FR-018's delegated figures), clamp holds, Ctrl/Cmd+0 restores
  `zoom: 1` exactly; **remembered across relaunch in `localStorage`**
  (FR-025 supersedes this entry's "session-only"); chords are frontend keydown with native
  zoom hotkeys off at their measured defaults; ~~**no zoom menu entry**~~ —
  **this entry's decline is superseded by O25 → DS-022**: the three View-menu
  entries exist, ride the one-shot `view.zoom` step field (the theme surface
  still cannot carry a scale and the shell still never learns the *scale* —
  what changed is that the field now carries the *step*, so nothing is marked
  and nothing is reported: no crossing, no mark, no split brain). Cost: one
  scale scalar + three chords + one optional field, no
  crossing. **Since O29/O30 the compose list gains zoom × pagination** —
  `zoom` still scales `#mv-document`, which in an A4 mode *is* the sheet
  stack, so the sheet and its content scale as one element and the split is
  measured in that scaled geometry (DS-017 amended, DS-025; `zoom: 1` under
  print unchanged, and now the reason the printed sheet carries the screen's
  block set).
- **DS-018** **highlight engine: frontend `highlight.js` post-pass** —
  BSD-3-Clause already on all three sixteen-id mirrors [measured], UMD
  asset on the mermaid/katex pattern (build-frontend copy list),
  frontend-side over pulldown's existing `language-*` classes ⇒ **no
  `BlockKind` growth, no contract type, no crossing** (the audit stated);
  syntect rejected (C1/D2 amendment + binary + PERF-envelope cost, its
  headless-oracle advantage weighed; requirements flagged it "not decided",
  and it is absent from the offline registry); shiki/prism restated
  rejections. Unknown tag = plain block, no badge; tokens ride the skin
  variables (DS-012's contrast method); copy unaffected. **NFR-row hand-off
  flagged verbatim, architecture.md not edited** (its 2.0 s and 1,600 MiB
  rows still say "no highlighter"); PERF-001/002 re-measure with the
  feature ON. Cost: one npm dep under O9's one motion (no license id
  change), one pass in `present`.
- **DS-019** **print routes + stylesheet, and the reload retry state** —
  chord Ctrl/Cmd+P → in-page `window.print()` (WebView2 proven by wry's own
  implementation; WebKitGTK flagged for owner-run per FR-020) with the
  File→Print menu route as the registry-solid fallback on every backend;
  `@media print` hides FR-020's enumerated chrome (incl. the defensive
  `#mv-skins` selector), pins the bright surface with
  `print-color-adjust: exact`, paginates naturally, resets screen zoom and
  the A4 bands; `ViewerState::Unreadable` gains
  `retry: Option<UnreadableRetry>` (`Open`/`Gated`/`None` — entry kind
  preserved so retries never flip the visible error) — **T-017's path-less
  re-present retires as a premise, its delivery guarantee survives**, and
  startup/manual stay one state-derived arm because `Refresh` carries no
  field to distinguish them (payload growth = the rejected count problem).
  Cost: two enum variants, one retained path in shell state (never crosses),
  no message, no capability. **Amended by O29/O30 → DS-025 (FR-020's
  print-match clause):** in an A4 mode "paginates naturally … resets screen
  zoom and the A4 bands" is superseded on one point — the screen's `.mv-page`
  boxes are what print (`break-after: page`, gap zeroed, mode-scoped
  `@page { size: A4 …; margin: 0 }`; no `width: auto`/`background-image: none`
  flatten left), while `zoom: 1`, the hide-list, the bright surface and the
  no-`break-inside` rule stand as written; outside A4 nothing changes. The
  reload half of this entry is untouched.
- **DS-020** **view settings: the layout–menu crossing and the two stores
  (O20–O22 / FR-024 / FR-025)** — layout rides candidate **(a)**, the `render`
  payload extension: `RenderView { payload: Option<RenderPayload>, view:
  ViewSettings }`, one variant, four-message count then (five since AR-1's grant, T-039) and the crate's
  "no fifth message" claim intact until that grant, mirrors + round-trip samples moving, the
  architecture wording note requested as **AR-2**; candidate (b) (fifth
  message) is not needed for this crossing, candidate (c) (the plugin
  Channel) is re-rejected with DS-014's quotes. Ownership: **one source of
  truth per value** — `skin` + `layout` in the shell's settings record (the
  marks are shell-side; write-on-select), `zoom` in the webview's
  `localStorage` (only the page sees the steps) — two stores because the
  fs boundary makes a single store impossible without a second crossing; no
  value is stored twice, so no mark can go split-brain. Startup order
  verified against the registry (config windows built → setup closure → both
  mark sets from the record → `set_theme` pin → the first paint reads it — a
  property, not a replayed event), with the attach-before-derive invariant
  closing the residual window. **AR-1** carries FR-001's Ctrl+O (field-less
  fifth variant on the webview→shell channel — capability, commands,
  path-crossing and dependency all untouched), written for architecture and
  GRANTED at T-039, shipped by this round. **Extended by FR-018 → DS-022
  (O23–O25):** `ViewSettings` gains the one-shot `zoom: Option<ZoomCommand>`
  field on the same pick — same variant, same stores, same writer discipline
  (the *scale* still never crosses; the *step* rides one field on an already
  counted message), the round-trip sample set moving **eight accepts / five
  Node rejects / seven Rust asserts → nine / six / eight** (DS-022's field alone) — and **→ ten / seven / nine at the combined O26 endpoint** (DS-023's widened vocabulary lands with it in ONE motion — DS-023 (e)). Cost: one shape change (both mirrors +
  samples) **plus DS-022's field (both mirrors + one accept + one reject) plus DS-023's widened value set (both mirrors + one accept + one reject + one Rust assert — the two committed together)**,
  one settings file (three keys since O36: `skin`, `layout`, `recent` —
  DS-028's widening), two `localStorage` keys since O36 (`zoom`, `positions` —
  DS-029 (5)), no variant, no
  capability, no dependency, no new number.
- **DS-021** **the fullscreen menu entry is a PLAIN action (O24 / FR-016)** —
  `MenuItem`, no check mark, handler = `is_fullscreen()`-read →
  `set_fullscreen(!current)` shell-side, so both entry points (chord, menu)
  consult the authoritative getter and toggle one and the same state; **no
  message, no capability, no mark, no record, no new number**. The reason is
  observation, verified in the registry: tauri's `WindowEvent`
  (`app.rs:111-170`) and tao's (`event.rs:271-470`) ship **no fullscreen
  variant**, muda's `MenuEvent { id }` fires **on activation only** (no
  about-to-show), so a mark updated only at menu clicks goes stale on the
  first F11 (AC-031's alternating cycle would catch it lying), a frontend
  report would cost a sixth message (FR-016: "no message crosses for it"), a
  timer costs a new number, and a `Resized`-piggy-back poll is the drift
  pattern W10 already rejected **(rejected as a MARK's feed — DS-026 (T-053)
  takes the same events for a stateless menu-bar *action* that stores
  nothing, and narrows the inference half instead of assuming it away)**.
  Cost: one handler arm + one menu item; the
  price list if a mark is ever wanted is recorded in DS-021 (never taken).
- **DS-022** **the zoom menu reach (O25 / FR-018): W14's decline RE-EXAMINED
  and LIFTED** — the two reasons quoted and judged under DS-020-shipped
  reality: the theme-surface reason still true but no longer dispositive (a
  second shell→view surface shipped at T-037), the view-field reason's fact
  standing ("steps happen page-side") while its conclusion is superseded —
  because the field carries the **step** (`in|out|reset`), not a scale, no
  webview→shell report is needed and no variant is added. Mechanism: the
  view-only `Render` with `ViewSettings { layout, zoom }` (serde: `default` +
  `skip_serializing_if`, so state deliveries stay byte-identical), consumed
  by `present` through the very functions the chords call (`stepZoom` /
  `resetZoom`) ⇒ same measured step, same clamp, same `localStorage` write
  (FR-025's one value, one writer). Entries: three plain `MenuItem`s with
  chord-as-text labels, **no marks** (26 values; nothing reports the scale).
  Candidates (b) sixth message and (c) plugin Channel are out of bounds per
  AC-032's closed-set leg. Cost: one optional field, both mirrors, +1 accept
  / +1 reject, zero capability, zero store, no new number — with
  `LayoutMode`'s vocabulary left to O26 — **decided now, in DS-023**, which
  lands both widenings in ONE motion (its (e) endpoint: ten accepts / seven
  Node rejects / nine Rust closed-set asserts, five variants).
- **DS-023** **O26's rendering mechanics (FR-019 / FR-017's enumeration /
  AC-024)** — three modes over ONE attribute: two value selectors
  (`a4_portrait` = 210 mm / 297 mm, `a4_landscape` = 297 mm / 210 mm) feed a
  single parameterized `[data-layout]` rule (print neutralization widens to
  the same shared selector); the wire IS the attribute, spelled
  `infinite | a4_portrait | a4_landscape` with an explicit per-variant
  `serde(rename)` (the pin is design's, not derived luck); the base
  `#mv-document` rule loses `max-width: 60rem` — the window-width default,
  changing only where the old cap bound (narrower windows unchanged) — and
  AC-024's restated basis is anchored by the **baseline capture**: committed
  `fixtures/baseline/` manifest + PNG (viewport wider than the old cap,
  geometry/style fields + hashes), captured at the first window-width build,
  re-captured headlessly by `tools/capture-baseline.mjs --check` (screenshot
  hash asserted `--reference` only — skipped, never passed, elsewhere); a
  payload-hash-only anchor was rejected (the payload is mode-independent —
  DS-016). `LayoutMode` widens end to end — enum + both mirrors + samples +
  menu ids/labels + the record — the legacy stored `"a4"` reading as
  **A4Portrait** through a read-side mapping (the WIRE refuses that string,
  pinned as a reject; the RECORD remembers it, pinned as a unit), and the
  render samples are re-pinned **once** beside DS-022's field (combined
  endpoint: ten / seven / nine). Cost: three variants + explicit renames,
  both mirrors, **+1 accept / +1 reject / +1 Rust assert on top of DS-022's
  +1/+1/+1 — committed together**, two stylesheet value-selectors + one
  shared rule + the base-rule line, one read-side mapping + two units, one
  capture tool + two committed artifacts + one `.gitignore` exception — and
  zero variant, zero capability, zero dependency, no eval, no new number,
  storage keys unchanged (the record keeps `skin` + one `layout` value).
  **Since O29/O30 → DS-025:** the two figure sets keep their *values* while
  `--mv-band-pitch` becomes `--mv-sheet-height` (the band leaves with its
  pitch), and this entry's "print neutralization widens to the same shared
  selector" sentence is superseded — print keeps the sheet width and breaks
  the boxes instead (W16 step 5's new text).
- **DS-024** **O27's About mechanism (FR-026 / AC-033)** — route: the menu's
  `about` id runs **shell-side** on the ALREADY-installed
  `tauri-plugin-dialog`'s message dialog
  (`app.dialog().message(<credits>).title(…).show(|_| {})` — the async form
  only, per the plugin's own main-thread rule); the capacity finding that
  decides it was read in the local registry: plain-text, multiline, no
  markup, no truncation, buttons-only knob (`Ok` default) across
  `TaskDialogIndirect` (`pszContent`, `TDF_SIZE_TO_CONTENT`), GTK's plain
  `format_secondary_text` and NSAlert's `setInformativeText` — FR-026's
  ~25-line floor fits, so the zero-crossing favorite stands; a frontend About
  view is rejected on the closed-five + capability cost (the
  architecture-question path is NOT taken — no request written). Content is
  **generated, never handwritten**: `tools/gen-credits.mjs` reads the
  manifests + both locks (`cargo metadata --offline --locked` + the
  package-lock tree; every direct declaration, license expressions verbatim)
  into the committed `src-tauri/credits.txt`, wired into `npm run build` and
  freshness-checked **inside** gate 6 (regenerate-and-compare — coverage and
  consistency by construction, no seventh command), embedded with
  `include_str!` (compile-time data: no store, no runtime read, C-003
  untouched). AC-033's pin follows: gate-6 freshness + command-4
  declaration/no-crossing source pins + the owner-run dialog. Cost: two
  build-plane files + one script + one in-step check — zero message, zero
  capability, zero dependency, no eval, no storage, no network, no new
  number. **Since O36 the pattern is reused twice more — Properties and
  Keyboard Shortcuts (DS-028's dialog clause, items 16/17), each crossing
  nothing — and `chrono` joins as the round's one direct dependency (O9's one
  motion, this credits check doing the enforcing).**
- **DS-025** **O29/O30's true pagination (FR-019's rewrite / FR-020's
  print-match clause / AC-034; O30's goal line)** — mechanism: a CUSTOM
  in-page splitter inside C5 (`frontend/render-surface/paginator.ts`,
  PENDING) that runs after `present()`'s swap and the first painted frame,
  MEASURES the presented top-level blocks once per pass and MOVES them into
  fixed-height `.mv-page` boxes (A4-only; `unpaginate` flattens back for
  infinite). The paged.js-class library is verified at gate 1 (MIT = id 1 of
  the sixteen, deps on-list — `npm view` + package read) and gate 2 (bundled
  offline; no font/XHR fetch) and DECLINED at gate 3 (clone-based pagination
  + `wrapContent()`'s wholesale body swallow = "no paginated clone beside a
  continuous one", MEM-001's ≈ 1.15 GB second-copy price, find rects dead,
  the view-only switch has no payload to restore from, and the Polisher
  flattens `@media print`); CSS-only not chased (requirements declared it
  impossible). Print path: **the same page model feeds screen and print** —
  the boxes break-after on paper, a mode-scoped `@page { size: A4 …; margin: 0 }`
  is injected only while A4 is active, the shipped `width: auto` /
  `background-image: none` flattening and its "natural fragmentation" comment
  are superseded (old→new in DS-025 and W16), `zoom: 1` stays (uniform-zoom
  measurement ⇒ same N, same breaks). The five guarantees judged exactly as
  requirements sets them: one DOM copy HOLDS (move-only, pinned),
  content-visibility RE-DERIVED (page granularity via the unchanged
  `#mv-document > *` selector; transient measure-phase lift), find
  RE-DERIVED (node refs survive the move; epoch redraw; page-first
  scroll-into-view), MEM-001 HOLDS (re-measured; slice-yielding pass keeps
  the responsiveness clause), pipeline HOLDS/RE-DERIVED (paint-first intact;
  the measurement pass runs after `present()` post-frame, coalesced). W15's
  "no wrapper / no DOM mutation" constraint is overridden on FR-024's
  precedent with both anti-creep edges intact; the band CSS, T-049/T-050's
  interim and `a4_page_edge_pin` are superseded/re-derived in the same
  motion. Cost: one frontend file + the CSS/pin re-cuts - zero message, zero
  capability, zero dependency, no eval, no storage, no network, no new
  number.
- **DS-026** **the fullscreen MENU BAR (T-053 / T-051 / owner 2026-11-28:
  FR-016)** - the bar **hides on fullscreen entry and is restored on exit,
  both routes**, as a **stateless ACTION**: `sync_menu_bar(window)` reads
  `is_fullscreen()` then `is_menu_visible()` and applies
  `hide_menu()`/`show_menu()` (equal = no-op), with TWO call sites - the
  `Builder::on_window_event` arms on **`Resized` AND `Moved`** (both routes
  resize; macOS emits `Resized` directly from its fullscreen delegate,
  Linux rides GTK's configure event) and a **direct apply at the menu
  route's toggle in both directions** (state-first, so the getter already
  reads the new value - this alone guarantees the menu route on the
  monitor-sized edge; the chord route has no shell entry point, so its
  coverage is events only). The two review links were read from tao's actual
  sequence and ruled: SO 71013995's GWL_STYLE->WM_SIZE claim is the answer's
  hedged OLD text but is corroborated INSIDE tao (the style step's
  `SET_RETAIN_STATE_ON_SIZE` guard doc names `WM_SIZE` arriving there), and
  the `Moved` gate is a FLAG test (`event_loop.rs:1153`) with the bounds step
  passing **no `SWP_NOMOVE`** (only the NOSIZE normalization is attested) -
  so **the edge survives as a NARROWED residual: two independent
  suppressions must both hold**, disclosed in W10 (wording in DS-026 (d))
  and probed by the re-keyed owner-run P-corner (only observation (c)
  discriminates pre-fix). The four options: (1) CHOSEN with link 2's arm,
  (2) half-taken (`Moved` evidenced, `Focused` not - no evidence line), (3)
  forbidden resources rejected on FR-016's "no message crosses for it" +
  DS-002's floor + DS-021's new-number ruling, (4) menu-route-only only as
  (1)'s add-on. macOS = platform behavior: tauri's three menu APIs are
  `#[cfg(not(target_os = "macos"))]` (no-op + constant `Ok(false)`) and the
  route is AppKit's own `toggleFullScreen:` - owner-run/platform note, flag
  5, no `cfg` branch. Cost: one function + two call sites + one closure arm,
  a positive pin and three negatives - **zero message, zero timer, zero
  capability, zero mark/mirror/record, zero dependency, no new number, no
  new file**.
- **DS-027** **the O36 envelope widening (T-078 / items 5, 18, 21, 22, 23,
  24 — decided)** — three ONE-SHOT `ViewSettings` fields plus one `RenderPayload`
  arm, so four shell→page asks ride the message that already reaches the page:
  `action` (`open_find` | `select_all` | `copy` — FR-017's Edit home, whose
  ruling is quoted in full: ENVELOPE widening, "explicitly not a sixth message
  and not a capability", with "the copy half … returns through the clipboard
  message that already exists"), `fit_width` (`on` | `off` — FR-035's menu
  route; the page owns the CSS, the shell owns the mark's session copy,
  single commander ⇒ no DS-021 desync class), `drag` (`enter` | `leave` —
  item 24's **branch A**, chosen over the cursor/overlay branch B, which stays
  fully specified with its costs), and `RenderPayload::Empty`
  (`{"state":"empty"}` — FR-032's empty re-present: "how the empty payload is
  spelled is design's shape question"). All three fields follow DS-022's
  invariants exactly (written only by their own emitter, absent from every
  state delivery, never replayed); candidates (b) a `ViewState` variant and
  (c) the plugin Channel are re-rejected with DS-020/DS-014's own quotes,
  eval with C3's. Endpoint: **18 accepts / 10 Node rejects / 12 Rust
  closed-set asserts, five variants, five messages**, one motion. Cost: three
  optional fields + one payload arm, both mirrors, one sample block, four
  small `present` consumers — **zero variants, zero capability, zero new
  number, no dependency** (chrono is DS-028's).
- **DS-028** **the shell's identity and memory (T-078 / items 1, 11, 12, 16,
  17, 21, 23 — decided)** — four mechanisms behind ONE seam: `present()` after
  the transition applies `shell.title()` (`"{file_name} - MarkdownViewer"` for
  `Document`, `APP_TITLE` for `Empty`/`Unreadable` — Rust-side
  `Window::set_title`, so no message and no capability; `APP_TITLE` pinned
  against `tauri.conf.json`) **and** re-syncs the File menu (`sync_file_menu`:
  the Back/Close/Properties enabled flags — computed at build, never cached,
  so they cannot go stale — plus the recent tail rebuilt from the store). The
  Back history is `ShellState.history` (session-only, unbounded per FR-031's
  own depth rule) filled by `note_departure` at the intake seam (same-path
  refreshes push nothing) and popped by `open_back` in `Keep` mode; Close runs
  neither, so history survives it. The recents live in a `settings` session
  copy with the record's third key (`recent`, cap **10**, lossy strings
  disclosed), written on change; a dead entry is **kept** (design's stated
  fate under FR-030) and lands in FR-006. Properties and Keyboard Shortcuts
  are DS-024-pattern dialogs — `std::fs::metadata` (+ `chrono`'s local
  timestamp) and the `SHORTCUTS_HELP` constant with its completeness/truth pin.
  Cost: `shell.title`, `note_departure`, `open_back`, `close_document`,
  `sync_file_menu`, two dialog fns, one record key + its units and pins —
  **zero messages, zero capability, zero store growth beyond FR-025's fourth
  kind, one direct dependency (`chrono`, O9 one motion), no new number**
  (cap 10 disclosed as a storage bound).
- **DS-029** **the page's chrome and position layer (T-078 / items 9, 10, 15,
  19, 25 — decided)** — five page-side surfaces over one rule (everything in
  C5, crossing nothing): the **TOC pane** (static `<aside>` + chrome toggle,
  closed by default so the default render and AC-024's static leg do not move,
  `body[data-mv-toc]` push on T-063's attribute-selector precedent, derivation
  from `h1..h6` **elements** so FR-029's fence-stays-shut variant is literal,
  entry selection reusing find's `scrollByMargin`); the **go-to-heading
  filter** inside that pane (jumps **by id** — the mechanism that keeps
  FR-036's consumer statement true — with the element as a logged fallback;
  no menu entry, so FR-017's enumeration stays complete); the **A4 n/m
  control** (one `sheetAtLeadingEdge()` rect-based derivation with three
  triggers — scroll, pagination pass, go-to — so readout/keys/scroll are
  coherent by construction; clamp on out-of-range; hidden in Infinite and on
  the empty view; the input keeps focus against scroll clobbering); the
  **zoom readout** (`#mv-zoom` written inside `applyZoom`, always visible, no
  timer, nothing reported shell-side — DS-022 honored); and the
  **content-hash position store** (`localStorage["positions"]`, FNV-1a-64 hex
  over `payload.html` — no path, no secure-context dependency, cap 20,
  rAF-coalesced writes with the hard-kill window disclosed, one-shot restore
  after final geometry with same-layout-exact / different-layout-proportional
  rules, miss ⇒ top — both refused roads kept refused). Cost: three markup
  blocks + their CSS (one join in the print hide-list), one derivation
  function, one filter, one store pair — **zero messages, zero capability, no
  dependency, no new number** (the caps are storage bounds), and the round's
  chrome growth is absorbed by the committed baseline's **test-stage
  re-capture** (DS-023 (b)'s tool, disclosed once).
- **DS-030** **the O36 input layer (T-078 / items 2, 3, 7, 8, 20 — decided)**
  — one decision point: render-surface's `document` keydown handler decides
  every key whose answer depends on page state, and the bridge keeps one lane
  reached only by a DOM CustomEvent (DS-007's pattern, third use). **Esc
  priority** ("find bar first, fullscreen second") is a three-seam order — the
  query box consumes its press with `stopPropagation` (without it the second
  handler would read the bar already closed and exit fullscreen on the FIRST
  press), the document arm closes find when open and otherwise dispatches
  `mv:escape`, and the bridge gates `setFullscreen(false)` on `isFullscreen()`
  (windowed Esc therefore changes nothing — FR-012's binding), riding the
  granted capability. **F3/Ctrl+G** call `moveCurrent`/`openFind` verbatim
  (same match set, count and wrap by construction) with WebView2's
  browser-accelerator exposure quoted and probed, never assumed. **Nav keys**
  ship as a complete arm table with `preventDefault` (the double-scroll hazard
  closed by construction: one handler, one move) and an input-focus guard —
  the A4 sheet arm unconditional, the rest probe-decided per FR-028's own
  "record which path delivered it" rule. **Ctrl+wheel** is a
  `{passive:false}` listener stepping the chord's own functions, with the
  one-system proof resting on wry's `SetIsZoomControlEnabled(false)` quote
  (registry) + Microsoft's semantics, and the off-Windows "Unsupported"
  exposure disclosed. **Selection prefill** lives inside `openFind()` so both
  triggers behave identically. Cost: one Escape arm + one F3/Ctrl+G pair + the
  nav block + one wheel listener + one CustomEvent pair — **zero messages,
  zero capability, zero store, no new number** (the wheel threshold is a
  disclosed mechanism figure with its documented fallback).
