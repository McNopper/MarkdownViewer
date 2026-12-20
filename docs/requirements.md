# Requirements: MarkdownViewer

## About this document

This is the requirements specification for **MarkdownViewer**, a small desktop
application that opens a Markdown file and shows it rendered — including mermaid
diagrams and mathematical notation — on Windows, Linux and macOS.

It is written for two audiences: the **project owner**, who should be able to read
it top to bottom and confirm that the product described here matches what was
asked for, and the **contributors** who will take the project through the
subsequent design, implementation and testing steps. Every requirement below
traces back to a sentence of the owner's rough requirements (quoted verbatim in
the *Owner's rough requirements* section and cited per requirement as
"Source: O1…O44"). Anything the owner's text does not support is either absent or
listed under *Open questions* — never smuggled in as a requirement.

This document says **what** the software must do and **why**. How it is built —
language, libraries, internal structure — is decided in later stages, which also
turn the acceptance criteria here into executable tests.

## Goals

1. A user can open a local `.md` file and read it as a formatted document, not
   raw markup. (Source: O1)
2. Mermaid diagrams and inline/display math render as visual output. (Source: O3)
3. The viewer feels fast: opening and rendering a document — even a large one —
   happens within strict, measurable time budgets. (Source: O4)
4. One codebase serves all three desktop platforms, with a named deliverable for
   each. (Source: O1 + O2)
5. The project is linted and its verification gate reports **zero errors and
   zero warnings**. (Source: O5)
6. MarkdownViewer can become the user's default Markdown viewer: a Markdown
   file opened from the OS — double-click or right-click → Open — launches it
   and renders fast. (Source: O7)
7. A reader can find text inside the open document, take content out of it
   (copy a passage, a rendered diagram, or a formula), and read in a dark,
   bright, or system-following appearance. (Source: O8)
8. A document gets into the open viewer by whichever gesture is at hand —
   dragged onto the view, or picked in a simple file open dialog. (Source: O10)
9. A reader can give the open document the whole screen and take the windowed
   view back at will. (Source: O11)
10. The reader drives the view with familiar controls — appearance picked from
    the View menu, zoom, an optional A4 page layout, print, an explicit
    reload, working document links, and highlighted code. (Source: O13…O19)
11. The reader's setup survives: layout is chosen from the View menu, the
    menu shows which keyboard shortcuts exist, and the view settings and the
    layout come back the way they were left after a relaunch.
    (Source: O20…O22)
12. The application identifies itself and what it ships: an About entry shows
    the software's credits — the third-party components and their licenses.
    (Source: O27)
13. The viewer behaves the way viewers already behave: the open file's name in
    the title bar, the habit keys and menu homes where a reader reaching for
    them expects them, and the navigation aids (table of contents, recent
    files, back, page position) that long-document reading runs on.
    (Source: O36)
14. Several documents can be open at once as tabs in the one window, each
    keeping its own place and watch, and every way of OPENING a document
    lands in a new tab instead of over the current one (document links
    navigate the tab you are reading, browser-style). (Source: O41)

## Users

- **Primary user:** any desktop user (Windows, Linux or macOS) who has a Markdown
  file — a README, meeting notes, documentation, a tutorial — and wants to read
  it rendered, including documents that contain mermaid diagrams and formulas.
- **Secondary reader of this document:** the project owner and future
  contributors, as described in *About this document*.

## Owner's rough requirements (verbatim)

The complete input for this specification, quoted exactly:

- **O1** — "It should be a markdown viewer for windows, linux and mac."
- **O2** — "use the optimal cross platform language and libraries for this."
- **O3** — "It should support mermaid and math symbols rendering."
- **O4** — "Load and rendering speed is key."
- **O5** — "no errors and warnings, and we are linting things."
- **O6** — "The project should be executed here: C:\Temp\HephaestusTest\MarkdownViewer."

("als cross platform" repeats O1 and adds nothing new.)

- **O7** (owner amendment, 2026-11-27) — "what is important, this should become
  my default Markdown viewer, e.g. right clicking and fast opening and
  rendering."
- **O8** (owner amendment 2, 2026-11-27) — "another feature: text search and
  copy function e.g. text or the rendered mermaid or math content. also, dark,
  bright and system skin."
- **O9** (owner amendment 3, 2026-11-27) — "and of course, requirements, free
  and only open source components."
- **O10** (owner amendment 4, 2026-11-27) — "requirement: if the markdown is
  open, that one can drag and drop a document into the view or just has a
  simple file open dialog."
- **O11** (owner amendment 5, 2026-11-27) — "also, feature: full screen"
- **O12** (owner amendment 6, 2026-11-27) — "one more thing, when you make
  architecture diagrams, use mermaid for documenttation and C4 notation."
- **O13** (owner amendment 7, 2026-11-27) — "this dark, bright systme, shoudl
  go into a menu: View - Dark and so on"
- **O14** (owner amendment 8, 2026-11-27) — "feature: zoom in and out for the
  markdown"
- **O15** (owner amendment 9, 2026-11-27) — "feature: infinite document
  (default) or DINA4 separating"
- **O16** (owner amendment 10, 2026-11-27) — "feature: print"
- **O17** (owner amendment 11, 2026-11-27) — "feature: reload document"
- **O18** (owner amendment 12, 2026-11-28) — "feature: local links opens the
  related document. http links opens the default browser" — accompanied by
  the same message's shortcut directive: "use typical shortcuts like in a web
  browser." (every new trigger introduced by this round's requirements uses
  browser-typical shortcuts).
- **O19** (owner amendment 13, 2026-11-28) — "highlighted code should work as
  well"
- **O20** (owner amendment 14, 2026-11-28) — "layout also goes to the menu.
  layout - Infinite or Dina4."
- **O21** (owner amendment 15, 2026-11-28) — "the editor should remember the
  settings for view and layout."
- **O22** (owner amendment 16, 2026-11-28) — "print and load should also have
  shortuts, i mentioned this before."

Two re-raised failures accompany this round as carried demands — they earn no
new O-numbers, and each lands where this document already holds its subject:
"ctrl - o does not work" (the keyboard route into FR-001's dialog, stated
there) and "drag and drop does also not work" (FR-015's live route, cited
there).

- **O23** (owner amendment 17, 2026-11-28) — "in the view menu, we need another
  subelement. dark bright and system in one. the rest in another submenu."
- **O24** (owner amendment 18, 2026-11-28) — "fullscreen / window toggle is
  missing."
- **O25** (owner amendment 19, 2026-11-28) — "also, where is the zoom?"
- **O26** (owner amendment 20, 2026-11-28) — "feature: dina4 landscape and
  dina4 portrait. infinite uses the size of the window."
- **O27** (owner amendment 21, 2026-11-28) — "feasture: about, which is
  giving credits to the licenses"
- **O29** (owner amendment 22, 2026-11-28, selected by the owner via the
  question round) — "True pagination (big feature)" — the owner's pick from
  the Mathematik2 reference; registered on the ticket as: A4 mode
  paginates for real — "content actually breaks into separate A4 sheets …
  text ends at the page bottom and resumes on the next sheet" (that
  generator's `.page`-divs behavior) instead of flowing under visual
  bands. (The id follows the ticket's round label: no input has ever
  carried O28 — that number was never used, so the sequence skips it.)
- **O30** (owner amendment 23, 2026-11-28) — "the goal is, when it is
  dina4, that i can properly print it!" — the WHY of O29's feature: the
  DIN A4 mode exists in order to print properly.
- **O31** (owner decision, 2026-11-29) — "the hephaestus tickets should
  remain in this repo, as this is our proof of concpet, that Hephaestuis
  works." — a decision rather than a feature ask (the project's ticket store
  stays where it lives, in the harness repository); it changes nothing in
  this specification and is carried here numbered for the trail's own
  completeness.
- **O32** (owner amendment 24, 2026-11-29) — "Implement the latest feedback
  and get the repo stable. the executables are sufficient, so remove the
  installer part." — THE CUT: the portable executables of FR-009 are the
  deliverable and are sufficient as they are; the installer/packaging
  machinery leaves the project (the packaging story Q-005 carried is closed,
  FR-010's "where installed" framing and its install-time oracles are
  rewritten), while O7's right-click default SURVIVES — association is not
  an installer: it is provided by the standalone build-plane scripts
  `registration/register.ps1` and its mirror `registration/unregister.ps1`,
  run by the owner (FR-010 rewritten to that truth; the running application
  never registers). License-gate consequence recorded here for the
  implementation round: the NSIS compression pin (zlib, chosen so the
  bundler's LZMA module — CPL-1.0 — never enters the shipped set) existed
  only to keep the installer on O9's approved list, so it dies WITH the
  bundler — pin and its guard removed in the same motion; O9's gate itself
  is unchanged (still the sixteen-id list over the locked tree).

- **O33** (owner input, 2026-11-29) — "also, as we want colored syntax
  highlighting, check, if we can do content from: https://lean-lang.org/"
  — Lean 4 support for the syntax highlighting FR-023 already requires.
  It changed no requirement text: FR-023's language set was never closed
  ("a language tag the highlighting engine knows"), so a new grammar rides
  that open requirement (landed as the T-070 implementation round).
- **O34** (owner input, 2026-11-29) — "review and rubberduck our markdown
  viewer. compare e.g. with the pdf viewer from acrobat. what could we or
  do we have to improve in regards of the user interface like menu,
  shortcuts and features." — a review request, not a feature ask: it was
  executed as the source-only rubberduck critique (spike T-071, its
  evidence document `Trash\evidence\T-071-ui-rubberduck.md`), whose
  numbered pick list — the HAVE-TOs, the COULDs and the NICE-NOT-FIT set —
  is exactly what O36 below adopts. Recorded here so the trail carries the
  review's own number.
- **O35** (owner input, 2026-11-29) — "also, in about, I want my credits:
  Norbert Nopper" — the About credits carry the author credit **Norbert
  Nopper** (landed through the credits generator's output at T-072);
  FR-026's floor below now states it as part of what the credits show.
- **O36** (owner amendment 25, 2026-11-29) — "Implement ✅ HAVE-TO — habit
  breaks today (fix these) and also 💡 COULD — value-adds (pick any)" —
  referencing the rubberduck T-071 report's numbered pick list: HAVE-TO =
  items 1–9 (1 title bar, 2 Esc-exits-fullscreen, 3 F3/Ctrl+G find-repeat,
  4 Alt+letter mnemonics, 5 Find-in-menu + Edit home, 6 right-click
  context menu, 7 Ctrl+wheel zoom, 8 Home/End/PgUp/PgDn, 9 A4 page
  position n/m + go-to) and COULD = items 10–26 (10 TOC, 11 recent files,
  12 back menu route, 13 back chord, 14 copy-heading-link, 15
  reading-position memory, 16 document properties, 17 keyboard-shortcuts
  help, 18 fit-width, 19 zoom % readout, 20 find-from-selection, 21 Ctrl+W
  close, 22 Edit Select-All/Copy, 23 File→Close, 24 drag-over feedback,
  25 go-to-heading, 26 mermaid source copy); the NICE-NOT-FIT set 27–39
  stays **OUT** by the owner's category choice (the pick covers the
  HAVE-TO and COULD categories only). The owner's blanket word IS the
  authorization the review demanded for every "owner round" fence — the
  Q-006 lifts for 10/11, the FR-025 widening for 11/15, the FR-013(ii)
  flip for 26, the Scope-fence lift for 14/25, the FR-017 set widening
  for 5/22, and the five→six contract for 13 via a proper architecture
  round — each still gets its written requirement/amendment in this
  specification (T-036 discipline: the word registers, the requirement
  states). Item 13's chord was recorded PENDING that architecture grant,
  never granted here — that record stands as this document's own history
  (requirements never granted it), and the grant has since LANDED at
  architecture: **AR-3 (T-079, `26bbdc2`) granted both pending chord
  asks at once, five → seven** — the field-less `back` for item 13 and
  the field-less `close_document` for item 21 — implemented at
  `8fab1e6`; item 18 keeps O26's window-width as the DEFAULT
  (fit-width is an additional toggle); and the three native-behavior
  verify items — 6, 7 and 8 — keep owner-run legs in their oracles.

- **O37** (owner input, 2026-11-29) — "also, if possible, the executable should be one file."
  (the owner's sentence kept on one line so it stays char-exact-matchable)
  — the deliverable's FORM: one runtime file (copy the
  executable and it runs), the honest version being "one FILE given the
  platform webview" (T-076's measured wording). LANDING: **T-076**, the
  one-file spike that measured `target\release`, proved the embedded chain
  (frontend dist + credits) and wrote README's WebView2 prerequisite line —
  commit `058c856`, reviewed DONE. It changes **no requirement text here**:
  FR-009 still names the per-platform artifacts and FR-010 the portable
  executables as the deliverable, and no clause yet states the single-file
  property — recorded that way on purpose (T-075's O37 note handed the
  deliverable-form clause forward; this round's contract is the trail plus
  T-077's oracle gap, so the omission is named rather than smuggled in).
  (The owner's sentence is kept on one line above so it stays
  char-exact-matchable against T-001's comment.)
- **O38** (owner input, 2026-11-29) — "also, command line should be possible e.h. MarkdownViewer foo.md"
  [sic: "e.h." for "e.g."] — a file argument on
  the command line opens that file, from any working directory. LANDING:
  **T-077**, the CLI parser/resolution/forwarding round — relative paths
  resolved once against the launching process's working directory, the
  second-instance forward carrying the *second* process's working directory,
  first file argument wins with the extras named on stderr — reviewed DONE
  2026-11-29 (commit `a07da62`). Its three disclosed oracle gaps are written
  in this round: the terminal-relative open into **FR-011/AC-016**, the warm
  forward into **FR-002/AC-002** (with O38's multi-file policy in the same
  home).
- **O39** (owner input, 2026-11-29) — "also, that the signature of the commands are exepcted and typical for an operating system"
  [sic] — the command-line signature must be what an operating-system user
  expects: help/version to stdout with exit 0, an unknown switch to stderr with a
  non-zero exit and no window ("never a silent GUI window opening for a
  typo'd flag"), no arguments = the plain window. LANDING: **T-077** as its
  addendum (registered on T-001 at 10:35:03Z and as that ticket's O39
  scope-extension comment — no separate ticket), reviewed DONE with O38. Its
  oracle is written in this round as the new **FR-037/AC-045**, the homes
  argued in T-080's evidence.
- **O40** (owner input, 2026-11-29) — "one more thing for the review. in the MarkdownViewer, change the ascii art architecture to proper mermaid diagrams e.g. c4, uml or sysml."
  — the O12 follow-through (O12 already asked for it once: "when you
  make architecture diagrams, use mermaid for documenttation and C4
  notation" — recorded then, never fully executed, since the repo's docs
  still carried ASCII-art diagram blocks). LANDING: **conversion
  underway, ticket T-085** (read as `in-progress`, assignee
  `developer:mermaid-docs`, at this round; T-085's own file set is
  explicitly *not* requirements.md — "its trail line waits for the next
  requirements round" — which is why the line lands here). WHAT IT IS:
  documentation's diagram notation, inventory first (DIAGRAM convert /
  TABLE keep / CODE-LOG keep), each emitted diagram chosen by content —
  C4-style context/component views per O12, UML for flows and type
  sketches, SysML-ish only where genuinely apt — and every diagram must
  PARSE against the SHIPPED mermaid bundle (the dogfood rule: the viewer
  renders these docs). It changes **no requirement text here**: O12's
  rule already governs this repository's documentation only and adds no
  product feature (C-006, Scope above), so nothing in the FR/AC set
  moves.
- **O41** (owner input, 2026-11-30, registered on T-001 at 14:13:31Z) — "put on the roadmap, do not implement now: tabs in the MarkdownViewer."
  — recorded FIRST as a deferral: tabs (multi-document tabs) went to this
  repository's ROADMAP.md and to the tracking ticket **T-090** (born blocked),
  fenced by FR-002's single-document rule as then written, architecture's
  recorded line ("If parallel windows are ever wanted, that is a new
  requirement, not a hidden behavior"), and T-071's NICE-NOT-FIT disposition
  ("recorded, not rejected forever"). The deferral was then LIFTED by the
  owner on 2026-12-01 with the verbatim session goal, quoted on T-090 as
  that ticket's gate event: "implement the mentioned features and als fix
  issues if discovered" [sic] — read as the go for the tabs requirements
  round prepared as **T-092**, which is this round. WHAT LANDED HERE:
  **FR-038** (tabs — several documents in one window), with **FR-002**
  amended to its terms and **FR-032**'s ruling restated per tab (both in
  the doc's quote-old → replace style), **AC-046** for FR-038, and the
  amended legs of AC-002/AC-040. What it does NOT touch: no parallel
  windows (one window stays — architecture's line is answered, not
  deleted), no editing (C-003 stands), no network (Q-003), no capability
  entry, and the seven-message set gains NOTHING from this document —
  FR-038 PRICES any tab-command growth for architecture to grant, never
  granted here.
- **O42** (owner input, 2026-12-01) — "New feature: when i hover over the tab, the full path of the file should be displayed in a popup."
  — a hover TOOLTIP on the tab strip: the browser-tab habit of seeing
  WHERE a tab's document lives (T-071's muscle-memory axis). *Ledger note:*
  the goal-root ticket (T-001) is archived and refuses comments, so this
  verbatim's durable home is this section — recorded on **T-102** beside it.
  THE FENCE IT CROSSES, stated up front: the payload's no-path rule forbids
  this today — AR-4 ruling 2 (tab labels are file names only, never paths),
  FR-033's path boundary below, and AC-041's no-path pin. Owner word
  outranks the fence (the O36/O41 precedent): this round scopes the
  exception as **FR-039** with FR-033/AC-041 amended to their bounded form;
  ARCHITECTURE grants the crossing's shape and guards, design the tooltip
  mechanism (both cited, never solved here). What stays true regardless:
  the page never STORES or keys a path (FR-025's store rule untouched),
  `tab_action` keeps ordinals, and C-003 (no writes) / Q-003 (no network)
  stand.
- **O43** (owner input, 2026-12-01) — "In the Menu, File - Exit is missing."
  — a MISSING AFFORDANCE, reported defect-shaped: the viewer built no
  File → Exit at all (an earlier design judgment had quitting served by the
  OS chrome — FR-032's rationale, amended below). The owner's word
  supersedes: this round lands **FR-040** (quit the application) + **AC-048**,
  amends FR-032's rationale to its two-affordance form (Close = the
  document, Exit = the application — both exist, neither replaces the
  other), and touches nothing else: the exit is a SHELL-side menu arm (no
  message, no capability, no dependency, no network; nothing written beyond
  the already-documented seams), and design picks the exact call.
  *Ledger note: the goal root (T-001) is archived and refuses comments -
  this verbatim's durable home is this section, recorded on **T-112**
  beside it.*
- **O44** (owner input, 2026-12-01, two messages) — (1) "what is images doing?" (2) "so, lets add it as a security feature, if disabled, remotes are allowed."
  — the IMAGES round, owner-framed as a SECURITY feature: document images
  render (local always), and a user-facing security setting governs REMOTE
  image content — ENABLED (the delivery DEFAULT) blocks remote fetches;
  DISABLED allows them. The owner's word supersedes the images deferral
  (the Scope fence quoted above: "document-relative images" deferred) AND
  bounds the offline rule (Q-003): rendering itself still fetches nothing
  (mermaid/math/highlight assets stay bundled), and the ONE network use is
  the user-gated remote-image fetch of **FR-042** — images only, fetched
  shell-side, capped, no script can ever run (images are data), off by
  default. This round lands **FR-041** (render document images) +
  **FR-042** (the remote-content security setting) + **AC-049/AC-050**,
  amends the deferred-shortlist sentence and re-disposes **Q-003** (both
  quote old -> bounded), and prices the crossing for ARCHITECTURE (the
  asset route + the fetcher's shape are grants, cited never solved).
  *Ledger note: the goal root (T-001) is archived and refuses comments —
  this verbatim's durable home is this section, recorded on **T-123**
  beside it.*

**Scope.** MarkdownViewer is a *viewer*: open a file, render it. It is not an
editor and not a synchronization/collaboration service — see constraint C-003.
The amendment-round features are reading affordances and change nothing here:
search reads the displayed document, copy writes only to the system clipboard
(no file is ever modified — C-003 stands), and skins change presentation only.
O10's two open routes — the simple file open dialog and drag-and-drop — change
how a document *gets into* the viewer, never what happens to files on disk: a
drop reads the dropped file and renders it, nothing more (no write, no move, no
import — C-003 stands). O11's fullscreen changes only the window's *state* —
what is displayed is unchanged, and no new display mode is introduced
(FR-016). O12's mermaid+C4 rule governs this repository's *documentation*
only; it adds no product feature (C-006). O13–O19 add seven reading
affordances of the same kind: the skin chooser moves into a native View menu
(FR-017); zoom (FR-018) and an optional layout mode (FR-019) frame what is
displayed; print (FR-020) puts it on paper; reload (FR-021) re-reads the open
document; links (FR-022) move between documents; and syntax highlighting
(FR-023) styles code. None writes, moves or edits a file — C-003 stands.
O20–O22 adjust this family in place: the layout chooser joins the skins in
the native View menu and the header's layout toggle retires (FR-024); the
view settings and the layout mode are remembered across relaunch (FR-025) —
this reverses the earlier session-only reading for exactly those values and
keeps it for everything else, the window state included; and the menu
entries display their keyboard shortcuts as label text while the open dialog
gains the keyboard route the owner re-raised (folded into FR-001, FR-017,
FR-020 and FR-021 — the live firing of the existing chords is bug T-033's
subject, not a requirement change). O23–O25 rearrange and complete that same
menu family in place: the View menu groups its items into submenus — the three
skins together with their marks, the rest together (FR-017) — a fullscreen
toggle joins FR-016's chord as a second route (FR-016), and Zoom In / Zoom Out
/ Reset join FR-018's chords as a second route (FR-018). These are structure
and route changes to requirements that already exist, not new features: no
new display mode, no new state, nothing displayed changes and nothing on disk
is touched — C-003 stands. O26–O27 extend that same family in place once
more: the layout mode set gains its two orientations and infinite's document
width follows the window (FR-019 — with FR-017's enumeration and FR-024's
entries updated to match), and an About entry shows the software's credits
with third-party components and their licenses (FR-026). These are a framing
rule and an information entry: a dialog over the running window is the only
surface O27 adds, and nothing on disk is touched — C-003 stands. O29 — the
owner's "True pagination (big feature)" — reframes that same family in
place once more: the two A4 modes paginate for real, content breaking at
each sheet's end instead of flowing under painted separator bands (FR-019)
— for the reason O30 states ("the goal is, when it is dina4, that i can
properly print it!"), which makes the mode print-faithful (FR-019,
AC-034).
It changes only how content is *framed on screen*: no new surface, no new
state beyond the mode that already persists (FR-025), no file read or
written — C-003 stands — while the band presentation and its "visible
separation" oracles are superseded where they live (FR-019, AC-024), and
T-049's strengthened separator CSS (with T-050's strike-through fix in
flight) remains the interim A4 presentation until pagination ships. The owner's accompanying scope decision keeps the rest of the shortlist
deferred - raw-HTML sanitization, document-relative images, the extra bundled
mermaid families, diff fences, admonitions, KaTeX mhchem, and the rejected
set (remote embeds among them - offline stays decided) - none of it is a
requirement here. *Superseded in part by O44 - quoted old -> new:*
"document-relative images" deferred and "remote embeds ... offline stays
decided" both MOVE: FR-041 renders local document images ALWAYS, and
FR-042 makes remote image content follow the security setting (blocked by
default; fetched by the OS webview's own stack when the user disables it
- AR-6a). The REST of the
list stands deferred: raw-HTML sanitization, the extra bundled mermaid
families, diff fences, admonitions, KaTeX mhchem - and remote content of
any kind other than images (scripts, frames, documents) stays REJECTED. Two entries of that list have since come in through their
own owner rounds: O18 put anchor **routing** in scope (FR-022's rule for a
`#` href — neither an open nor a browser navigation), and O36's pick
consumes the rest of that line — item 10 brings the table of contents in as
FR-029, built on **element-view scrolling** so it needs no heading ids at
all, while items 14/25 lift the anchor *feature* itself — heading-id
emission and the slugger — as FR-036, for exactly those two consumers (the
fence-lift's one consumer statement lives there). Everything else on the
list stays deferred behind that same fence. O31–O32 add no feature: O31 is a store-placement
decision (the ticket store stays in the harness repository — recorded for
the trail, nothing in this specification changes), and O32 removes a
delivery mechanism — the installer and its packaging story leave the
project, the portable executables of FR-009 are the deliverable, and the
`.md` association O7 asks for survives via the standalone owner-run
registration scripts (FR-010 rewritten to that truth, Q-005 closed by the
owner's word); nothing displayed changes and nothing on disk is written by
the running application — C-003 stands. O36 — the owner's blanket pick of
the rubberduck review's HAVE-TO items 1–9 and COULD items 10–26 (O34's
review, O36's authorization) — adds the habit-parity family in place: the
window title names the open file (FR-027); Esc leaves fullscreen with the
find-bar-first rule (FR-016); find repeats after the bar closes and
prefills from the selection (FR-012); the right-click context menu's
Copy/Select All guarantee is stated for FR-013(i); the menu bar gains
mnemonics and an Edit home carrying Find, Select All and Copy (FR-017);
the document navigation keys act on the view (FR-028); Ctrl+wheel zooms
through FR-018's one zoom system, whose page-side readout shows the scale
(FR-018); the A4 modes gain the n/m page position and go-to-page
(FR-019); drag-over acknowledges the gesture (FR-015); the Q-006 lifts
land as the table of contents (FR-029) and the recent-files list
(FR-030), and FR-025's remembered set widens by exactly those two plus the
content-hash-keyed reading position (items 11 and 15); File gains Back
(FR-031 — item 13's Alt+left chord was recorded PENDING architecture's
five→six grant and never granted here; AR-3 granted it at T-079,
`26bbdc2`, and it ships at `8fab1e6`), Close (FR-032, one ruling for both
rows — its Ctrl+W chord was that same pending architecture ask, recorded
there and granted nowhere here; the same AR-3 grant covers it and it
ships too), Properties (FR-033), Help gains the keyboard-shortcuts dialog
(FR-034); fit-width joins as an ADDITIONAL toggle beside O26's
window-width default, which stays the default (FR-035); heading ids
arrive for exactly two consumers, copy-heading-link and go-to-heading
(FR-036 — the Scope-fence lift, bundled per the review's §4.4); and
mermaid source copy flips to allowed-on-request (FR-013(ii)'s
supersession, Q-007 dispositioned). All of it is reading affordances:
no file is written, moved or edited — C-003 stands; the message set stays
at seven (five until AR-3's grant at T-079, which added the field-less
`back` and `close_document`), the capability floor stays at two entries, offline stays decided
— and the NICE-NOT-FIT set 27–39 (editing/annotations/forms, PDF export,
cloud and sync, tabs and windows, tool rows, preferences, ruler tools,
tab-switching, multi-window split, marquee zoom, and find options) stays
**OUT** by the owner's category choice — the pick covers the HAVE-TO and
COULD categories only, recorded here once. *Superseded in part by O41's
lift, quoted old → new:* "the NICE-NOT-FIT set 27–39 … stays **OUT** by
the owner's category choice" — **tabs and tab-switching come IN** with
FR-038 (the owner's 2026-12-01 lift outranks the 2026-11-29 category pick
for exactly those two entries); everything else in that set — editing and
annotations, PDF export, cloud and sync, multi-window split, tool rows,
preferences, ruler tools, marquee zoom, find options — stays OUT
unchanged. O37–O40 change nothing about what
is displayed or written: O37 is the deliverable's *form* (proven and
documented at T-076, no requirement text), while O38 and O39 add
launch-intake behavior only — where a typed file argument is read from, how a
launch reaches a running instance, and what a switch does — every file still
arriving through the same open pipeline under FR-011's and FR-002's rules
(FR-037 governs the switches themselves), O40 changes this repository's
DOCUMENTATION only (mermaid notation replacing the ASCII-art diagram blocks —
exactly C-006's fence, conversion underway at T-085), and O41 changes what
is DISPLAYED: tabs (FR-038) hold several open documents in the one existing
window behind a tab strip — document-opening routes landing a new tab while
local links navigate the active tab in place (FR-002 amended, FR-032
restated per tab) - still no editing and no file
write (C-003 stands), still offline (Q-003 - since O44 bounded: FR-042's
user-gated image fetch), the capability floor still at
two entries, and the message set is at EIGHT in this document (AR-4's
`tab_action`, granted at T-105 for the strip): any NINTH message is
priced in FR-042/FR-038 for architecture to grant, never granted in
this document. No new surface beyond the tab strip and the tooltip, and
nothing written on disk - C-003 stands. O42 adds one display affordance on
top of the tabs family: hovering an open tab shows that document's full
path as a popup (FR-039) — text on hover only, nothing written, nothing
keyed (the page still never stores a path), a bounded widening of the
path rule rather than a new capability - C-003 stands. O44 adds the
IMAGES family: document images render (local always, via the shell-
mediated route), and remote image content follows the security setting
(default blocked; user-disabled = fetched by the OS webview's own stack
- AR-6a; images only, no script can ever run) - a bounded, user-gated
exception to the offline
rule, counted and priced in FR-041/FR-042 for architecture. O45 adds one
display affordance on the links family: resting over a link shows the
link's target as a popup (FR-043) - the verbatim markdown target, hover
only, never an absolute path (the no-path rule), the author's own link
title still winning. O46 adds the LINK ACTIONS family: right-clicking a
navigable document-relative link offers "Open in New Tab" (FR-044), and
over the rendered document the VIEWER's context menu replaces the webview
engine's own menu - whose items ("save link as", "more tools", "open
link in new window") are engine surface, inert or wrong for a viewer,
removed by the owner's word. O45/O46 also record the TWO LINK DEFECTS the
owner's testing exposed in shipped behavior (basis FR-022/FR-031, fixed
this round under AC-053): same-page `#fragment` links never scrolled (the
shell cancelled the very navigation that performs the scroll), and
document-relative links carrying a fragment (`other.md#section`) never
opened (the fragment rode into the path resolution). O47 adds the
NAVIGATION family: every tab keeps its OWN click history - Back AND
Forward, each with chord, File-menu and BUTTON affordances (the owner's
"more present" decree: a visible Back/Forward button pair in the
tab-strip chrome) - FR-045 prices Forward as a possible NINTH message
and the button depths as TabInfo fields for architecture to grant.
O49 adds the MERMAID FILE FORMATS: `.mmd` and `.mermaid` files open
directly and render as the ONE diagram they are (FR-046) - the accepted
set of FR-001/FR-015 is amended to three extensions, and the build
plane's association script registers all three. Source: the Mermaid
ecosystem's integration convention (the owner's link,
"Building an Integration - File extensions: .mmd or .mermaid; MIME type:
text/vnd.mermaid").
O50 and O51 (owner directives, 2026-12-20) state the PURPOSE the work
is judged by, both recorded as constraints (C-007, C-008): the
architecture SHALL stay modular so its parts can be given back to the
community (O50: "our architecture should be modular. that we can give
things back to the community."), and every addition SHALL be justified
by outcome and value against the mission - never by the ease of
producing it (O51: "in the age of AI, output is easy. However, outcome
and value, this is challenging. So, the purpose needs to be noted.").
O52 (owner directive, 2026-12-20, later the same day) supersedes O31's
store-placement decision: "for now on, you work with a markdown roadmap
only" and "goal is, that any dependency on Hephaestus and the .harness
we remove." Work is tracked in this repository's `ROADMAP.md` alone -
no ticket store, no ticket tooling, no harness checkout; what the
harness store held that matters (the decision trail and the per-item
evidence) moves into repository markdown. O31's proof-of-concept
rationale is history; the dependency is what goes.

## User Stories

- **US-001:** As a desktop user, I want to open a `.md` file and see it rendered
  as formatted text, so that I can read documents without wading through raw
  markup. (Source: O1)
- **US-002:** As an author of technical documentation, I want fenced mermaid
  blocks in a document to appear as diagrams, so that I can read the document the
  way it was meant to be understood. (Source: O3)
- **US-003:** As a student or researcher, I want `$…$` and `$$…$$` math in a
  document to appear as proper symbols and formulas, so that equations are
  legible. (Source: O3)
- **US-004:** As a user on Windows, Linux, or macOS, I want the same viewer on my
  platform, so that my group can read the same documents regardless of OS.
  (Source: O1 + O2)
- **US-005:** As a desktop user, I want a Markdown file I double-click (or open
  via right-click → Open) to appear rendered in MarkdownViewer — my default
  Markdown viewer — with no intermediate dialog, so that reading a document
  takes no extra steps. (Source: O7)
- **US-006:** As a reader of a long document, I want to search for text inside
  it and copy content out of it — a passage, a rendered mermaid diagram, or a
  formula — so that I can find and reuse what I need without leaving the
  viewer. (Source: O8)
- **US-007:** As a reader who works in different lighting (and whose operating
  system switches between day and night themes), I want to choose a dark,
  bright, or system-following appearance, so that the document is comfortable
  to read at any time. (Source: O8)
- **US-008:** As a reader with a file manager window next to the viewer, I want
  to drag a Markdown document onto the view — or pick one in a simple file open
  dialog — so that opening the next document takes whichever gesture is
  handier. (Source: O10)
- **US-009:** As a reader who wants the text without the chrome around it, I
  want to switch the viewer full screen and back while my document stays open,
  so that the document gets the whole screen on demand. (Source: O11)
- **US-010:** As a reader who already knows how browsers behave, I want the
  usual controls — picking my appearance from the View menu, zooming with the
  standard shortcuts, switching to A4-style pages, printing, reloading,
  following links in my documents, and reading highlighted code — so that
  nothing in the viewer surprises me. (Source: O13…O19)
- **US-011:** As a reader who has tuned the viewer to my liking, I want the
  layout choices and the keyboard shortcuts to appear in the menu, and my
  skin, zoom and layout to be waiting for me the way I left them when I
  reopen the application, so that I do not set the same things up every
  time. (Source: O20…O22)
- **US-012:** As a user who cares what software runs on my machine, I want an
  About entry that shows the viewer's credits — the third-party components
  and their licenses — so that I can see exactly what I have installed.
  (Source: O27)
- **US-013:** As a reader who already has viewing habits from other
  viewers, I want the window to say which file is open, the usual keys
  and menu entries to do the usual things (find, copy, close, go back,
  escape fullscreen), and the navigation aids — a table of contents, my
  recent files, my place in the document — so that nothing in this viewer
  fights what my hands already know. (Source: O36)
- **US-014:** As a reader with several documents in flight, I want each open
  document to live in its own tab - keeping my place in each, opening the
  next file beside the current one instead of over it - so that I can move
  between documents without losing where I was. (Source: O41)
- **US-015:** As a reader checking a link's destination, I want the target to
  appear when I rest over the link, so that I know where a link leads before
  following it. (Source: O45)
- **US-016:** As a reader comparing documents, I want to open a link in a new
  tab from its right-click menu, so that I keep my place in the current
  document, like in a web browser. (Source: O46)
- **US-017:** As a reader following links across documents, I want Back and
  Forward - with visible buttons - that follow the click history of THE TAB
  I am in, so that I can retrace and resume my reading path like in an HTML
  browser. (Source: O47)

## Functional Requirements

Each requirement is written in EARS syntax and carries **Source** (the owner
sentence it distills) and **Oracle** (the observable pass/fail check).

- **FR-001 (open and render).** WHEN the user opens a local Markdown file
  (`.md`) in the running application — through the **simple file open dialog**,
  i.e. the application's open command (File → Open…) invoking the platform's
  native, single-file open dialog, which is the mechanism O10 now names
  ("or just has a simple file open dialog") — the MarkdownViewer SHALL display
  the file's content rendered as a formatted document (headings, lists, links,
  emphasis, tables and code blocks styled) rather than as raw source text.
  The dialog is the *in-app* open mechanism and nothing more: O10 asks for a
  simple dialog, not a custom file browser — no preview pane, no
  file-management actions (any of those would exceed the owner's
  words). One clarifier since O36: the recent-files list (item 11) lives
  in the File MENU (FR-030), never inside this dialog — the dialog
  itself stays the simple native single-file picker O10 named. The other two routes into this same rendered state are unaffected:
  the association launch (FR-011) opens with **no** dialog at all, and
  drag-and-drop (FR-015) is the gesture route.

  **Keyboard route to the dialog — demanded by this round.** The owner
  re-raised "ctrl - o does not work", twice, so a working keyboard route is
  now a requirement: the MarkdownViewer SHALL open this same native
  single-file dialog from the keyboard with the platform-conventional chord
  **Ctrl+O** (Cmd+O on macOS). It cannot be the menu's native accelerator —
  T-023's measured finding is recorded (native menu accelerators do not
  dispatch while the page holds focus, source-proven) — so the chord is a
  keyboard route of its own, and its mechanism is architecture-shaped:
  design's flag 4 states what such a route needs — "a dialog capability
  and/or a fifth message — an architecture-amendment-shaped ask for a
  requirements round first (no requirement currently demands the chord)".
  This is that round: design proposes and architecture decides (dialog
  capability and/or a fifth message, or another architecture-approved
  route) — the deciding is done: AR-1 granted flag 4's option (iii), the
  field-less `OpenDialog` (granted at T-039; implemented at T-041) — and a
  dialog capability would move the two-entry capability floor
  — architecture's call, not a quiet one — under the standing never-a-hack
  rule: no eval, no script tricks, no accelerator the platform will not
  dispatch. The chord is shown on File → Open…'s label as text, per the
  menu-label rule in FR-017.
  - Source: O1 — "It should be a markdown viewer…" (open a file, render it);
    O10 — "or just has a simple file open dialog" (the in-app mechanism);
    the re-raised "ctrl - o does not work" (the keyboard route).
  - Oracle: invoke File → Open… — the native single-file open dialog appears;
    pick a fixture file whose first line is `# Title`; the view shows a
    styled heading "Title" and no literal `#` marker. Press **Ctrl+O** (Cmd+O
    on macOS) — the same native single-file dialog appears and the same pick
    renders the same way (the keyboard route, mechanism per design flag 4 —
    architecture decides), and File → Open…'s label carries the chord as
    text.

- **FR-002 (open documents into tabs — the switch rule, AMENDED by O41).**
  *Superseded, quoted old → new:* "WHEN the user opens a different file while
  a document is displayed, the MarkdownViewer SHALL replace the current view
  with the newly opened document. Two further view changes join this same
  replace family under O36: File → Back (FR-031) steps to the previously
  displayed document as a switch of exactly this kind, and closing (FR-032)
  leaves the empty view — in every case documents never stack, so exactly one
  document (or the empty view) is on screen at a time."
  *New (from here on):* WHEN the user opens a different file while a
  document is displayed, the MarkdownViewer SHALL open the newly opened
  document as a NEW TAB and make that tab active — the previously displayed
  document stays open in its own tab (an open never discards the current
  document) — and exactly one document SHALL be on screen at a time: the
  active tab's, or the empty view where no tab exists. Documents stack IN
  TABS, never in windows (exactly one window — FR-038). Opening a path that
  is already open in a tab SHALL activate that tab instead of opening a
  duplicate. Local document LINKS are navigation, not opens: they
  navigate the active tab in place (FR-022's rule — the browser habit,
  and what keeps FR-031's history meaningful). File → Back (FR-031)
  re-runs the open path over the SESSION's history — the step's document
  becomes the active tab, or its existing tab activates — and closing
  (FR-032) closes the active TAB: where another tab remains its document
  is displayed, where none remains the view is the empty state.
  Two launch-side clauses make exactly that rule hold where the file arrives
  from *outside* the running window (O38):
  - **The running instance is served, never doubled (the warm case).** WHEN a
    MarkdownViewer launch carrying a file argument arrives while an instance
    is already running, that instance SHALL be the one that opens the
    document — its window comes to the front and the newly launched file
    appears as a NEW TAB there — and **no second window** SHALL appear
    (one window decides it; the "no second document" half retires with
    the tab amendment above — quoted old → new there). The file SHALL be read relative to
    the directory the launch came from: the launching process's working
    directory, NOT the directory the running instance was started in — so
    `MarkdownViewer bar.md` typed in any folder shows *that* folder's
    `bar.md` as a NEW TAB in the window already on screen (an open never
    replaces the displayed document either — O41) — while an absolute path
    (the association's `%1`) is used unchanged. A launch with no file
    argument is the focus-only case: the window comes to the front and
    nothing switches, no tab opens.
  - **The multi-file policy, stated where this rule meets argv.** WHEN a
    launch names more than one file, the FIRST file argument SHALL become the
    document and every further file argument SHALL be named on the launching
    shell's standard error and dropped — reported, never silently guessed
    away (the active tab shows that first document, FR-002's rule; the
    extras are observable). UNCHANGED BY O41: multi-file argv does NOT open
    one tab per argument — the lift says nothing about argv, and O38's
    first-wins policy stands as shipped (T-077).
  - Source: O1 — a viewer lets the user open a file; O38 — "also, command line should be possible e.h. MarkdownViewer foo.md"
    (the launch-side cases: the already-running instance, and more than one
    file argument); O41 — "put on the roadmap, do not implement now: tabs in
    the MarkdownViewer" (2026-11-30), lifted by "implement the mentioned
    features and als fix issues if discovered" (2026-12-01) — the tab terms
    above.
  - Oracle: open file A, then file B; B's content is displayed in the new
    active tab AND A remains open in its own tab — select A's tab and A's
    document returns (the old "shows B's content and none of A's" leg is
    superseded; AC-002 carries that restatement quoted old → new).
    Owner-run (the executable is never agent-run): with the app running
    and a document displayed, start `MarkdownViewer bar.md` from another
    folder — the existing window comes to the front and shows `bar.md` as a
    NEW tab, with no second window (the discriminating leg); start it with
    no argument from another folder — the window only comes to the front
    and no tab opens; start `MarkdownViewer a.md b.md` — `a.md` is displayed
    and `b.md` is named on the launching shell's standard error (first wins,
    unchanged). Headless: the intake policy's units (first argument wins,
    extras reported, relative input joined onto the forwarded directory)
    plus the tab-open unit (an open route yields a new active tab; a repeat
    path activates the existing tab).

- **FR-003 (mermaid diagrams).** WHEN the opened document contains a fenced code
  block marked ` ```mermaid `, the MarkdownViewer SHALL render that block as a
  diagram (vector or raster image) instead of displaying the mermaid source as
  literal code text.
  - Source: O3 — "It should support mermaid … rendering."
  - Oracle: open a fixture containing a ` ```mermaid ` flowchart block; a diagram
    image appears in place of the block, and the mermaid source text is not shown.

- **FR-004 (inline math).** WHEN the opened document contains inline math
  delimited by single dollar signs (`$…$`), the MarkdownViewer SHALL render it as
  formatted mathematical symbols, not as the raw characters between the dollars.
  - Source: O3 — "…and math symbols rendering."
  - Oracle: open a fixture containing `$x^2$`; the view shows a formatted x² and
    no literal `$` characters or raw `x^2` source.

- **FR-005 (display math).** WHEN the opened document contains display math
  delimited by double dollar signs (`$$…$$`), the MarkdownViewer SHALL render it
  as a formatted display-formula block presented separately from the surrounding
  paragraph.
  - Source: O3 — "…and math symbols rendering."
  - Oracle: open a fixture containing `$$\int_0^1 x\,dx$$`; the view shows a
    formatted integral on its own line, with no literal `$$` delimiters visible.

- **FR-006 (unreadable file).** IF the selected file cannot be opened or read
  (missing, unreadable, or not a text file), THEN the MarkdownViewer SHALL
  display a visible error message and SHALL remain open and responsive so the
  user can attempt another file open.
  - Source: O1 — "a markdown viewer" (the viewer's open path must report a file
    it cannot read instead of failing).
  - Oracle: attempt to open an unreadable file; an error message is shown, the
    window stays responsive, and opening a valid file afterwards succeeds.

- **FR-007 (invalid mermaid or math).** IF a mermaid block or a math expression
  in the opened document cannot be parsed, THEN the MarkdownViewer SHALL show a
  visible indication in place of that block or expression and SHALL still render
  the rest of the document.
  - Source: O3 + O5 — support mermaid/math; no errors (a broken fragment must not
    take down the view).
  - Oracle: open a fixture containing one malformed mermaid fence and one
    malformed `$…$` expression; both spots show an inline indication, the
    remainder of the document renders normally, and the application does not
    crash.

- **FR-008 (one codebase).** The MarkdownViewer SHALL be built for all three
  target platforms — Windows, Linux, macOS — from a single source tree and a
  single build definition; platform-specific differences SHALL be confined to
  build and packaging configuration, not forked product sources.
  - Source: O1 (three platforms) + O2 ("optimal cross platform language and
    libraries").
  - Oracle: the identical commit builds successfully on each of the three
    platforms, and inspection shows one implementation source set (no
    per-platform copies of the product code).

- **FR-009 (deliverable per platform).** WHERE the target platform is Windows,
  the build SHALL produce `MarkdownViewer.exe`; WHERE the target platform is
  Linux, it SHALL produce an executable named `MarkdownViewer`; WHERE the target
  platform is macOS, it SHALL produce an `MarkdownViewer.app` application bundle.
  Each deliverable SHALL launch and open a window on its platform.
  - Source: O1 — "a markdown viewer for windows, linux and mac" (the per-OS
    deliverable that makes that true).
  - Oracle: build on each platform and check the named artifact exists there and
    starts a windowed application when run.

- **FR-010 (default Markdown handler).** The portable executables of FR-009
  are the deliverable and are sufficient as they are (O32 verbatim: "the
  executables are sufficient, so remove the installer part"): MarkdownViewer
  ships no installer, and no packaging or installation step participates in
  the association. MarkdownViewer SHALL be registrable as an
  operating-system handler for Markdown files (`.md`) on Windows, Linux and
  macOS, and the user SHALL be able to make MarkdownViewer the **default**
  handler for those files, so that opening a Markdown file from the file
  manager — right click or double click — launches MarkdownViewer (the WHY,
  O7 verbatim: "this should become my default Markdown viewer, e.g. right
  clicking and fast opening and rendering"). Association is provided by
  **standalone build-plane scripts** owned by the repository and run **by
  the owner** — `registration/register.ps1` and its mirror
  `registration/unregister.ps1` (owner-run, zero installer; agents never
  execute registration — no installs, the standing rule). The running
  application SHALL never register anything: registration material lives
  outside the executable and is never written by the running app (the
  runtime boundary — association is a build-plane artifact, not a runtime
  action). The per-platform mechanism class may be named as options —
  Windows shell/registry association (the shipped script pair implements it,
  user scope), Linux `.desktop` entry with a Markdown MimeType set as
  default via `xdg-mime`, macOS `Info.plist` document type registered with
  Launch Services — while the exact mechanics beyond the shipped pair are
  decided at system/architecture stage.
  - Source: O7 — "this should become my default Markdown viewer" + O32 —
    "the executables are sufficient, so remove the installer part".
  - Oracle (headless): the registration scripts exist as a mirror pair and
    declare the `.md` association material, and the shipped application
    source contains no registration path — the running app never registers.
  - Oracle (owner-run, last stage — nothing agent-side ever executes
    registration): after the owner runs `registration/register.ps1`, the OS
    lists MarkdownViewer among the handlers for `.md` files, and after the
    user designates it the default handler, right-clicking or
    double-clicking a `.md` file in the file manager launches
    MarkdownViewer — both states observable through that platform's own
    handler query or file-manager "Open with" UI; after the owner runs
    `registration/unregister.ps1`, exactly that material is removed and the
    machine returns to its pre-registration state.
  - Supersession (O32): the previous text framed this requirement as
    "WHERE MarkdownViewer is installed on a target platform, the
    deliverable SHALL register MarkdownViewer as an operating-system
    handler …" and ended "Registration support is what makes a packaging
    story required (see Q-005); installer formats, distribution channels
    and auto-update remain deferred" — that framing is gone with the
    installer: there is no installation step, no packaging story (Q-005
    re-disposed by O32), and nothing of that kind is deferred, because the
    owner has ruled the executables sufficient.

- **FR-011 (launch with file path).** WHEN the operating system — or a
  command line — launches MarkdownViewer with a Markdown file path
  (double-click, right-click → Open, any equivalent association-triggered
  launch, **or a terminal invocation naming a file**: `MarkdownViewer
  foo.md`), the application SHALL open a window showing that file's rendered
  content, with **no intervening open-file dialog**. THE RESOLUTION RULE
  (O38): a path given to a launch SHALL be read relative to the directory the
  launch came from — the launching process's working directory, i.e. the
  terminal's current folder for a typed invocation — so a relative argument
  opens *that* folder's file, and an absolute path (the association verb's
  `%1`) is used unchanged; the resolution happens once, when the launch is
  accepted, never re-resolved later against some other directory. This is the
  association-entry counterpart of FR-001: it lands in the same rendered
  state the in-app open produces, while FR-002 (switching documents inside a
  running instance — including its warm case) and FR-006 (a file that cannot
  be read) continue to apply unchanged. This launch path is measured
  against the existing envelopes — NFR-PERF-003 (window shown and interactive
  within 1.5 s of cold launch) and NFR-PERF-001 (first fully rendered frame
  within 2.0 s) — and introduces no new numbers.
  - Source: O7 — "right clicking and fast opening and rendering" (path in,
    rendered window out, no dialog, within the existing speed budgets);
    O38 — "also, command line should be possible e.h. MarkdownViewer foo.md"
    (the terminal route and the relative-argument resolution rule).
  - Oracle: with MarkdownViewer associated, double-click a fixture `.md` file
    in the file manager; a window opens showing the file rendered and no
    open-file dialog appears, and a cold-start launch meets NFR-PERF-003 and
    NFR-PERF-001 as stated there. Owner-run terminal leg (the executable is
    never agent-run): given a folder containing `foo.md`, run
    `MarkdownViewer foo.md` from that folder's terminal — the window renders
    *that* folder's `foo.md` with no dialog and no error (the relative
    argument read against the launching directory); repeat with the absolute
    path to the same file — it opens unchanged (the association's form).

- **FR-012 (in-document text search).** WHEN the user opens the in-document
  find bar — invoked with the platform-standard find shortcut (Ctrl+F on
  Windows and Linux, Cmd+F on macOS) — and enters a query, the
  MarkdownViewer SHALL find every occurrence of that query in the document's
  displayed text, indicate each occurrence in the view (with the occurrence
  being navigated to distinguishable from the others), display the total
  match count — including zero with a no-match indication when nothing
  matches — and, on next/previous, move the indication through the matches in
  document order, wrapping from the last match to the first and from the
  first to the last. Those four elements — query input, match indication,
  match count, next/previous navigation — are the chosen floor because they
  are the minimum at which "text search" (O8) is actually usable: a query box
  with no indication of where the hits are, no count, and no way to step
  through them would not let the reader locate anything. Matching is plain,
  case-insensitive literal text: no
  regular expressions, wildcards, fuzzy matching, a case toggle, or a
  replace function (replace would be editing — C-003; the rest exceeds what
  O8 asks for). What is searched is the text as displayed — a rendered
  mermaid diagram is an image and contributes no searchable text, which
  stays consistent with FR-003 keeping its source out of view. Two routes
  into this same search join it under O36 (items 3 and 20 of the pick):
  - **Repeat — F3 and Ctrl+G (the find-repeat reflex).** WHEN the user
    presses **F3** or **Ctrl+G** — with the find bar open or closed, after
    a query has run — the MarkdownViewer SHALL step to the next match of
    that query: the SAME match set, count, document order and wrap-around
    the query produced, with the indication moving exactly as next/previous
    does (and where the document or mode has changed since, the indication
    re-derives rather than going stale — the invariant FR-019 states for
    find, applied here too). IF no query has been entered yet, THEN the
    chord opens the find bar instead of doing nothing — the reflex reaches
    the feature rather than dying silently. The window's only Escape rule
    is unchanged by this: Escape still closes the find bar when it has
    focus (FR-016 states Esc's second meaning, fullscreen).
  - **Selection prefill — find-from-selection.** WHEN the user has a
    text selection in the rendered document and invokes find (Ctrl+F /
    Cmd+F), the MarkdownViewer SHALL open the find bar with the query
    input **prefilled with the selected text**, and that query behaves
    exactly as if it had been typed — same plain, case-insensitive literal
    matching, same indication, count and stepping (an empty or no
    selection leaves the bar's query untouched: prefill never clears a
    query the reader chose). The prefill is a convenience route into this
    requirement's own search, not a second search mode.
  Search introduces no new time budget: with the find feature present,
  NFR-PERF-001 (first fully rendered frame of the 1 MB document ≤ 2.0 s) and
  NFR-PERF-002 (re-render ≤ 300 ms) SHALL still hold as stated — the feature
  must not push these existing envelopes out of range.
  - Source: O8 — "text search" (the envelope non-regression: O4 — "Load and
    rendering speed is key"); the repeat chord and the selection prefill —
    O36 (items 3 and 20 of the pick).
  - Oracle: open a fixture containing a planted term with a known match
    count N; invoke find and enter the term — all N occurrences are
    indicated, the count reads N, and repeated next (then previous) visits
    every occurrence in document order with wrap-around; enter an absent
    term — the count reads zero with a no-match indication. Then the two
    O36 routes: with that search run, **close the find bar** and press F3
    (then Ctrl+G) — stepping continues through the same N matches with the
    indication moving and wrap-around intact (reopen the bar: the count
    still reads N); with no query ever entered, press F3 — the find bar
    OPENS (nothing-silent is a failure); select a known word in the
    document and invoke find — the query input carries that word and its
    matches show (count as if typed, plain literal rules unchanged). Then
    run the NFR-PERF-001 and NFR-PERF-002 tests unchanged: both pass with
    the find feature present (no new numbers introduced).
  One interaction with FR-019 stated since O29: search runs over the
  document's text in **every layout mode** — pagination changes framing,
  not text, so the match set and the count are mode-independent — and in
  a paginated mode next/previous SHALL still land on the match with the
  indication on it, the indication re-derived after any mode reflow rather
  than left stale (the invariant FR-019 states; AC-034's find leg
  exercises it).

- **FR-013 (copy content).** The MarkdownViewer SHALL let the user copy each
  of the three content forms O8 names, each putting a precisely defined
  payload on the system clipboard:
  (i) **selected document text** — WHEN the user selects text in the rendered
  document and invokes the platform-standard copy command (Ctrl/Cmd+C or the
  context menu's Copy), the MarkdownViewer SHALL place exactly the selected
  text, as displayed, on the clipboard as plain text. No new control is
  needed: the rendered document is already selectable text, so the
  requirement is that selection-copy works and reaches the clipboard.

  **The right-click route, stated as a guarantee (O36 item 6).** A right
  click over the rendered document with a selection SHALL reach a context
  menu from which **Copy and Select All work** — the platform-standard
  habit this requirement already leans on ("the context menu's Copy").
  Two truths held apart, so the guarantee cannot be read as more than it
  is: (a) WHAT BINDS is the user-observable outcome — right-click, Copy,
  selection on the clipboard — and it binds whether the platform's
  webview supplies its native menu (today's relied-on default: this
  round verified against source that our tree builds no context menu and
  suppresses none, so the engine's default is what shows) or the viewer
  itself has to present one; (b) WHAT IS UNKNOWN HEADLESS is whether the
  native menu actually appears on every target webview — native behavior
  no source read can settle — so the oracle carries an owner-run probe
  leg for exactly that (the review's probe 1): IF the native menu does
  not appear on a target, the guarantee does not weaken — the viewer
  SHALL provide the context menu there (a frontend-built menu carries it
  with no crossing and no capability). Viewer-specific entries MAY join
  that menu — find-from-selection is the example the review names, and
  find state lives page-side so it crosses nothing — permitted, not
  required; the floor is Copy and Select All reachable by right-click.
  (ii) **the rendered mermaid content — image first, and since O36 its
  source on request.** WHEN the user activates the copy control on a
  rendered diagram, the MarkdownViewer SHALL place image data of that
  rendered diagram on the clipboard. Reasoning, because FR-003's oracle
  says the mermaid source text is not shown after rendering:
  selection-copy cannot reach the source (there is no source text in the
  view to select), and the owner asked for "the rendered mermaid" — what
  is rendered is the diagram, so that control's payload is the diagram as
  an image. WHAT CHANGED under O36's item 26 — the Q-007 flip, old →
  new. *Old (this text until O36):* "the MarkdownViewer SHALL place image
  data of that rendered diagram on the clipboard, **and SHALL NOT place
  the mermaid source there** … A source-copy affordance is deliberately
  not provided: it would go beyond O8's wording; if the owner later wants
  mermaid source on request, that is a new requirement (parked as
  Q-007)." *New (from here on):* the owner made exactly that request —
  O36's item 26 picks the review's D9 row and dispositions Q-007 — so
  MarkdownViewer SHALL ALSO offer a **mermaid source-copy affordance**:
  WHEN the user invokes it on a rendered diagram, the MarkdownViewer
  SHALL place that diagram's mermaid **source** on the clipboard as text
  (the fence line included — the payload a diagram author wants back).
  The "SHALL NOT" above is superseded for the source affordance and kept
  for the image control: the image copy still yields image data with no
  source text in it (the oracle below still pins that), so both payloads
  now exist side by side, neither replacing the other. The affordance's
  shape — a second control on the figure, a context-menu entry — is
  design's choice; the clipboard route is the one copy already uses, so
  this adds no message and no capability.
  (iii) **math content** — WHEN the user activates the copy control on a
  rendered formula, the MarkdownViewer SHALL place that formula's original
  markup exactly as written in the document, `$…$` / `$$…$$` delimiters
  included (e.g. `$$\int_0^1 x\,dx$$`), on the clipboard as plain text.
  Reasoning: the rendered glyphs do not survive a plain-text selection
  faithfully (layout, super-/subscripts and ordering are lost), while the
  markup is reachable from the original file — it exists there even though
  FR-004/FR-005 keep it out of view — and pastes back into any Markdown
  document unchanged. That asymmetry with (ii) is deliberate: mermaid's
  source is unreachable after rendering (FR-003) — no selection can reach
  it, and since O36 it moves only through the explicit source-copy
  affordance (ii) requires, never through a selection — so the diagram
  travels as an image, while a formula's original markup is itself the
  reusable payload — it pastes back into any Markdown document unchanged —
  and an image of the rendered expression would be neither searchable nor
  reusable, so image copy is deliberately not offered for formulas.
  The block-level copy control (one per rendered diagram and one per rendered
  formula) is the minimal affordance for (ii) and (iii); its placement and
  appearance belong to the design stage. In every case copying writes only to
  the system clipboard — no document or file is modified — so copy is not
  editing and C-003 stands untouched.
  - Source: O8 — "copy function e.g. text or the rendered mermaid or math
    content."; the right-click context-menu guarantee and the source-copy
    flip — O36 (items 6 and 26 of the pick).
  - Oracle: (i) select a known phrase in a rendered paragraph, copy, and read
    the clipboard — it holds exactly that phrase as plain text; right-click
    that selection (the context-menu probe, owner-run — honest about the
    native unknown: what the probe decides is WHICH implementation carries
    the guarantee, never WHETHER it binds) — a context menu appears carrying Copy (and
    Select All), and choosing Copy puts the selection on the clipboard; IF
    no native menu appears on this platform, the viewer's own context menu
    must appear instead — the leg passes either way, and the "which"
    answer is recorded; (ii) activate the copy control on the fixture's
    rendered flowchart — the clipboard contains image data depicting that
    diagram and contains no mermaid source text; THEN invoke the
    source-copy affordance on the same diagram — the clipboard text IS
    that diagram's mermaid source, fence line included (the image copy and
    the source copy both working, side by side); (iii) activate the copy
    control on the fixture's `$$\int_0^1 x\,dx$$` block — the clipboard
    text is exactly `$$\int_0^1 x\,dx$$`. In all cases no file on disk
    changes (checksum before/after identical), so C-003 holds.

- **FR-014 (display skins).** The MarkdownViewer SHALL provide exactly three
  skins — **dark**, **bright** (the light skin), and **system** — and SHALL
  apply the selected skin at runtime to the whole window: title bar/chrome,
  document background, text, and controls. **system** follows the operating
  system's color preference (`prefers-color-scheme` or the platform's
  equivalent), including a preference changed while the application is
  running. WHEN the user selects a different skin, the MarkdownViewer SHALL
  switch the appearance immediately while the current document stays
  displayed — no reload and no file re-open. WHEN the application starts it
  SHALL restore the previous session's skin selection where one is
  remembered, and SHALL default to **system** where none is (a first run, or
  an empty store). The remembering — what is stored, where, and how it is
  re-applied at launch — is FR-025's requirement (O21), cited here rather
  than restated. One reversal, stated openly: this clause used to read "the
  previous session's selection SHALL NOT be remembered: every launch begins
  in system mode" — the O8-era reading, held because O8 asked for the three
  skins and said nothing about remembering, which kept the system stage's
  no-persisted-state decision (SW-007) true. O21 — "the editor should
  remember the settings for view and layout" — is the owner word that
  reverses it: these view settings persist (FR-025), and SW-007 is narrowed
  accordingly — everything else stays session-only. The skin
  covers the viewer's own surface only: pixels inside rendered diagrams and
  formulas are document content and are not re-themed — no diagram- or
  formula-skin requirement is introduced here.
  - Source: O8 — "dark, bright and system skin."
  - Oracle: with the OS color preference emulated as dark, start the
    application — the document surface shows a dark background with light
    text (system = dark); select **bright** — background and text switch to
    a light surface with dark text while the document remains displayed;
    select **dark** — dark surface with light text; select **system** — the
    appearance again matches the OS preference, and flipping the emulated OS
    preference while running updates the window without a restart; then
    select **dark**, quit, and relaunch — the application starts in
    **dark** (the selection remembered, per FR-025), while a launch with no
    stored selection starts in **system** (matching the OS).
    Each skin state is observable from the computed background/text colors
    of the document surface.

- **FR-015 (drag-and-drop a document into the view).** WHEN the application is
  open and the user drags a Markdown document onto the view and drops it, the
  MarkdownViewer SHALL open and render that document exactly as the file open
  dialog does — the drop is a second *route* into FR-001's rendered state, not
  a second open pipeline. The derivation follows O10's own words ("if the
  markdown is open, that one can drag and drop a document into the view"), and
  the questions those words leave open are decided here:
  - **Accepted file set — the same as the open path, nothing added.** The drop
    accepts exactly what File → Open… accepts (FR-001's Markdown documents,
    `.md`): acceptance is one rule for both routes, so the dialog's filter and
    the drop cannot disagree about what counts as a document, and
    drag-and-drop introduces no new accepted type.
  - **A drop is a switch under FR-002 (restated by O41).** *Superseded,
    quoted old → new:* "The dropped document replaces the current one
    wholesale: the view shows the new document and none of the old one's
    content or badges (FR-002's replace semantics, unchanged), and the file
    watch follows — the previous document's watch is released and the
    dropped path becomes the watched path — so the refresh path
    (NFR-PERF-002's trigger) tracks the document now displayed, not the one
    that was." *New (from here on):* the dropped document opens as a NEW
    ACTIVE TAB (FR-002 as amended / FR-038(c)'s open class): the previously
    displayed document stays on screen in its own tab and its watch KEEPS
    running (nothing was closed), the dropped path is watched by ITS tab,
    and the refresh path (NFR-PERF-002's trigger) tracks each watched tab's
    own document — a drop never discards what was on screen.
  - **A rejected drop follows FR-006, visibly.** IF the dropped item is not a
    single document the open path accepts (a different file type, a folder, or
    more than one item) or cannot be read, THEN FR-006 applies unchanged: a
    visible error message, the application stays open and responsive, and a
    subsequent open — by dialog or by dropping a valid document — recovers.
    The view state is consistent with FR-006's failure rule: the error becomes
    what is displayed — as it does for a rejected File → Open… pick, the same
    open path — because a drop and a dialog pick are one operation and one
    operation must have one failure rule (a drop-failure that kept the old
    document while a dialog-failure replaced it would make the failure rule,
    and the view it leaves behind, depend on the gesture). What this path must
    never do is crash or fail silently: a rejected drop always shows the
    visible error — never a no-op the user has to guess about, and never a
    view that quietly pretends the drop succeeded.
  - **Drop = open, nothing else.** Reading the dropped file and rendering it
    is the entire behavior: no file is written, moved, copied, imported or
    renamed — C-003 stands, and every file involved keeps its checksum.
  - **A document, singular.** O10 says "a document": this requirement covers
    dropping one document file. A folder or multi-item drop is not a required
    open — it falls under the rejected-drop rule above rather than gaining a
    bulk-import behavior the owner did not ask for.
  - **Drag-over feedback (O36 item 24) — the guarantee, and nothing about
    the mechanism.** WHILE a Markdown document is being dragged over the
    view, the MarkdownViewer SHALL show a visible indication that the
    gesture is recognized — a drop-target acknowledgment — and the
    indication SHALL clear when the drag leaves the view or completes. The
    drop's rules above are untouched: this changes no acceptance rule, no
    failure rule, no outcome (a rejected drop still shows FR-006's visible
    error; an accepted drop still opens and renders). HOW the indication is
    shown is design's decision, cited not solved: the shell already
    receives the drag's Enter/Over/Leave events, so showing the
    acknowledgment in the webview means carrying that state through the
    existing render envelope (a contract widening, explicitly NOT a
    message beyond the contract's seven — no eighth) while a shell-drawn overlay crosses nothing at all — design
    picks, states the choice, and never a hack. Whether the indication
    distinguishes an item that would be rejected is design's detail under
    FR-006's rule, not a second floor.
  - **The condition "if the markdown is open" is the case O10 names, not a
    restriction.** With a document displayed is the case that must work; the
    same drop into the empty view is the same open route with nothing to
    replace, so no separate requirement for it is invented either way.
  - **Live route status — cited, not solved.** The owner re-raised this
    route ("drag and drop does also not work") during the acceptance run and
    observed the drop being **accepted while the content did not swap** —
    the state T-024's discriminator labels (c), which challenges T-024's
    recorded premise (an upstream one-shot drop-target race — no event
    arriving at all) on this machine. The re-diagnosis is bug T-032's
    subject: if the drop events do arrive here, this oracle's live legs
    below are their proof path; if the upstream race is reaffirmed with that
    datum, the fallback decision (an app-side OLE dropzone) rides a design
    round per T-024's close-out. Neither mechanism is decided here — the
    requirement and this oracle stand unchanged either way.
  - Source: O10 — "if the markdown is open, that one can drag and drop a
    document into the view…" (a second, gesture-based open route for the
    already-running viewer); the drag-over acknowledgment — O36 (item 24).
  - Oracle: with file A displayed, drag fixture file B (a `.md`) onto the view
    and drop it — B's content is rendered and none of A's remains, and a
    change to B on disk then refreshes into the view (the watch follows the
    dropped path); BEFORE that drop, drag B over the view without releasing —
    a visible acknowledgment appears while the drag hovers and clears when
    the drag leaves (the item-24 guarantee; owner-run live leg, same
    run as the drop itself); drag a non-Markdown file (a `.png`) or a folder onto the
    view — a visible error appears per FR-006, the window stays responsive,
    nothing crashes and nothing is silently swallowed, and dropping a valid
    document afterwards opens it; checksums of all involved files before and
    after every drop are identical (open only — nothing written, moved or
    imported).

- **FR-016 (full screen).** WHILE a document is open, WHEN the user invokes
  the fullscreen trigger — either the platform-conventional fullscreen chord,
  **F11** on Windows and Linux and **Ctrl+Cmd+F** on macOS, the chord browsers
  and media viewers already use, or the View menu's fullscreen toggle (O24's
  route, in the grouped menu FR-017 states) — the MarkdownViewer window SHALL
  enter fullscreen:
  the view fills the screen and the document currently displayed stays
  displayed. WHEN the user invokes either route a second time, the window SHALL
  return to its previous windowed state (its pre-fullscreen size and position
  restored).

  The floor, and why it is this one: O11 is four words — "also, feature: full
  screen" — so this requirement fixes the minimum that makes the feature real
  and stops there. One conventionally-known chord is that minimum: a feature
  that cannot be triggered is not a feature, the chord needs no new control to
  design or lay out (the words ask for the capability, not for new chrome), and
  the audience already knows it from browsers and media viewers. The same chord
  is also the exit, which matters because fullscreen covers window chrome: the
  return path SHALL be reachable with no title bar or window-chrome button
  visible, so chrome buttons are never the only exit route — they may exist as
  platform chrome, they are simply never required to leave fullscreen.

  **Esc exits fullscreen — O36 item 2, with the priority rule stated.**
  WHEN the user presses **Esc** while the window is fullscreen, the
  MarkdownViewer SHALL leave fullscreen and restore the windowed state —
  the reflex key that entered is matched by the reflex key that leaves,
  the browser/media-viewer habit this round is about. ONE priority rule,
  stated because two features now share the key: **Esc closes the find
  bar first, fullscreen second** — WHILE the find bar is open while
  fullscreen, Esc SHALL close the find bar and the window SHALL STAY
  fullscreen (first press); WHEN no find bar is open, Esc SHALL exit
  fullscreen (next press). In the windowed view nothing changes: Esc
  there still closes the find bar and nothing else (FR-012's binding,
  untouched). The exit is a frontend arm reaching the window through the
  same already-granted fullscreen permission the chord uses
  (`core:window:allow-set-fullscreen` in the two-entry capability floor)
  — no new message, no new capability — and with Esc in hand the return
  path needs no chrome whatsoever, which strengthens the floor paragraph
  above rather than replacing it.

  **The menu route — O24's new facet of this same O11 ask.** Fullscreen itself
  is O11's requirement exactly as it was: the chord above implements it and
  nothing about it changes. What O24 — "fullscreen / window toggle is
  missing." — adds is the *route* that never existed: a fullscreen/window
  toggle entry in the View menu, which SHALL toggle the same window state as
  the chord, in both directions, with the same document still displayed
  (FR-017 states the menu's structure; the entry lives in the menu's second
  group). The entry is a **shell-side window toggle**: the shell owns the
  window and calls its own fullscreen API directly, so **no message crosses
  for it** — this route adds no crossing and no capability (the two-entry
  capability floor this document records stands unchanged) — and the frontend
  chord's own route stays exactly as it is, untouched. The condition, the
  stability rules, the scope exclusions and the no-new-numbers bullet below
  bind both routes alike: a menu toggle reloads nothing and changes nothing
  displayed, just as the chord does.

  One question this route opens is **flagged for design, not decided here**:
  should the menu entry carry a **check mark** for "fullscreen is on", or act
  as a plain toggle without one? The shell can read the window's fullscreen
  state when it builds the menu, but the *chord* route changes that state
  without the menu being told, so a mark could go stale and make the menu lie
  about the window — a mark would have to be updated on every route's change,
  a plain action never can be wrong. Design decides mark-with-update versus
  plain action, states how any mark would stay true under both routes, and
  that decision is cited, not solved, here.

  - **The condition is the named case, not a restriction.** O11 names no
    precondition at all; "while a document is open" is the case that must work
    and the case the oracle exercises. Fullscreen is a window state, so the
    same trigger behaves the same in the empty view — no separate requirement
    is invented either way.
  - **Window state only.** The same window, the same document, shown
    edge-to-edge. Not required and deliberately absent: presentation or
    theater modes, kiosk or exit-lock behavior (an exit that is disabled or
    hidden — the chord above always exits), auto-fullscreen at launch, and any
    change to *what* is displayed.
  - **The document stays rendered.** Toggling SHALL NOT reload the file,
    re-open it, or replace the rendered document: the same rendered document
    is shown at the new size. FR-014 already states this stability rule for a
    surface change ("the current document stays displayed — no reload and no
    file re-open") and its oracle exercises it across a skin switch (AC-019);
    the same rule binds here, and FR-016's own oracle re-checks it on the
    toggle.
  - **Skins — FR-014 untouched; the window state still not remembered.** The
    selected skin applies in fullscreen and a skin switch works there
    exactly as in the windowed view. What is remembered is FR-025's set —
    skin, zoom, layout (and, since O36's widening, the recent list and the
    reading position) — and what is not is the window state: a fresh launch
    starts **windowed**, with the remembered skin applied (fullscreen is a
    transient window state, not a view setting — FR-025's fence, below).
    This replaces the sentence this bullet used to carry ("neither the skin
    choice nor the window state is remembered across launches (SW-007's
    no-persisted-state rule stands)"): O21 narrowed that rule for the skin
    choice and left it true for the window state.
  - **Search — FR-012 unaffected.** The find bar works the same in fullscreen;
    the toggle changes no document text, so search results are unaffected.
  - **No new numbers.** Fullscreen introduces no new time or size budget: it
    happens in an already-running window (NFR-PERF-003 does not bind — nothing
    launches), a toggle opens and refreshes no document (NFR-PERF-001 and
    NFR-PERF-002's triggers are not re-armed), and with the feature present
    the stated envelopes SHALL still hold as stated.
  - Source: O11 — "also, feature: full screen"; the menu route — O24 —
    "fullscreen / window toggle is missing." (a second route into this same
    requirement, not a duplicate of it); the Esc exit and its find-bar-first
    priority — O36 (item 2 of the pick).
  - Oracle: with a document displayed in the windowed viewer, invoke the
    chord — the view fills the screen with that document still displayed (no
    reload, no re-open) and the skin selected beforehand still applied;
    while fullscreen, select a different skin — the surface switches as
    AC-019 requires — and open the find bar and locate a planted term —
    search works as in the windowed view (FR-012 unchanged); invoke the chord
    again — the previous windowed size and position are restored with the
    document still displayed; repeat the enter→exit cycle at least twice, the
    document staying displayed throughout, and perform the exit with the
    chord alone (no title-bar or window-chrome button used or needed); then
    the same cycle on the menu route — open the View menu, choose the
    fullscreen toggle, the view fills the screen with the document still
    displayed and nothing reloaded, and choosing the toggle again (or
    pressing the chord) returns to windowed — with alternating chord and menu
    across the cycle driving one and the same toggle. Then the Esc legs
    (owner-run, live keys): with the window fullscreen and NO find bar open,
    press **Esc** — the window returns to windowed with the previous size and
    position restored; open the find bar while fullscreen and press Esc once —
    the find bar closes and the window STAYS fullscreen; press Esc a second
    time — now the window exits fullscreen (the priority rule, observed);
    and windowed with the find bar open, Esc closes only the find bar
    (FR-012 unchanged).
    NFR-PERF-001 and NFR-PERF-002 run unchanged with the feature present (no
    new numbers introduced).

- **FR-017 (View-menu structure and skin selection).** The application's menu
  bar SHALL carry a **View** submenu alongside File, grouped per O23 — "in
  the view menu, we need another subelement. dark bright and system in one.
  the rest in another submenu." — into **two submenus**: a *skin* submenu
  listing exactly the three skins of FR-014 — dark, bright, system (and
  exactly those three) — and a second submenu carrying **the rest**: FR-024's
  three layout entries (Infinite, DIN A4 Portrait, DIN A4 Landscape — O26's
  mode set, one entry per mode of FR-019), FR-016's fullscreen toggle, and
  FR-018's three zoom entries (Zoom In, Zoom Out, Reset), and — since O36
  — the Fit Width toggle (FR-035). That is the View menu's own
  enumeration — skins ×3, Infinite, DIN A4 Portrait, DIN A4 Landscape, the
  fullscreen toggle, zoom in / zoom out / reset, Fit Width — while the
  bar's COMPLETE set of menu-driven items (File's and Edit's entries
  included) is stated old → new in the widening paragraph below; this
  grouping replaces both
  the flat menu as built (the five check items T-037 put in one row) and this
  document's own earlier text — "FR-024's two layout entries join the same
  submenu" — which the owner's word supersedes (and O26 then widened the
  layout pair to FR-019's three modes): the skins now live alone in
  their subelement, the rest in another.

  **The bar's set widens under O36 — old → new, quoted (items 5 and 22,
  with the rest of the pick's menu entries).** *Old (this text until
  O36):* "That is the full enumeration of what the View menu SHALL reach
  — skins ×3, Infinite, DIN A4 Portrait, DIN A4 Landscape, the fullscreen
  toggle, zoom in / zoom out / reset — the complete set of menu-driven
  items this document requires." *New (from here on):* the menu bar
  carries **File, Edit, View, Help**, and the complete set of
  menu-driven items this document requires is:
  - **File** — Open… (Ctrl+O), Print… (Ctrl+P), Reload (Ctrl+R) — the
    three entries that already exist — plus **Back — Alt+←** (FR-031),
    **Close — Ctrl+W** (FR-032), **Properties** (FR-033), and the
    **recent-files list**
    (FR-030, its entries growing from the store);
  - **Edit** — **Find** (Ctrl+F), **Select All**, **Copy**: the Edit
    home items 5 and 22 ask for, beside which the standard bar keeps
    them in every common viewer;
  - **View** — the skin submenu exactly as grouped above, and in the
    second submenu: Infinite, DIN A4 Portrait, DIN A4 Landscape, the
    fullscreen toggle, zoom in / zoom out / reset, and — new here — the
    **Fit Width** toggle (FR-035's required route; O26's window-width
    stays the default, so this entry toggles an additional option);
  - **Help** — About (FR-026) and **Keyboard Shortcuts** (FR-034).
  Items 5 and 22 are the widening this paragraph exists for: Find gains
  its menu entry (a chord-only feature is undiscoverable to
  non-keyboard users — the review's reason, adopted here), and Select
  All / Copy gain their Edit-menu home, mouse-reachable beside it. Each
  entry's route to the view is cited, not solved: the Find entry's shell
  click must ask the page to open the find bar, which can only ride the
  existing `render` envelope (a `view.find`-style field — an ENVELOPE
  widening carrying the contract's mirrors and round-trip with it,
  explicitly **not an eighth message and not a capability**), and Select
  All / Copy ride that same envelope-widening class (the shell cannot
  act on the page's own selection any other way; the copy half then
  returns through the clipboard message that already exists). Design
  picks and states its choice — no eval, no silent reuse of another
  message, no message added. The chords themselves (Ctrl+F, Ctrl+C,
  Ctrl+A) stay frontend and unchanged.

  WHEN the user chooses one of the three skins (with the
  mouse, from its submenu, the way menu items are used), the MarkdownViewer SHALL apply that
  skin exactly as FR-014 defines it — the appearance switches immediately,
  the current document stays displayed, system keeps following the operating
  system's preference — and SHALL mark the chosen item in the menu as the
  current selection, so the View menu always reads true about which skin is
  active. Per O13's "go into a menu", the header's three-button skin row
  (`#mv-skins`: Dark / Bright / System, as it sits in `frontend/index.html`)
  is **moved** into that menu: the row leaves the header, and the menu becomes
  the selector of record. FR-014 itself is otherwise unchanged — its text and
  its oracle speak of "selecting" a skin without naming any control, so
  nothing there needed re-pointing — and its launch rule holds for the menu
  route unchanged: a launch with no stored selection starts in **system**.
  Its relaunch rule changed with O21: a relaunch restores the remembered
  selection (FR-025), so this text's earlier wording — "both of its session
  rules hold … a relaunch still starts in system (the choice is not
  remembered)" — no longer holds; the mark is rebuilt from the remembered
  value at launch (FR-025).

  **Where fullscreen and zoom sit — this document's judgment, stated.** O23
  names the two groups and lists only the skins inside the first; the owner
  raised fullscreen and zoom separately, as features, not as menu
  placements. "The rest" reads as everything outside the skins, so this
  requirement puts FR-016's fullscreen toggle and FR-018's three zoom
  entries **in the second submenu, beside the layout entries** — one
  non-skin group, exactly what "the rest in another submenu" asks for. What
  requirements fixes here is only which items the View menu reaches and
  which group each belongs to; the finer arrangement inside that submenu —
  order, separators, or a nested zoom group — is design's detail to draw.

  **The grouping is structure, not mechanism (O23).** Re-bucketing the menu
  claims **no new way of reaching the view**: both paths that carry the
  existing items already exist and carry them unchanged into the grouped
  menu — the skins travel the platform channel FR-017 records, layout travels
  the path FR-024 records (the view field the render message already carries,
  DS-020's choice, shipped with T-037's layout entries), and the fullscreen
  toggle is shell-side window state that needs no message at all (FR-016).
  The one reach question the grouping's new item opens is zoom's — cited in
  FR-018, not solved here.

  Mechanism — cited, not solved: the menu lives in the shell while the skins
  live in the webview's CSS, so how a menu selection reaches the view is one
  design decision inside architecture's closed set of **seven crossing
  messages** (four until AR-1's grant at T-039, which added the field-less
  `OpenDialog` as the fifth; five until AR-3's grant at T-079, which added
  the field-less `back` and `close_document` as the sixth and seventh) —
  no crossing beyond that set — and ONE
  mechanism decision can serve every menu-driven feature of this family:
  these View selections, and the print
  and reload entries (FR-020, FR-021 — required since O22's visibility
  demand, where this text once read "if design adds them"). The layout
  entries of FR-024 join this same menu, but their selection must REACH the
  page, and the skins' platform channel cannot carry it — FR-024 states
  that crossing question separately, cited there. A menu
  item grows no capability: the two-entry capability floor stands, and no new
  capability enters without a design round. Keyboard note, from the
  measured platform finding (T-023): native menu accelerators do not
  dispatch while the page holds focus, so keyboard shortcuts for a menu
  feature must ride the frontend-chord class instead — the same class as
  find (Ctrl+F) and fullscreen (F11) — never a menu accelerator. Mouse is
  the menu's route, with T-023's disclosure kept honest: that round
  evidenced the menu bar rendering and the popup opening on click, but
  its single item-click attempt was confounded by an external actor
  interfering, so an item's activation dispatching was never cleanly
  observed there — AC-022's owner-run step verifies that leg end-to-end,
  and no requirement here rests on the unobserved dispatch.

  **Menu labels show their shortcuts (O22's visibility demand).** WHERE the
  menu gives an entry to a feature that has a keyboard route, that entry's
  label SHALL display the route as **text** — File → Open… — Ctrl+O,
  File → Print — Ctrl+P, File → Reload — Ctrl+R — and the same rule covers
  any later entry whose feature has a chord (the three zoom entries under
  FR-018, required since O25). The text is a label, never an accelerator: T-023's
  measured finding stands (native menu accelerators do not dispatch while
  the page holds focus), so the label *informs* and the frontend chord
  *acts* — visibility means the reader can see the shortcut, not that the
  menu entry handles the key. Judged for this round, and stated as a
  judgment: O22's demand can only be met where an entry exists to carry the
  text, so FR-020's File → Print and FR-021's File → Reload entries are
  required from here on (FR-020 and FR-021 previously left them
  optional), and the three zoom entries are required from here on as well —
  O25 exercises the option this text once left open, and FR-018 states it.
  The chords'
  live firing is not this document's subject: bug T-033 owns the existing
  print/reload chords' aliveness (implementation); requirements fixes only
  the need those chords and labels serve.

  **Mnemonics — Alt+letter reaches the bar (O36 item 4).** Every
  top-level menu label SHALL carry the platform mnemonic marker so the
  Alt+letter convention binds: File → **Alt+F**, View → **Alt+V**, Help
  → **Alt+H** — the three the pick names — and Edit → **Alt+E** once the
  Edit home above lands, the rule applying to every top-level label
  alike. What requirements fixes is the CONSTRUCTION: the labels are
  built with their mnemonic markers (`&F`, `&V`, `&H`, `&E`) so the menu
  library has something to bind to — this closes the verified gap that
  our construction today carries the plain literals "File", "View",
  "Help" with no `&` anywhere. Whether the underline then SHOWS and
  whether Alt+letter reacts while the page holds focus are NATIVE
  menu-behavior facts no source read can settle, so the oracle splits
  honestly: the headless leg asserts the `&` markers are present in the
  construction (the gap that is verifiable from source), and the
  owner-run leg performs Alt+F / Alt+V / Alt+H live and RECORDS what the
  platform does — the construction requirement binds either way, and
  what the native half does is the probe's datum, written down, never
  assumed. (Where the menu library passes markers through as visible
  underlines, they show; where it does not, the markers still bind —
  that half is the same probe's answer.)

  This label rule is the menu's own visibility surface; the chord list
  in full lives one door along, in Help → **Keyboard Shortcuts**
  (FR-034 — this rule's companion, carrying every keyboard route this
  document requires, including the ones no label can hold).

  - Source: O13 — "this dark, bright systme, shoudl go into a menu: View -
    Dark and so on"; the grouping — O23 — "in the view menu, we need another
    subelement. dark bright and system in one. the rest in another submenu.";
    the bar's widened set, the Edit home and the mnemonics — O36 (items 4, 5
    and 22 of the pick).
  - Oracle: open the View menu — it opens onto the two submenus this
    requirement groups: the skin submenu lists exactly dark, bright and
    system with the active skin marked (and exactly those three), and the
    second submenu carries the rest — Infinite, DIN A4 Portrait and DIN A4
    Landscape with the current mode marked (FR-024), the fullscreen toggle
    (FR-016), Zoom In, Zoom Out and Reset (FR-018), and Fit Width (FR-035); choose **bright** — the surface switches to
    the bright skin's colors while the document stays displayed (the
    observed-color method AC-019 uses) and the menu's mark now reads bright;
    flip the OS preference and choose **system** — the surface follows the
    OS again; choose **dark**, quit, relaunch — the application starts in
    **dark** with the View mark on dark (remembered, per FR-025; a launch
    with no stored selection starts in **system**); the window header shows
    no skin button row; the selection is made by clicking the menu item (owner-run
    step, last stage). Then the O36 legs: the bar carries exactly File,
    Edit, View, Help; the View menu's second submenu additionally lists the
    Fit Width entry (FR-035's route — its behavior is that requirement's
    oracle); the Edit menu opens listing Find, Select All and Copy, and
    clicking Find opens the find bar with FR-012's four elements live
    (owner-run — the shell-click-to-page reach being FR-017's cited
    envelope question, observed end-to-end); clicking Select All selects
    the document's text and Copy puts the selection on the clipboard
    (owner-run); and the mnemonic legs — headless: the menu-building source
    carries the `&` markers on all four top-level labels (`&F` `&E` `&V`
    `&H`, no plain-literal-only top level left); owner-run (the Alt probe,
    recorded as the probe's datum): press Alt+F, Alt+V, Alt+H (and Alt+E)
    with the page focused and write down exactly what the platform does —
    menu focus, underline, or nothing — while the construction leg above
    has already passed either way.

- **FR-018 (zoom the rendered content).** WHEN the user invokes the zoom
  controls — the browser-typical chords **Ctrl++** (zoom in), **Ctrl+-**
  (zoom out) and **Ctrl+0** (reset), frontend keydown chords of the same
  proven class as find and fullscreen, per O18's shortcut directive, or the
  View menu's **Zoom In / Zoom Out / Reset** entries (O25's route, in
  FR-017's grouped menu) — the MarkdownViewer SHALL scale the rendered
  document content within a bounded
  range, and SHALL restore the exact default rendering on reset. The floor,
  and each decision in it:
  - **Scope: the content, not the chrome.** Zoom scales the rendered
    document — headings, text, tables, diagrams and formulas as displayed —
    while the window chrome and the application menu stay at their own size.
  - **Ctrl+wheel zooms through this one system — the dual-zoom hazard
    resolved (O36 item 7).** WHEN the user rolls the mouse wheel over the
    document with Ctrl (Cmd) held, the MarkdownViewer SHALL zoom the
    rendered content through FR-018's own steps — one notch is one zoom
    step inside the same bounded range, with the same clamp and the same
    exact reset — so the mouse reflex and the key chords drive ONE scale.
    THE RULING, stated because the review named a second candidate:
    **there is exactly one zoom system in this product — this one, the
    page-side scale — and a webview-native zoom control SHALL NOT act on
    the document beside it.** The hazard concretely: a WebView2-class
    webview may carry its own Ctrl+wheel zoom (addressed nowhere in our
    source), and a second, independent scale would break the clamp, the
    exact reset and the remembered level all at once — that is why this
    requirement rules rather than lists options. Mechanism — cited, not
    solved: the wheel listener is page-side and crosses nothing (frontend
    `wheel` handling stepping the same value the chords step — no
    message, no capability), and neutralizing any native control the
    platform exposes is a platform-side setting the shell may hold —
    design VERIFIES the surface in the local registry and quotes it, the
    way FR-022's navigation-handler note does; IF a platform exposes no
    way to disable its native control, design states that fact with its
    quote and still lands wheel input on FR-018's steps — the observable
    below is the same either way, never two live scales. The one
    observable that proves the ruling: after any wheel activity, Ctrl+0 /
    Reset restores EXACTLY the default rendering — an exact single-value
    reset cannot follow if a second zoom system had also acted.
  - **The scale reads out — page-side only (O36 item 19).** The
    MarkdownViewer SHALL display the current zoom level as a percentage
    on the page's own surface, updating with every zoom change (chord,
    wheel or menu alike) and reading exactly 100 % after Reset. The route
    is ruling, not detail: the readout lives PAGE-SIDE — webview chrome
    or a transient indicator inside the page — and SHALL NOT appear in
    the shell's menu or any other shell-side display, because the scale
    never crosses out of the page: a shell-side copy of the scale would
    cost a webview→shell report beyond the closed seven (the standing
    no-scale-crosses ruling — DS-022 — is honored by this item, not
    reopened by it). What the readout looks like and where in the page it
    sits is design's — an always-visible field or a change-timeout
    indicator both satisfy the floor, as long as the percentage is
    readable when the reader looks for it.
  - **Bounded, and the bound clamps.** Design picks the range's numbers
    (this requirement fixes no new scale figures). Attempts beyond the range
    **clamp**: pressing zoom-in at the maximum, or zoom-out at the minimum,
    simply keeps the current scale — no error, no wrap-around, no growth
    past the bound.
  - **Exact reset.** Ctrl+0 restores precisely the default rendering — the
    same scale and layout as before the first zoom step, not merely
    something close to it.
  - **Remembered — the no-persist reading is reversed by O21.** The zoom
    level is a view setting, so it is remembered across relaunch (FR-025):
    a relaunch restores the last zoom level, and a launch with nothing
    stored (a first run, or an empty store) starts at the default scale.
    This bullet used to read "session-only, per the no-persist precedent" —
    the O8-era reading FR-014's skin choice shared — until O21 asked the
    view settings to be remembered; SW-007's no-persisted-state decision is
    narrowed exactly as FR-014 states (these values persist, nothing else).
    The judgment that zoom counts as a "view setting" is stated once, in
    FR-025. The menu route changes nothing here: there is one zoom value
    whatever sets it, so a zoom set from View → Zoom In persists across
    relaunch exactly as a chord-set one (FR-025) — the menu writes that
    same single value, and nothing separate is stored for the route.
  - **Trigger placement — both routes required.** The three chords are
    required, and since O25 so are the three View-menu entries — Zoom In,
    Zoom Out, Reset (FR-017's grouped menu). O25 — "also, where is the
    zoom?" — exercises an option this text once held open ("Design may also
    offer zoom in the View menu, riding FR-017's single menu mechanism
    decision") and supersedes design's recorded decline of exactly that
    entry: W14's "No zoom menu entry" with its DS-017-grounded reason,
    re-recorded after the O20–O22 round as "declined — reason updated,
    verdict unchanged" — the same override pattern O20's owner word applied
    to W15's declined View entry: the owner's requirement decides what
    design is free to decline. The supersession carries a flag for design,
    cited not solved: the decline's reason was that a menu-driven zoom needs
    a shell→view signal the surfaces lack ("the theme surface carries a
    color scheme, not a scale"; "DS-020's view field carries only what the
    shell owns (`layout`), while zoom's steps happen page-side") — and
    DS-020's view-carrying render has since **shipped** (T-037 built the
    layout entries on it), so that "shell-owned, no channel" basis must be
    **re-examined rather than inherited**: extending the view field to carry
    zoom is the established
    candidate below, and whether the decline's reason still holds against it is
    design's judgment to make, not this document's.

    Mechanism — cited, not solved (how a menu click reaches the page):
    **(a) the established candidate — extending DS-020's view settings**: the
    view field the render message already carries (`ViewSettings`, today
    holding the layout mode) is extended to carry the zoom level as well, so
    a menu selection rides the same message shape T-037 already proved, with
    the contract's mirrors and round-trip samples moving again; **(b)** an
    architecture amendment — a further message (an eighth since AR-3's
    grant at T-079, which added the sixth and seventh; AR-1's grant at
    T-039 added the fifth), architecture's call and not design's;
    **(c)** the plugin Channel class — shell→webview delivery of app data
    outside the closed event channel, the class DS-014 already rejected (the
    same as T-003's rejected relay). Never a hack: no eval, no script
    tricks, no silent reuse of another message. Design picks and states its
    choice. Also design's to judge: whether the zoom entries carry marks at
    all — zoom has many steps, so a check item per step does not fit and
    plain actions (or one Zoom submenu of actions) is the likely shape — and
    any mark would have to follow chord-driven changes too, the same
    desync question FR-016 flags for the fullscreen entry.

    The chords stay the keyboard route: because native menu accelerators do
    not dispatch while the page holds focus (T-023's measured finding),
    no zoom shortcut may depend on one, and the frontend chord remains the
    keyboard route. These chords are in-page key handling: no message
    crosses and no capability is touched — the seven-message set (four
    until AR-1's grant, T-039; five until AR-3's, T-079) and the two-entry capability floor stay as they
    are, and whether the menu route's reach rides a shape change inside that
    set is exactly the question (a)–(c) put to design.
  - Source: O14 — "feature: zoom in and out for the markdown"; the chords
    come from O18's directive — "use typical shortcuts like in a web
    browser."; the menu entries — O25 — "also, where is the zoom?"; the
    Ctrl+wheel route with its one-system ruling, and the page-side scale
    readout — O36 (items 7 and 19 of the pick).
  - Oracle: with a document at default scale, press Ctrl++ — the content
    measurably scales up, and a second press yields a second, larger
    measured scale; press Ctrl+- — the scale steps back down; press Ctrl+0 —
    the rendering returns exactly to the pre-zoom default (the same computed
    scale and layout as before the first zoom-in); press zoom-in repeatedly
    at the maximum — the scale stays at the maximum, clamped, with no error
    and no visual jump; then the menu route — choose View → Zoom In and the
    content scales up by the same measured step the chord produces (the two
    routes drive one behavior), choose Zoom Out and the scale steps back
    down, choose Reset and the rendering returns exactly to the pre-zoom
    default as Ctrl+0 does, and the clamp holds on the menu route too —
    Zoom In at the maximum changes nothing, no error, no wrap; quit and
    relaunch — the last zoom level is back whether it was set by chord or by
    menu (remembered per FR-025), while a launch with no stored zoom starts
    at the default scale. Owner-run step, last stage: perform the three
    chords and the three menu entries in the
    live application and read the scale before, between and after. Then
    the two O36 legs (owner-run — wheel behavior is live webview
    behavior, the probe decides): **Ctrl+wheel up over the document** —
    the content scales in this requirement's steps (measured like the
    chord's), the clamp holds at the top, and **Ctrl+0 after wheel
    activity restores EXACTLY the pre-wheel default** — the one-system
    proof; rolling the wheel WITHOUT Ctrl scrolls the document and does
    not zoom it (wheel alone is not a zoom gesture); and **the readout**
    — the percentage updates with each chord, wheel notch and menu choice
    alike, reads 100 % after Reset, and is observed page-side while no
    scale value appears anywhere in the menu labels or shell chrome
    (headless: no zoom figure in the menu construction).

- **FR-019 (layout modes: infinite or DIN A4 sheets, portrait and
  landscape — the A4 modes paginate for real).** The MarkdownViewer SHALL
  offer three layout modes for the rendered document, switchable at runtime:
  - **Infinite — the default; the document width follows the window.** In
    the default mode the document flows continuously with no sheet
    boundary, no fixed-width column and no segmentation wrapper around the
    content: **the document's width follows the window** — O26's rule,
    quoted: "infinite uses the size of the window." This replaces the
    fixed column the base style carries today: the committed base
    `#mv-document` rule in `frontend/index.html` caps the container at
    `max-width: 60rem` (read and verified for this round) — that cap is
    exactly what this rule supersedes. The default rendering therefore
    CHANGES by the owner's word wherever the window's content area is
    wider than that cap; narrower windows look as they did. Content
    blocks, their order and their styling stay as the application renders
    them, and the scroll stays continuous — and the absence of any
    A4-only element or width in the default view still holds. What
    "identical" compares restates along with this rule — the oracle flip,
    stated next.
  - **Zero-regression basis — restated by O26 (the oracle flip).** Until
    O26 the sentence above was the zero-regression statement itself, with
    "identical" compared against the fixture's pre-feature render.
    Because O26 changes the default on purpose, the comparison basis
    restates, old → new:
    - *old (this text until O26):* "identical" = the default-mode
      rendering of the existing fixture against the rendering that same
      fixture produced **before this feature existed** — content, order,
      styling and continuous scroll alike, the base rule's fixed column
      preserved;
    - *new (from here on):* "identical" = the default-mode rendering of
      the existing fixture against **the new window-width default going
      forward** — content, order, styling and continuous scroll alike,
      width following the window — plus the absence of any A4-only
      element or width in the default view. The pre-O26 fixed-column
      render is no longer the reference; it is what the owner's rule
      replaces. From the first build that ships the window-width default,
      THAT render is the baseline later features must not move.
  - **DIN A4 sheets that paginate for real — portrait and landscape, both
    selectable (O29 rewrites this bullet; the band-era text it replaces is
    quoted inside it).** WHEN the user switches to an A4 mode, the document
    SHALL be laid out as real DIN A4 sheets (210 × 297 mm) in the
    orientation that mode names, and the document SHALL **paginate for
    real**: content is split across those sheets — a page's rendered
    content ENDS at the sheet's bottom edge and the remainder RESUMES at
    the top of the next sheet — instead of flowing continuously under
    painted separator bands. That is the owner's rule, selected verbatim
    as O29 ("True pagination (big feature)"), and its reference is
    examined headless: the `Mathematik2` project's `leistungsnachweis1_uebung1.html`,
    a generator-built worksheet whose output carries TWO real `.page` divs
    (595.28 pt × 841.89 pt — A4 at the PostScript point, white sheets on
    gray, `box-shadow` gaps), the generator splitting the content per page
    at build time (its README: `build_test.py` "assembles both sheets from
    the sources"). One difference, named so it lands in design's lap
    rather than as a surprise: the reference paginates a known,
    pre-paginated document at build time, while MarkdownViewer SHALL
    paginate an arbitrary document the user opens, at runtime, after it is
    rendered — exactly what the mechanism space below puts to design.
    **The purpose — the owner's goal line, cited like every other verbatim
    (O30):** "the goal is, when it is dina4, that i can properly print
    it!" — DIN A4 mode exists IN ORDER TO PRINT PROPERLY, so the mode
    SHALL be **print-faithful**: the sheets shown on screen ARE the sheets
    that print — the page ends the reader sees on screen are the page ends
    that come out on paper: same breaks, same sheet count, content never
    crossing a page end there either. The reference is itself a printable
    artifact — its README presents "two fillable, printable HTML
    documents" with a print path for the two pages — and that is the
    standard this mode is held to. Fragmentation that is faithful on
    screen but not on paper satisfies none of it: the guarantee's oracle
    is AC-034's print leg, and FR-020 carries the print-side statement.
    Geometry per orientation, unchanged from O15/O26 and still measured at
    default zoom:
    - **DIN A4 portrait:** sheet **width 210 mm** at default zoom (O15's
      "DINA4" made measurable);
    - **DIN A4 landscape:** sheet **width 297 mm** at default zoom (O26's
      "landscape" made measurable) — the same vertical sheet stack, the
      sheet geometry swapped;
    and in either orientation every part of the content SHALL remain
    reachable: scrolling reaches the document's end, every sheet carries
    its share of the content, and nothing is clipped or hidden.
    **The core observable, now a requirement in its own right: content
    SHALL NEVER CROSS A PAGE END.** No rendered line of text, code, table,
    diagram or formula may overlap a sheet's bottom edge or the gap below
    it; where something does not fit on the current sheet it starts on the
    next one. An element taller than a whole sheet is design's stated
    handling question — cited, never silently clipped, because "nothing is
    clipped" is the floor this rule keeps.
    **Empty tail:** the sheets displayed SHALL be exactly the sheets the
    content needs — every sheet carries content, so a trailing *empty*
    sheet is a failure, while a partially filled last sheet is the
    expected tail. Page count follows content, window size and zoom; it is
    deliberately not pinned to a number here.
    **What O29 supersedes, quoted old → new.** *Old (this bullet until
    O29):* "the document SHALL be laid out as **visibly separated sheets**
    … **separator bands** one portrait sheet height apart — **band pitch
    297 mm**" (landscape: band pitch **210 mm**), with "the document
    **flows across the sheets**, scrolling reaches the end, and nothing is
    clipped or hidden at a sheet edge" — continuous flow under painted
    bands, where "separation" was a background gradient on the container.
    *New (from here on):* real sheets with real breaks per the rule above —
    the separator IS the page boundary, and the band-pitch figures leave
    with the bands (the widths stay; a pitch has no referent once content
    ends at the page end).
    **The bands' fate — interim, stated plainly.** T-049's strengthened
    separator CSS (the 10 px edge band with a 2 px `--mv-muted` rule,
    measured 6.11:1 bright / 6.15:1 dark, shipped in `frontend/index.html`)
    and T-050's strike-through fix (in flight) remain the A4 presentation
    UNTIL pagination ships: they stand for the current build, their gate
    pins stay green, and nothing here asks anyone to revert them early.
    When true pagination lands this bullet supersedes them — and the
    source pins that assert the band-era truths (`a4_page_edge_pin`'s
    "one `background-image`, no box property, no sheet wrapper in the
    markup") must be **re-derived to the new truth in the same motion**,
    never left behind asserting a mechanism this requirement no longer
    describes (implementation's round; the re-derivation is cited here,
    not performed).
  - **Page position and go-to-page — A4 modes only (O36 item 9).** WHILE
    an A4 mode is active, the MarkdownViewer SHALL show a **page-position
    readout** — the current sheet n over the total sheets m — and SHALL
    accept a **go-to-page** entry: WHEN the user enters a sheet number
    within 1…m, the view SHALL move so that sheet's content is displayed
    and the readout SHALL read that number (an entry outside 1…m does
    nothing harmful — clamped or visibly refused, design's pick, never a
    crash and never a blank view). Definitions pinned for testability:
    **m** is the sheet count this requirement's empty-tail rule produces
    (content-derived, never pinned to a number); **n** is the sheet the
    viewport's leading edge sits on — so scrolling onto a new sheet moves
    n, and the readout follows the reading position instead of lagging
    behind it. Infinite mode gains NOTHING here: it has no pages by
    design, so neither the readout nor the go-to control appears there —
    the absence is part of the requirement (the habit gap the review
    found is A4-only), and infinite's zero-regression leg keeps
    excluding page furniture. Frontend-only: the paginator already
    computes the sheets, so the display and the jump cross nothing — no
    message, no capability; the control's placement and input shape are
    design's. One interplay named for design, not solved: FR-028's
    navigation keys step through content in these modes — PageDown
    advances the reading position — so keeping n true while keys, scroll
    and go-to all move the view is design's coherence question; this
    requirement pins only the observable (readout true to the position;
    go-to lands on the named sheet).
  - **Runtime switch: no loss, position kept.** Switching modes at any time
    — between any two of the three, an orientation change included — SHALL
    keep the same document fully rendered in every mode and SHALL keep
    the reader's place: the content region at the top of the view is the
    anchor across each switch (a switch never jumps to an unrelated part of
    the document), no content is lost or duplicated, and a round trip —
    infinite → A4 portrait → A4 landscape → infinite — leaves the view on
    the same content region it left, modulo the geometry change: nothing
    corrupted, nothing dropped. Under O29 one clause joins this: page
    breaks are **re-derived** at each switch, never remembered — the same
    content is re-split for the mode it lands in, so "no content lost or
    duplicated" covers the split itself as well as the framing.
  - **Zoom × mode.** The two controls compose and never reset each other:
    mode decides how content is framed (flow or sheets), zoom decides the
    scale of whatever is framed. The 210 mm and 297 mm sheet widths are
    defined at default zoom; at any other zoom the sheets keep their A4
    proportions and scale with it. Since O29 that scales the PAGINATION
    too: at every zoom level the page breaks are derived for the scaled
    geometry, so "content never crosses a page end" holds at a non-default
    zoom exactly as at default (whether zooming re-splits live or on
    settle is design's mechanism; the observable is the stated one).
    Switching mode leaves the zoom level alone; switching zoom leaves the
    mode alone.
  - **Remembered — reversed by O21 (the mode is a layout setting).** The
    mode is remembered across relaunch (FR-025): a relaunch restores the
    mode last selected, and a launch with nothing stored starts in
    **infinite**, the default. This replaces the clause this bullet used to
    carry ("session-only … every launch starts in infinite"), the no-persist
    reading FR-017 and FR-018 once shared; O21's words — "the settings for
    view and layout" — name layout explicitly, so nothing here is left to
    judge.

  **The guarantees O29 leaves standing — requirements decides these;
  design derives the mechanisms.** True pagination needs structure, and
  structure touches five things this document already promises plus one
  question it has never had to answer. Each is judged here as **holds**,
  **re-derived** or **replaced**, with the reasoning stated; the
  mechanisms remain design's:
  - **One DOM copy — HOLDS, absolute.** The viewer holds exactly ONE copy
    of the open document in the page: system.md's mandate is "keep a
    single DOM copy of the document", design's is "the presented DOM is
    byte-for-byte the infinite-mode DOM (one copy, replace-never-merge
    untouched)", and NFR-MEM-001's defense prices the alternative — "a
    second DOM copy alone adds ≈ 1.15 GB (→ ≈ 2.6 GB)". O29 changes how
    content is FRAMED, never how many copies exist: page containers may
    structure THE copy (the wrapper prohibition is released below), but
    no duplicate may appear — no paginated clone beside a continuous one,
    no second payload for a second mode (W15 step 1's rejection of
    mdcore-side sheets stands on exactly this ground), and FR-002's
    replace-never-merge swap is untouched.
  - **`content-visibility` culling — RE-DERIVED; the outcome HOLDS.**
    What is guaranteed is the behavior, not the property name: off-screen
    content must not be laid out and painted at full cost — that is what
    keeps the 10 MB fixture inside NFR-MEM-001 and responsive — and the
    mandate itself allows the spelling to move: system.md's wording is
    "use `content-visibility` (or equivalent) for off-screen subtrees".
    What does NOT carry over verbatim is W15's "**content-visibility
    untouched**": page containers change the containment structure, so
    where culling sits (per page, per block, per subtree) is design's
    re-derivation. The failure mode that fails the requirement is plain:
    NO culling — NFR-MEM-001's measurement shows it.
  - **The find/highlight coordinate machinery — RE-DERIVED; the behavior
    HOLDS.** FR-012's four elements are framing-independent: matches are
    computed over the document's TEXT, so the match set and count are
    identical in every mode (AC-034 checks exactly that against infinite),
    and FR-023's highlight rides the same nodes as pure presentation.
    What is re-derived is the COORDINATE basis: today the overlay draws
    live viewport rectangles (`range.getClientRects()`), redraws once per
    frame while scrolling, and falls back to a block's flow position when
    an off-screen `content-visibility` subtree has no rectangle yet —
    inside pagination, a match's page may not have been measured or laid
    out when the match is needed, and a mode switch reflows the column
    under the anchor rule. Design derives per-page indication and
    scroll-into-view from that reality; requirements pins the observable:
    next/previous still lands on the match with the indication on it, in
    any mode, and a reflow never leaves a stale indication over moved
    content.
  - **NFR-MEM-001's envelope — HOLDS as written; re-measured, never
    adjusted.** 1,600 MiB process-tree peak over the pinned 10 MB
    fixture, continued responsiveness and a clean exit — the number does
    not move this round. With pagination ON it SHALL be re-measured and
    SHALL come back within the bound; the defense's evidence line
    ("single-DOM copy intact; `content-visibility: auto` present") is
    re-verified under the new structure — evidence re-derived, the number
    not. If the mechanism itself breaches, NFR-MEM-001's own printed rule
    applies: a breach escalates to requirements, never a silent adjust.
  - **The single-fragment render pipeline — HOLDS where it is observable,
    RE-DERIVED where it was structural.** (The pipeline as this document
    records it: one parse, one payload, one swap — "single-fragment" in
    the sense that the whole document arrives as ONE fragment to present;
    pagination multiplies the *layout* passes, never the payload.) Holds:
    one parse, one payload,
    one whole-document swap per open and per refresh (present replaces
    the DOM in one operation — replace-never-merge), paint-first (the
    first frame never waits on async blocks), no second file read,
    A-002's determinism. Re-derived: the "one layout pass" phrasing that
    supports NFR-PERF-001 — a paginating layout must MEASURE content
    against the sheet in order to break it, so a paginated mode is
    inherently measurement work. Requirements stops promising a single
    pass there and keeps the observable promise instead: the envelopes
    below, plus the swap and no-reread properties. Where that measurement
    runs — after `present()`, during layout, incrementally — is design's
    half of the mechanism space below.
  - **The performance question, framed honestly.** Paginating the pinned
    10 MB fixture — 11,245,106 source characters carrying 1,129 mermaid
    fences and 1,080 `$$` blocks — means measuring and breaking THOUSANDS
    of top-level blocks. What NFR-PERF-001 and NFR-PERF-002 permit is
    exactly their stated numbers and nothing more: with pagination ON —
    including a cold launch into a stored A4 mode, since FR-025 restores
    the mode and a launch can therefore START paginated — NFR-PERF-001
    (1 MB → first fully rendered frame ≤ 2.0 s) and NFR-PERF-002
    (100 KB → re-render ≤ 300 ms) SHALL be re-measured and SHALL come
    back unchanged, the clause every rendering-touching round writes
    (FR-023 set the precedent). What is NOT permitted: a new number
    invented in this round to make room — this round adds none, so the
    10 MB fixture's pagination pass gets no time budget of its own; it
    binds through NFR-MEM-001's responsiveness clause as written ("the
    window can be scrolled and closed normally", at ≤ 1,600 MiB), and if
    the thousands-of-blocks pass makes that fixture unacceptable to use,
    the honest outcome is the escalation NFR-MEM-001 and O4 already
    provide — measured, judged, and (if it must move) moved by an
    owner-facing requirements decision — never a pre-excused slowness.
    Written this way the clause is runnable rather than decorative: a
    failed re-measure fails the requirement instead of hiding inside it.

  **The constraint this override releases — recorded per the O20
  pattern.** True pagination needs structure, and the structure is exactly
  what the band design forbade. W15's decision carries the constraint
  verbatim: "CSS bands over the same nodes, **no wrapper elements, one
  DOM copy, `content-visibility` untouched**, the anchor re-scroll" — the
  three-way judgment block T-049 later quoted as "no wrapper / no DOM
  mutation / content-visibility untouched", with its construction rule
  "no box fences the content". O29 releases what true pagination must
  release: **"no wrapper elements" and "no DOM mutation" are hereby
  overridden for the A4 modes** — page containers (or a fragmentation
  mechanism that structures the document) are permitted, because content
  that actually ends at a page end is the owner's requirement and
  CSS-only cannot produce it (the impossibility is stated below, so this
  override cannot be read as optional). The override follows the
  precedent this document already set for W15 under O20: "O20's owner word
  overrides that decline (the owner's requirement decides what the design
  stage is free to pick from)" — the same pattern, the same design
  decision reopened by the owner's requirement. Two edges are drawn so
  the release cannot creep: (a) the released constraints are the BAND
  design's — the one-DOM-copy guarantee is not W15's to release and
  stands absolutely (above); (b) infinite mode is untouched — no
  pagination element and no page width enters the default view (the
  zero-regression leg below keeps excluding them there), so the override
  binds the A4 modes only, exactly as O29 scopes it: A4-only.

  **Mechanism — cited, not solved (design picks, with architecture where
  needed; never a hack).** Three routes exist; requirements states the
  space and the ceiling on each, and chooses none of them:
  - **(a) A pagination library — a paged.js-class tool.** Such libraries
    reflow an arbitrary document into real page boxes at runtime, the
    closest runtime analogue of the reference's build-time `.page`
    split. Three gates it must clear BEFORE it may be chosen, each a
    standing rule already: its license must be free/open and land on the
    gate's approved list — the sixteen-id list O9's rule produced — with
    any new dependency recorded in `deny.toml`, `system.md` and
    `tools/verify.mjs` in ONE motion and the gate still running counted
    zero; it must ship bundled and work OFFLINE (Q-003's decision —
    nothing is ever fetched, exactly like the mermaid, KaTeX and
    highlight.js assets); and it must be judged against the guarantees
    above, because a library that duplicates the content or swallows the
    DOM wholesale would spend the one-DOM-copy guarantee it may not have.
    Stated as the option; not chosen here.
  - **(b) A custom splitter.** Frontend code that, after `present()`,
    measures the rendered blocks and distributes them into page
    containers for the active A4 mode. This is the route design's own
    record judged once and declined *for the band design*: "JS chunking"
    was rejected because it re-runs whenever async blocks settle, adds a
    measurement pass to maintain, and "puts a wrapper element in the
    markup that AC-024's static leg has to keep excluding". O29 changes
    the premise rather than the reasons: the wrapper is now demanded, the
    static legs re-derive (AC-024/AC-034 below), and the settling and
    measurement problems become design's to solve — not a reason not to
    build. Cited, not chosen.
  - **(c) CSS-only — IMPOSSIBLE for true screen fragmentation, stated so
    design does not chase it.** CSS fragmentation rules (`break-*`,
    `@page`) apply to paged media — print and PDF output — while the
    on-screen view is one continuous layout the engine never breaks into
    sheets. No CSS-only combination can make content END at a page
    boundary and RESUME at the top of the next sheet on screen; every
    CSS-only result is an approximation of the kind already shipped —
    bands painted over continuous flow (T-028's mechanism, exactly what
    O29 supersedes). CSS still contributes to whichever route is picked
    (sheet geometry, the presentation of the page boxes); what it cannot
    do alone is the break.
  One filter runs across all three options, set by O30: whichever
  mechanism is picked must be **print-faithful, not merely
  screen-faithful** — its breaks must be the breaks that print (the
  first-class guarantee FR-020 states, exercised in AC-034's print leg).
  That filter may re-rank the space rather than merely bound it:
  paged.js-class polyfills are print-oriented by heritage — they grew up
  making exactly the screen-to-print correspondence O30 asks for — so
  option (a) reaches print fidelity closer to out of the box, while
  option (b) must derive the print mapping itself; option (c) fails the
  filter outright, being impossible on screen in the first place. Still
  cite-not-solve: no option is chosen here, and any mechanism that cannot
  deliver the printed match fails the filter however strong its screen
  behavior looks.

  **Contract consequences — cited to design and implementation, not solved
  here.** The layout mode is a contract value: `LayoutMode` lives in the
  `render` message's `ViewSettings` field (`ipc-contract`, DS-020's shape,
  shipped at T-037) and in the settings record FR-025 reads
  (`StoredSettings.layout`). Giving the A4 mode an orientation moves that
  vocabulary — the **enum** gains the orientation, the **wire string** for
  the A4 value changes, and with them the **settings record's stored
  value** and the contract's **mirrors and round-trip samples** pinning
  that vocabulary (the same class of shape move T-037 made when the layout
  mode entered at all). **The message count stays seven — no new message:**
  this is a shape change inside the existing message, nothing else. The
  exact wire spelling of the two orientations is design's and
  implementation's call, and so is how a record written by an earlier
  build restores (mapped to an orientation, or the launch default) —
  stated behavior either way, never an accident; with nothing sensible
  stored, the launch default stays infinite (FR-025). To O29's half: the
  PAGINATION itself adds no message, no capability and no payload change —
  it runs in the page over the payload already there, beside the attribute
  flip the mode already rides, so the set stays at seven messages and the
  two-entry capability floor stands untouched.

  - Source: O15 — "feature: infinite document (default) or DINA4
    separating"; O26 — "feature: dina4 landscape and dina4 portrait.
    infinite uses the size of the window."; O29 — "True pagination (big
    feature)" (the A4 modes paginate for real — this bullet set and the
    guarantees above); O30 — "the goal is, when it is dina4, that i can
    properly print it!" (the mode's print purpose — the print-faithful
    clause above); the A4 page position (n/m) and go-to-page — O36 (item
    9 of the pick).
  - Oracle: (window-width default, under the restated basis) open the
    existing fixture in default mode in a window wider than the old fixed
    column — the document's width follows the window (no fixed column, no
    cap), and the default view contains no sheet wrapper and no fixed or
    capped width; from this build on, that render IS the reference
    "identical" means — the pre-feature fixed-column render no longer is
    (the flip FR-019 states, quoted old → new); (A4, both orientations,
    paginated since O29) switch to DIN A4 portrait — sheets measure 210 mm
    wide at default zoom and the document paginates — and to DIN A4
    landscape — sheets measure 297 mm wide at default zoom, likewise
    paginated; the break observables — content never crossing a page end,
    the sheet count with no empty trailing sheet, the tail — are AC-034's
    scenario, exercised there with the zoom, find and print legs; in both
    orientations, scrolling reaches the document's end with all content
    present; (round trip) switch portrait → landscape → infinite →
    portrait — the same document throughout, the view back on the same
    content region, nothing lost or duplicated, the breaks re-derived for
    the mode each leg lands in; (zoom rule) zoom inside an A4 mode — the
    sheets scale, keeping their A4 proportions, and content still never
    crosses a page end at the new scale — and switch mode at a non-default
    zoom — the zoom level is unchanged; relaunch — the mode last selected
    is active again (remembered per FR-025), and with no stored mode,
    infinite (the default) is active. Headless legs, named: the
    default-mode static checks (no sheet wrapper, no fixed or capped width
    in the default view), the gate's source pins over the A4 mechanism —
    the band-era assertions re-derived to the pagination truth with the
    census delta recorded, never left contradicting this text — and
    FR-020's print pins; the measured geometry, the page-break
    observations and the round trip are owner-run in the live application,
    last stage. Then the item-9 legs: in DIN A4 portrait of a multi-sheet
    fixture, the position readout shows n/m with m equal to the sheets
    counted on screen (the empty-tail sheet set); scroll the last sheet
    under the viewport's leading edge — n reads m; invoke go-to-page with
    a mid-range j — sheet j's content is displayed and n reads j; an
    out-of-range entry neither crashes nor blanks the view (the handling
    design chose, observed); (the A4-only half) switch to Infinite — no
    position readout and no go-to control exist anywhere in the chrome
    (absence observed — page furniture never enters the default view);
    the readout's truth-while-scrolling is also spot-checked against
    FR-028's PageDown step (n follows the key the same way it follows the
    scroll) — these legs owner-run in the live application, last stage.

- **FR-020 (print the rendered document).** WHEN the user invokes print —
  by the browser-typical chord **Ctrl+P**, a frontend keydown chord calling
  the page's own print entry point, which needs **no crossing at all**: the
  zero-crossing option, and the one O18's chord directive makes required —
  or by the **File → Print** menu entry (required since O22's visibility
  demand; below), the MarkdownViewer SHALL present the platform's print
  dialog for the rendered document. One confirmation rides that zero-crossing route
  before it may stand as the only route: design SHALL confirm the in-page
  print entry point is actually available on every target webview —
  WebKitGTK on Linux under Q-001's floors is the named unknown — and
  where it is not, design says so with the evidence and this requirement
  falls to the menu route above (still no crossing beyond the seven since
  AR-3's grant at T-079, if it rides FR-017's mechanism), never to a hack.
  The File → Print menu entry is **required**, not optional — this round's
  judgment on O22: the shortcut is demanded to be discoverable, and an entry
  that does not exist can show nothing. Its label carries the chord as text
  — "Print — Ctrl+P" — per FR-017's menu-label rule (label text, not an
  accelerator; T-023), and clicking it presents the same print dialog
  through FR-017's single menu mechanism decision — the same shell-to-view
  question flagged once, not twice. The live firing of the Ctrl+P chord is
  bug T-033's subject (implementation): this document fixes the need — the
  chord and the entry each present the print dialog — and T-033 fixes the
  firing. The printed
  output SHALL contain the document's content on naturally paginated pages,
  with the application's chrome hidden. Enumerated from the window's chrome
  (`frontend/index.html`), every one of these is print-hidden: the header
  `#mv-chrome` as a whole — which contains the find bar `#mv-find` (the
  query field `#mv-find-query`, the match count `#mv-find-count`, and the
  Previous, Next and Close buttons) and the skin row `#mv-skins` — the
  find-indication overlay `#mv-find-overlay`, and the per-block copy
  controls (`.mv-copy-corner` on diagrams and display formulas,
  `.mv-copy-chip` on inline formulas). The document itself (`#mv-document`)
  is fully present in the output, multipage documents paginating naturally
  across sheets with nothing dropped at a page break. One interaction with
  FR-019's pagination is now FIRST-CLASS rather than incidental — O30 is
  the feature's goal ("the goal is, when it is dina4, that i can properly
  print it!"): **in an A4 mode, the printed pages SHALL MATCH the
  on-screen sheets** — same page breaks, same sheet count, content never
  crossing a page end on paper either (on A4 paper, the dialog being
  where the paper choice lives; on any other paper size the floor of this
  paragraph still holds — natural pagination, nothing dropped, nothing
  crossing). The shipped print stylesheet is the opposite shape today and
  is superseded on this point when pagination ships: its `@media print`
  block re-derives the column at paper width and leans on the browser —
  `max-width: none`, `zoom: 1 !important`, `[data-layout] { width: auto;
  background-image: none }`, with the rule's own comment reading
  "pagination is the browser's natural fragmentation" — i.e. print chains
  its OWN breaks while the screen shows whatever mechanism FR-019
  selects. Requirements states the guarantee only: the printed result
  equals the A4 sheets (FR-019's purpose clause); whether design makes
  print reuse the on-screen pagination model, prints the page boxes
  themselves, or any other derivation, is design's to choose and state —
  cited, not solved. Outside an A4 mode nothing changes: natural
  pagination with all content present remains the print rule, and the
  headless `@media print` checks above stay exactly as they are (the
  hide-list, the light-surface rule and the no-culling leg are untouched
  by this guarantee).

  **Color rule — judged and stated:** the printed output always uses the
  light (bright) surface — white background, dark text, content colors as
  defined for that surface — whatever skin is on screen, and the print
  styles set print backgrounds explicitly rather than relying on the
  browser's background-printing option. Reasoning: paper is a light medium
  and most printers drop background fills by default, so the dark skin's
  light-on-dark text would otherwise print illegibly; pinning the light
  surface makes the output legible and identical on every platform. The
  on-screen skin is unaffected by printing. Printing writes no file of its
  own — the destination (a printer or a PDF) belongs to the platform print
  dialog, so the application still performs no save: this is print, not the
  export-to-PDF feature Q-006 keeps out (C-003 stands).

  - Source: O16 — "feature: print"; the chord comes from O18's directive —
    "use typical shortcuts like in a web browser."
  - Oracle, split by where it can run. **Headless:** the stylesheet's
    `@media print` rules exist and cover every element on the chrome list —
    a rule hides `#mv-chrome` (hence the find bar and the skin row), a rule
    hides `#mv-find-overlay`, rules hide `.mv-copy-corner` and
    `.mv-copy-chip`, and a rule pins the printed document to the light
    surface — and an inspection asserts each listed element appears in a
    print-hidden rule while `#mv-document` stays shown, and the menu source
    declares File → Print with **Ctrl+P** in its label text (FR-017's
    menu-label rule). **Owner-run, last
    stage:** with a multi-page document open, press Ctrl+P — the platform
    print dialog opens showing the document's content on the light surface
    with none of the chrome in the preview (no find bar, no skin row, no
    find overlay, no copy controls), paginating across pages with all
    content present; then open the File menu — its Print entry reads
    "Print — Ctrl+P" — and click it: the same print dialog opens.

- **FR-021 (explicit reload).** WHEN the user invokes an explicit reload —
  by the browser-typical chords **Ctrl+R** and **F5** (frontend keydown
  chords of the proven class; F5 is the manual refresh the application
  already carries, and design's watch workflow for it is unchanged), or by
  the **File → Reload** menu entry (required since O22's visibility demand;
  it can re-read entirely shell-side, with no crossing at all), the
  MarkdownViewer SHALL re-read
  the displayed document from disk and show what the file says now. This is
  the manual sibling of the automatic file-watch refresh: the watch itself
  is untouched (FR-015's watch-following and NFR-PERF-002's automatic
  trigger stay exactly as they are); reload is the user pulling the same
  re-read on demand. The mechanism is design's pick, cited not solved: the
  chords can emit the existing refresh message the application already
  answers with a re-read — zero new messages, the seven-message set stays
  at seven (five until AR-3's grant, T-079; four until AR-1's, T-039) — or the menu item can re-read
  shell-side with zero crossing. The
  menu entry's label carries the chord as text — "Reload — Ctrl+R" — per
  FR-017's menu-label rule (label text, not an accelerator; T-023), and the
  live firing of Ctrl+R and F5 is bug T-033's subject (implementation):
  this document fixes only the need — invoking a reload re-reads. The
  chords belong to the page: invoking reload re-reads the **document**, and
  the application view itself never reloads or restarts (no blank flash, no
  state reset). The behavior matrix, as the user sees it:
  - **No document open:** reload is a silent no-op — no state change, no
    error, nothing flickers.
  - **A document is displayed:** reload re-reads that same file from disk
    and shows its current content — edit the file in another program,
    reload, the edit appears — with no dialog and no relaunch.
  - **An error is displayed (the document could not be read): reload tries
    that document again.** This is the chosen reading of O17 from that
    state: the evident purpose of an explicit re-read while an error is
    showing is "try the file again", and a control that changed nothing
    there would be dead. IF the re-read now succeeds, the content replaces
    the error (recovery without a dialog); IF it still fails, the visible
    error remains — never cleared silently, never a crash, never a view
    that pretends success. Stated as the consequence design inherits: the
    error state must be able to recover which document failed (today it
    keeps only the recorded error, which is why the current refresh arm
    re-presents it), so how the state retains what this rule needs is
    design's to derive and state — cited, not solved.
  Reloading writes nothing: the file is read, never modified (C-003
  stands), and neither chord may ride a native menu accelerator — Ctrl+R
  and F5 are frontend keydown handling, T-023's finding applying to menu
  shortcuts only.

  - Source: O17 — "feature: reload document"; the chords come from O18's
    directive — "use typical shortcuts like in a web browser."
  - Oracle, split. **Headless:** the existing unit
    `refresh_with_a_presented_document_re_runs_the_open_path` already pins
    the document-cell re-read — the refresh arm re-runs the open path on
    the current file — and it is the anchor this feature inherits; the
    other two cells get the units design's split implies (empty view: no
    emission, no state change; error state: a genuine re-read attempt, not
    a re-presentation of the stored error) — plus the source-level check
    that the menu declares File → Reload with **Ctrl+R** in its label text
    (FR-017's menu-label rule). **Owner-run, last stage:** open
    a document, edit it on disk, press Ctrl+R (then F5) — the modified
    content is displayed; with the empty view, press Ctrl+R — nothing
    changes and no error appears; from an error view over a file that has
    become readable again, reload — the document's content renders; open the
    File menu — its Reload entry reads "Reload — Ctrl+R" — and click it: the
    document re-reads.

- **FR-022 (document links).** WHEN the user activates a link in the
  rendered document, the MarkdownViewer SHALL behave according to the
  link's kind:
  - **A local document link** — a relative path to another Markdown
    document (`./other.md`, `docs/foo.md`): the related document opens
    **in the viewer**, through the same pipeline as FR-001. *Restated by
    O41, quoted old → new:* "it replaces the current document (FR-002) and
    becomes the watched path (the watch switch design applies to every open
    route, restated here: the old path's watch is released and the new one
    is watched)" — a link is NAVIGATION, not an open-into-tab (FR-038(c)'s
    navigation class): it replaces the ACTIVE TAB's document in place — the
    browser habit, and what gives FR-031's history its push — and that
    tab's watch switches (its old path's watch released, the linked path
    watched); every other open route now opens a NEW TAB instead and
    releases no other tab's watch (FR-038(a)'s per-tab watches). One
    requirement this mechanism carries, stated for design: the page's
    origin is the APPLICATION's, so a raw relative href would resolve
    against the application rather than the document — local hrefs SHALL
    be resolved against the **source document's directory**, whether that
    resolution happens in the parse core or in the shell being design's
    call. A local link whose target is not a document the open path
    accepts (a `.png`, a folder) is not opened as a document — it follows
    the external default below.
  - **An http/https link:** the system's default browser opens with that
    URL, outside the viewer; the document stays displayed, unchanged.
  - **An in-page anchor** (`#heading`): a routing rule, and nothing more.
    An anchor href is neither a local-document open nor a browser open:
    activating it SHALL cause **no navigation, no re-read and no
    re-render** — the current document stays displayed. The view SHALL
    scroll to the target **only where the document provides that target**
    (a heading carrying the matching id). WHAT CHANGED under O36 — old →
    new. *Old (this text until O36):* "… today no document provides one —
    the renderer emits no heading ids, and producing them is the anchor
    *feature* that Scope's fence keeps deferred — so with the product as
    it stands an anchor click ends in exactly the no-navigation rule
    above. Stated plainly as a prospective rule, not a regression guard:
    there is no anchor scrolling today, so nothing here could regress;
    if heading ids ever arrive, the scroll falls out of this same rule."
    *New (from here on):* heading ids HAVE arrived — O36's items 14/25
    lift that fence and the renderer emits heading ids now (FR-036), so
    the second half of this rule activates by its own terms:
    activating an anchor whose matching heading id exists SHALL scroll
    the view to that heading — same document, no navigation, no re-read,
    no re-render — while an anchor whose target does not exist still
    ends in exactly the no-navigation, no-scroll behavior above. The
    rule itself never changed; the condition it always carried is now
    sometimes true, which is precisely what the prospective sentence
    predicted. Nothing else moves: this rule still never opens a
    document or a browser (those are the two kinds above), and no scroll
    ever happens without a matching target.
  - **Any other scheme** (`mailto:` and the like): handled as external,
    exactly like http/https — the default reading recorded here. Design
    judges and states its handling (a shell-side open through the system
    handler); changing this default would be a design round's call, not a
    silent swap.

  Mechanisms — cited, not solved:
  (a) **The zero-crossing favorite: shell-side navigation interception.**
  IF the webview stack exposes a navigation handler (wry's
  `set_navigation_handler` — design VERIFIES the Tauri 2 surface in the
  local registry and quotes it rather than trusting this note), the shell
  sees the requested URL, routes local documents through the existing open
  path, spawns the system default browser for http (a shell-side process
  spawn is shell-owned under the architecture's dependency rules; a small
  helper crate or OS API may be needed, and any new dependency lands in
  `deny.toml`, `system.md` and `tools/verify.mjs` in ONE motion — the gate
  counts every dependency's license, the sixteen-id list O9's rule
  produced), then cancels the in-app navigation: no message, no capability,
  no crossing beyond the seven since AR-3's grant (T-079).
  (b) The **frontend click handler plus a path-carrying crossing** is the
  class already rejected in T-003 and still rejected after AR-3's grant —
  application data carried across the closed set is a crossing beyond it,
  a fifth before AR-1's grant (T-039), a sixth after it and an eighth
  since AR-3's (T-079) — architecture's
  territory, rejected here by reference: AR-1's fifth message is the
  field-less `OpenDialog`, not a path-carrying relay. If (a)'s surface does
  not exist, design says so with the
  registry quote and falls back to (b) only WITH an architecture question
  attached: no hack, no reusing the clipboard message, no script evaluation
  tricks.
  (c) **Extending an existing message's payload** with the link target is
  the same count problem in a different shape — not a way around it.

  - Source: O18 — "feature: local links opens the related document. http
    links opens the default browser", with its directive "use typical
    shortcuts like in a web browser."
  - Oracle, split. **Headless:** units pin the resolution rule — a relative
    local href resolves against the SOURCE document's directory (a document
    in a subdirectory links to its siblings correctly), an absolute
    http/https href is untouched by resolution, an in-page anchor href is
    untouched — plus a shell unit for whichever mechanism design picks (its
    navigation handler deciding local-open, browser-open, or the anchor
    cancellation the routing rule asks for — scroll only where the document
    provides a target, which since FR-036 a document with headings and
    authored anchor links now does — if (a) exists); if a new
    dependency enters for the mechanism, its license
    row lands in `deny.toml`, `system.md` and `tools/verify.mjs` in one
    motion and the gate still runs counted zero. **Owner-run, last stage:**
    click a local link — the related document renders in the viewer, and an
    edit to that file afterwards refreshes into the view (the watch
    followed); click an http link — the system default browser opens
    carrying that URL; click an in-page anchor whose matching heading id
    exists (a document carrying `[setup](#setup)` against the emitted id
    of its "Setup" heading) — no navigation, no re-read, no re-render, and
    the view scrolls to that heading (the half O36 activated — FR-036's
    ids make the target exist); click an anchor with no matching target —
    no navigation, no re-read, no re-render and no scroll (the unchanged
    half of the rule).

- **FR-023 (syntax-highlighted code).** WHEN a fenced code block in the
  opened document carries a language tag the highlighting engine knows
  (a fence tagged `rust`, `ts`, and so on), the MarkdownViewer SHALL render
  that block with syntax highlighting — language-idiomatic colored tokens —
  instead of a uniformly styled block. This requirement is the trigger two
  recorded deferrals were written to await: system.md's trade-off 1 ("do
  not add a JS syntax-highlighting engine in v1 … highlighting is an
  owner-triggered future requirement") and SW-010's "JS syntax highlighting
  in v1" out-of-scope entry. O19 — "highlighted code should work as well" —
  is that owner trigger, so both deferrals are hereby discharged:
  highlighting is in scope from here on.

  **Engine: design picks, from this recorded evidence.** *highlight.js* —
  BSD-3-Clause (an approved free/open license id under the gate), a UMD
  asset bundled offline exactly like the mermaid and KaTeX bundles (the
  existing global-script precedent), zero crossing and zero capability. Or
  *syntect* — a Rust dependency, MIT (approved): headless Rust units come
  with it, but it grows the binary and adds render CPU inside
  NFR-PERF-001's envelope, and it amends design's pure-parse-core boundary
  (C1) — flagged here as a consequence, not decided. *shiki* (wasm plus
  oniguruma, an async pipeline) and *prism* (ecosystem churn, no advantage
  over the two above) are rejected, with those reasons standing as the
  record. Whichever engine is chosen it ships bundled and works offline —
  nothing is ever fetched, remote embeds rejected. That is Q-003's
  question, re-disposed here for this feature: the engine's assets are
  bundled and the network is never an option, the same answer the
  project's other bundled render assets already live by. Its dependency
  and license land in the gate's mirrors in one motion (`deny.toml`,
  `system.md`, `tools/verify.mjs`: the sixteen-id list, O9's free/open
  rule), the gate still running counted zero.

  Rules fixed here:
  - **Unknown language = a plain code block, no badge.** IF a fence's tag
    names a language the engine does not know, or carries no tag at all,
    THEN the block renders as ordinary code text with no highlighting and
    **no diagnostic badge**: an unrecognized language is not a rendering
    failure — the block's own text displays correctly — so FR-007's visible
    indication, reserved for content that fails to render, would be a false
    alarm here. A plain code block, nothing more.
  - **Copy keeps working.** Highlighting is presentation: selecting a
    highlighted block's text and copying it still puts exactly that code
    text on the clipboard (FR-013(i) — token colors are styling, not
    payload), and the diagram and formula copy controls are untouched by
    it.
  - **Skin-aware theme.** The token colors SHALL adapt to the active skin —
    highlighted blocks stay legible under dark, bright and system alike —
    judged by design's DS-012 contrast method (contrast is the observable;
    no new number is introduced here). One FR-014 interaction, stated
    once: highlighted tokens are the viewer's own CSS and follow the
    active skin like the rest of the app surface, while rendered diagrams
    and formulas stay document content and are not re-themed — FR-014's
    fence unchanged.
  - **No new numbers; the envelopes re-measure unchanged.** With
    highlighting on, NFR-PERF-001 (≤ 2.0 s first render) and NFR-PERF-002
    (≤ 300 ms re-render) SHALL be re-measured and SHALL hold as stated —
    the feature must not move the confirmed envelopes (O4's rule) — and
    NFR-MEM-001's bound applies with the feature present.

  - Source: O19 — "highlighted code should work as well" (the owner trigger
    for the two deferrals quoted above).
  - Oracle, split. **Headless:** the gate runs counted zero with the
    engine's dependency and license recorded in all mirrors (one motion);
    NFR-PERF-001 and NFR-PERF-002 re-measured with highlighting enabled and
    unchanged; language-tagged fences yield token-colored output while an
    unknown tag yields a plain block with no badge (engine-appropriate
    units — the parse core stays untouched unless syntect is chosen, in
    which case design's C1 amendment is the flagged consequence).
    **Owner-run, last stage:** open a fixture with `rust` and `ts` fenced
    blocks — the tokens are colored; switch through dark, bright and
    system — every highlighted block stays legible under the contrast
    method; select a highlighted block's text and copy — the exact code
    text lands on the clipboard.

- **FR-024 (layout selection in the View menu).** The application's menu bar
  SHALL carry, in the **View** submenu's second group — the "rest" submenu
  FR-017's O23 grouping states, where the layout entries now live beside the
  fullscreen toggle and the zoom entries, the skins being in their own — three
  layout entries —
  **Infinite**, **DIN A4 Portrait** and **DIN A4 Landscape**, one per mode of
  FR-019's set since O26 — and WHEN the user chooses one of them (with
  the mouse, the way menu items are used), the MarkdownViewer SHALL switch
  FR-019's layout mode to that entry and SHALL mark the chosen entry in the
  menu as the current mode, so the View menu always reads true about which
  layout is active (the marking pattern FR-017's skin entries use). The
  entry set is this document's judgment, stated: one entry per mode — not
  one A4 entry plus a separate orientation control — because the owner
  names both orientations as features (O26) and both are selectable modes
  (FR-019), so a row of three with one mark needs no invented second
  control. This
  supersedes the flat-menu wording the O20–O22 round wrote — "in the **View**
  submenu (FR-017's menu), two layout entries", which assumed a single menu
  level: O23's grouping moved those entries into the second group, and O26
  then widened the set itself — the group carries FR-019's three modes from
  here on. Per O20
  — "layout also goes to the menu. layout - Infinite or Dina4." — the
  header's layout toggle button (`#mv-layout`, as it sits in
  `frontend/index.html`) **retires**: the control leaves the header and the
  menu becomes the layout selector of record — the same move O13 ordered
  for the skins (FR-017).

  A recorded design choice is overridden here, and both sides are cited
  honestly: design W15 step 2 declined exactly this entry — "a View-menu A4
  entry is declined for the reason DS-017 records for the zoom menu entry:
  the theme surface carries a color scheme, not a layout flag, and menu
  entries live shell-side" — and placed "a small layout toggle in the app
  header" instead. O20's owner word overrides that decline (the owner's
  requirement decides what the design stage is free to pick from), so W15's
  header toggle is out and the two View entries are in; the rest of W15 —
  the CSS sheets, the anchor rule, the default mode — was untouched *by
  that override* (O29 later reopened exactly one of the three: the CSS
  sheets yield to real pagination per FR-019, with the band CSS interim
  until pagination ships).

  Mechanism — cited, not solved: unlike the skins, layout has **no platform
  channel**. Skins earned their zero-crossing menu route because the
  shell's `Window::set_theme` reaches the page's `prefers-color-scheme`
  media query — a platform surface carrying no message and no capability
  (design DS-014's chosen route, registry-verified). Layout mode is pure
  frontend state (`data-layout`) and no equivalent channel exists, so a
  shell menu click must reach the frontend another way. The candidates, for
  design (with architecture where needed): **(a)** extending an existing
  message's payload — the same message with a changed shape, which is a
  contract change carrying its mirrors and the round-trip test; **(b)** an
  architecture amendment — a further message, an eighth since AR-3's grant
  at T-079 (which added the sixth and seventh, the field-less `back` and
  `close_document`; AR-1's grant at T-039 added the fifth, the field-less
  `OpenDialog`) —
  architecture's call and not design's; **(c)** the plugin Channel class —
  the shell→webview delivery
  of app data outside the closed event channel that DS-014 already
  rejected (the same class as T-003's rejected relay). Never a hack: no
  eval, no script tricks, no silent reuse of another message. Design picks
  and states its choice — design picked candidate (a) at T-034, recorded
  as DS-020: the `render` message's payload extension (`RenderView`) —
  and architecture decides what an amendment needs.

  - Source: O20 — "layout also goes to the menu. layout - Infinite or
    Dina4."
  - Oracle, split. **Headless:** source-level checks behind the gate (lint
    and TypeScript checks counted zero) assert the menu-building source
    declares the View submenu's three layout entries (Infinite, DIN A4
    Portrait, DIN A4 Landscape) and
    the header markup carries no layout toggle control (`#mv-layout` gone)
    — there is no JS unit runner, so the runtime legs are the owner-run
    step, last stage: open the View menu — its second submenu lists
    Infinite, DIN A4 Portrait and DIN A4 Landscape
    with the current mode marked (Infinite on a fresh launch); choose DIN
    A4 Portrait — the portrait sheets appear as FR-019 defines and the mark
    moves to DIN A4 Portrait; choose DIN A4 Landscape — the landscape
    sheets appear as FR-019 defines and the mark follows; choose Infinite —
    the continuous default returns and the mark follows;
    the window header shows no layout control.

- **FR-025 (remember view settings and layout across relaunch).** WHEN the
  user has changed a **view setting** — the selected skin (FR-014) or the
  zoom level (FR-018) — or the **layout mode** (FR-019), and then quits and
  relaunches the MarkdownViewer, the application SHALL restore those values:
  the relaunch opens with the last skin, the last zoom level and the last
  layout mode, and the View menu's marks are rebuilt to agree with them.
  WHERE no remembered value exists (a first run, or an empty store), the
  launch defaults apply: skin **system**, zoom **default scale**, layout
  **infinite**.

  What this reverses, each old clause restated where it lives (the earlier
  wording is quoted there, then replaced): FR-014's "the previous session's
  selection SHALL NOT be remembered" — restored when remembered, system
  when not; FR-018's and FR-019's session-only bullets — remembered, with
  the default as the no-store companion; and the relaunch legs of AC-019,
  AC-022, AC-023 and AC-024 — each now observes the remembered value with
  its no-stored-value default. Two design invariants this document's
  downstream stages recorded are narrowed by the same owner word: design's
  skin invariant "the launch value is always System — nothing is read at
  startup (SW-007; FR-014's not-remembered rule)" and its view-scalars
  note "both session-only (SW-007 …)" — both now read "read at launch for
  these values". The system stage's SW-007 (no persisted application
  state) is narrowed, not deleted: exactly FR-025's remembered records persist and nothing
  else does — the window state (FR-016 still starts windowed), the find
  bar, and every other piece of session state stay unremembered (the
  remembered set grew from three to five below — the O36 widening block
  carries what changed).

  Scope of "settings for view", judged and stated: the skin and the zoom
  level are view settings the reader sets deliberately at runtime, so zoom
  counts — browsers remember zoom too, and O18's directive makes this a
  browser-typical viewer (FR-018's reversal is this judgment's
  consequence). Fullscreen is a transient window state, not a setting, so
  FR-016's fresh-launch-windowed rule stands untouched. Layout is named by
  O21 in as many words ("settings for view and layout"), so FR-019 needs no
  judgment.

  **The remembered set widens under O36 — old → new, items 11 and 15.**
  *Old (this text until O36):* "Beyond these three values, nothing
  persists." *New (from here on):* beyond exactly FIVE kinds of
  remembered record — skin, zoom, layout, the recent-files list and the
  per-document reading position — nothing persists: the window state
  (FR-016 still starts windowed), the find bar, FR-035's fit-width
  toggle, and every other piece of session state stay unremembered,
  exactly as the sentence this replaced already said for them. Two
  widenings, each with its cost stated:
  - **The recent-files list (item 11).** The File menu's recent list
    persists across relaunch: the shell rebuilds the menu from its own
    store at startup, the same rebuild rule the menu marks already
    follow. It stores **paths and nothing else** — no document content,
    no file bytes (the review's own condition, carried: "it stores
    paths, never content", so C-003 stands and this is not a document
    cache). The store is the shell's: paths live where paths already
    live (the shell owns them end to end), so this widening crosses
    nothing and adds no capability. The list's behavior itself is
    FR-030's requirement; this entry is only its persistence half.
  - **The reading position (item 15) — content-hash keyed, the path
    never crossing.** WHERE the reader left off in a document SHALL be
    restored the next time that document opens. THE CORRECTED COST,
    quoted from the round's own review because it corrected this very
    cell: "the fenceless variant is CONTENT-HASH KEYED (not the path) or
    it becomes a flagged crossing" — the payload's no-path rule means
    the page never learns which path is open, so a page-side store (the
    webview's own `localStorage`, where the zoom level already lives)
    keys the position by a hash of the presented content, never by a
    path. What that buys, stated honestly: a hash HIT restores the
    position; a hash MISS — the document changed since — opens at the
    top, so a stale position from an older version of a file can never
    misplace the reader. Two roads not taken, named so they stay
    refused: a path-keyed page store is exactly the crossing the review
    corrected away, and a content-adjacent shell store would put
    document-derived state on the wrong side of the no-path boundary.
    Computing a hash rides the open pipeline and introduces no new
    number (the NFR preamble says which envelopes re-measure).

  Mechanism — cited, not solved: WHERE the values live is design's decision
  — a frontend-side store (browser `localStorage`, which lives with the
  webview state and suits values the page applies) versus a shell-side
  store (the shell owns the menu marks; today the mark is the only record
  and nothing is written — design's DS-014/W9 note). Whichever side stores
  a record must be the side that applies it (at launch for the four
  launch-restored records, at the document's open for the reading
  position), and the menu's marks must be rebuilt from that store on
  startup — a mark that disagreed with the restored state would make the
  menu lie; the widening above already fixes each new record's side
  (recent list = shell, reading position = page), so those two are
  placement facts, not open questions. Storing these records grows no
  capability (the two-entry floor stands); if a chosen store crosses a
  boundary, that crossing is architecture's question, asked openly —
  never a hack. Reading the small stored records at launch re-arms no
  envelope: NFR-PERF-003 and NFR-PERF-001 hold as stated, no new numbers
  (the reading position's hash rides the open pipeline — the NFR
  preamble states its re-measure clause).

  - Source: O21 — "the editor should remember the settings for view and
    layout." (The owner says "editor"; this is the viewer — the words ask
    for the viewer's own settings to be remembered, and C-003 stands: no
    document content is ever stored — only these five records, the recent
    list carrying paths and the reading position a content digest plus an
    offset, never the document's text); the two widenings — O36 (items 11
    and 15 of the pick).
  - Oracle, split. **Headless:** source-level checks behind the gate assert
    a stored record is read at launch and the launch-default paths exist
    (store keys for skin, zoom and layout; defaults applied when the store
    is empty) — plus the O36 widening's own pins: the shell store's recent
    list is read and rebuilt into the File menu at startup (path records,
    no content), and the reading position is stored and looked up by a
    content HASH (the store key is a digest, and no store key or record
    carries a path — the no-path pin). There is no JS unit runner, so the
    restore legs are the owner-run step, last stage: set skin **dark**, a
    non-default zoom and
    layout **DIN A4 Portrait** in a running session; quit; relaunch — the
    surface is dark, the zoom level is the one set, the sheets are portrait
    DIN A4 (210 mm wide at default zoom), and the View menu's marks read
    dark and DIN A4 Portrait, agreeing with all three; then
    clear the store (or launch from a fresh profile) — system skin,
    default zoom, infinite layout. Then the two new legs: open two
    documents in sequence, quit, relaunch — the File menu's recent list
    still carries both, most recent first, and choosing one opens it
    (FR-030's behavior, C-003's read-only promise intact); scroll a long
    document past its start, quit, relaunch, reopen that document — the
    view restores the position (hash hit); edit the document, reopen —
    the view opens at the top (hash miss — the stale-position refusal,
    observed). NFR-PERF-003 and NFR-PERF-001 re-run
    unchanged with persistence present (no new numbers).

- **FR-026 (About: the software's credits with licenses).** WHEN the user
  chooses **Help → About** (with the mouse, the way menu items are used),
  the MarkdownViewer SHALL display the software's credits: what
  MarkdownViewer is, and the third-party components it depends on, each
  with its license — with the floor and the route this requirement fixes:
  - **Placement — judged, stated.** Help → About: the conventional home
    for an About entry on the desktop platforms, and it keeps File's
    identity document-I/O (Open, Print, Reload) and View's presentation —
    so the menu bar gains a **Help** submenu carrying the About entry. The
    other candidate, File → About, loses on convention, not on mechanism.
    Adding that submenu is menu *structure*, the same class as O23's
    grouping: it claims no new way of reaching the application (FR-017's
    two-submenu View structure, which the owner ordered, stays exactly as
    it is).
  - **What the credits show — the floor.** Every direct third-party
    dependency declared for the application — the npm manifest's
    dependency list and the Cargo manifests' external crates (the
    project's own workspace crates excepted) — SHALL appear with the
    license the locked tree (`package-lock.json` / `Cargo.lock`) records
    for it. That is the consistency claim this requirement pins: the
    credits stay **consistent with the locked tree**, and a license stated
    that contradicts the tree fails this requirement. Whether the credits
    are generated or handwritten is design's call; that consistency is
    not optional. Showing *more* than the floor is allowed (the gate's
    full approved-license inventory, dev-side tooling included), never
    less. **The author credit (O35), stated because it ships:** the
    credits SHALL also carry the product's own author line — **Author:
    Norbert Nopper** (O35 verbatim: "also, in about, I want my credits:
    Norbert Nopper") — held in whatever structure generates the credits
    so every regeneration keeps it (the generator is deterministic by
    design); the LICENSE file's copyright line was named in that same
    round, its judgment recorded on that ticket and not doubled into a
    second requirement here. This is C-005's posture made visible — the gate keeps the tree
    true, the About shows it: no new constraint, C-005 and its oracle
    stand untouched.
  - **Route — cited, not solved (the established zero-crossing pattern).**
    The favorite is the pattern the menu already runs on: a menu entry
    handled **shell-side**. The dialog plugin is ALREADY installed and
    shell-side invoked by Open (`tauri-plugin-dialog`), so a native
    message dialog carrying the credits text needs **no crossing and no
    capability** — exactly the pattern this document cites for the
    shell-side fullscreen toggle (FR-016) and the shell-handled menu
    actions. The alternative — a frontend About view — would need a
    crossing inside architecture's closed set of seven messages, plus
    whatever capability that view asks for; none of this document's
    zero-crossing routes pays that. Design picks between the two and
    states its choice — never a hack, never a crossing added silently.
  - **Behavior.** About shows the credits and nothing else: it reads and
    displays, it never writes (C-003 stands), and the entry is available
    whenever the menu is — with a document open and with none.
  - Source: O27 — "feasture: about, which is giving credits to the
    licenses"; the author credit — O35 — "also, in about, I want my
    credits: Norbert Nopper".
  - Oracle, split. **Headless:** a credits source exists in the
    repository and covers every direct third-party dependency of both
    manifests with its license — asserted against `package.json` and the
    Cargo manifests and cross-read against the locked trees
    (`package-lock.json` / `Cargo.lock`), every stated license matching
    what the tree records (C-005's gate already keeps those licenses on
    the approved list) — plus the author credit present as "Author:
    Norbert Nopper" — and the menu source declares the Help submenu
    with its About entry. **Owner-run, last stage:** open Help → About in
    the live application — the credits are visible, listing components
    and their licenses, the author credit among them; the same holds
    with no document open.

- **FR-027 (the window title names the open file).** WHILE a document is
  displayed, the MarkdownViewer's window title SHALL carry that
  document's file name — the reader can always see WHICH file is on
  screen, in the window's own title bar (the identity habit every
  common viewer has). WHEN a different document is displayed (FR-001's
  dialog, FR-002's switch, FR-011's association launch, FR-015's drop,
  FR-022's link, FR-030's recent pick, FR-031's Back), the title SHALL
  follow to the new file's name; WHEN no document is displayed (the
  empty view, and after FR-032's close), the title SHALL be the
  application name — the static "MarkdownViewer" the application shows
  today is exactly what the empty view carries. The exact title FORMAT
  (which name first, what separator) is design's; the floor is the file
  name being present and correct. THE BOUNDARY KEPT: the title is set
  SHELL-side — the shell owns the path and the window, so it applies the
  name from the path it already holds — and nothing crosses to the page
  (the payload's no-path rule stands: this feature carries the NAME out
  to the title bar, never the path into the webview). No message and no
  capability: a shell-side window call, the same class as the
  fullscreen toggle's.
  - Source: O36 (item 1 of the pick — the top HAVE-TO: the open file's
    name shown somewhere).
  - Oracle: open fixture `basic.md` — the window title carries
    `basic.md`; open (or drop, or follow a link to) fixture B — the
    title follows to B's name and no longer names A; launch through the
    association route (FR-011) — the title names the launched file;
    close the document (FR-032) — the title returns to the application
    name. Headless leg: the name travels shell-side only — a source pin
    on the shell's title call, and on the page receiving no path for it
    (no `document.title` write carrying the file name). The live title
    readings are the owner-run step, last stage.

- **FR-028 (document navigation keys).** WHILE a document is displayed,
  the standard navigation keys SHALL act on the document — **Home**,
  **End**, **PageUp**, **PageDown**, and the direct-to-edge pair
  **Ctrl+Home / Ctrl+End** — so the paging reflex reaches content
  instead of falling into whatever the webview happens to do:
  - **Edge keys:** Home (Ctrl+Home) SHALL move the view to the
    document's beginning and End (Ctrl+End) to its end, in every layout
    mode — the top/bottom of the infinite flow, the first/last sheet's
    content in the A4 modes.
  - **Page keys, judged per mode:** in Infinite, PageDown / PageUp
    SHALL move the view one screenful forward / back — the browser
    habit; in the A4 modes, PageDown / PageUp SHALL move one SHEET
    forward / back — the sheets the modes create put the reader in the
    paged mental model, where PageDown turns the page (Acrobat's
    habit), and a paged view whose Page key does not turn the page is
    exactly the break this fixes. FR-019's n/m readout follows those
    moves; keeping readout, keys and scroll coherent is FR-019's
    flagged interplay for design.
  - Mechanism — cited, not solved: whether a platform's native
    scrolling already delivers each of these is NATIVE behavior no
    source read decides (this round verified only that our own source
    handles none of these keys — today's behavior is fall-through).
    Where native delivers the ruled outcome, nothing is built; where a
    mode swallows the keys, a frontend keydown handler supplies the
    move (page-side — no crossing, no capability). The guarantee binds
    either way; which path delivered it is recorded, never assumed.
  - Source: O36 (item 8 of the pick — Home/End/PgUp/PgDn, the paging
    reflex; marked (verify) in the review for the native half).
  - Oracle (the probe decides WHETHER code is needed, never WHETHER the
    keys work — owner-run, both layout families): in Infinite, End
    jumps to the document's end and Home back to its start (Ctrl+End /
    Ctrl+Home likewise), PageDown moves one screenful and PageUp
    returns it; switch to DIN A4 portrait — Home lands on the first
    sheet, End on the last, PageDown advances exactly one sheet, PageUp
    retreats one, and FR-019's readout agrees on each landing (n/m
    true to the position); repeat the spot-check in DIN A4 landscape.
    Native fall-through or frontend handler — the observations read the
    same either way, and which one produced them is written down as the
    probe's answer.

- **FR-029 (table of contents).** The MarkdownViewer SHALL provide a
  table-of-contents pane: the open document's headings, in document
  order, with their levels distinguishable, derived from the DISPLAYED
  document; WHEN the user chooses an entry, the view SHALL move to show
  that heading. Three things this requirement fixes:
  - **The variant, stated because the fence hangs on it (item 10):** the
    pane scrolls by **element-view scrolling** — it picks the heading
    ELEMENT out of the presented DOM and moves the view to it — so this
    feature needs **no heading ids and no slugger**: for THIS consumer
    the Scope fence stays exactly shut (the ids that arrive for items
    14/25 do their own work in FR-036 and are deliberately not a
    dependency here — the review's alternative, anchor/id-based
    scrolling, is precisely the variant requirements does NOT adopt for
    the TOC).
  - **Frontend-only:** the pane derives from what is already displayed,
    so it crosses nothing — no message, no capability (the review's
    accounting: the cheapest of the lifts). Where the pane lives (a
    sidebar, a collapsible strip), whether it starts open, and extras
    beyond the floor (an active-entry highlight, say) are design's; the
    floor is headings listed in order, levels visible, choosing one
    moves the view there.
  - **Lifecycle:** the pane follows the displayed document — open or
    switch (FR-001/FR-002) and it re-derives for the new content; a
    document with no headings shows an empty pane, never an error; it
    reads only the displayed document (nothing written — C-003
    stands).
  - Source: O36 (item 10 — the Q-006 lift, authorized by the owner's
    pick; the review's §4 disposition 1 carried: "TOC sidebar → LIFT
    (recommended; COULD, strong)", with its condition met — the
    element-view variant keeps the Scope fence untouched, exactly as
    that disposition required).
  - Oracle: open a fixture with `#`, `##` and `###` headings — the pane
    lists them in document order with levels distinguishable; choose
    the third entry — the view moves so that heading is displayed;
    switch to a second document — the pane re-derives to its headings;
    a heading-less fixture shows an empty pane without error. Headless:
    the pane's derivation reads the presented DOM (source pin: no
    heading-id or slugger dependency for this feature — it selects
    elements, not ids); the live open/choose legs are owner-run, last
    stage.

- **FR-030 (recently opened documents).** The File menu SHALL carry the
  recently opened documents, and choosing an entry SHALL open that
  document again. The floor:
  - **Order and shape:** most-recent-first; one entry per path — a
    re-open moves that path to the front, and no path appears twice;
    the list is BOUNDED (design picks the cap — a fixed small bound is
    the requirement, and this document invents no number for it); with
    no documents opened yet the list is empty (shown as empty or
    omitted, design's choice — never an error).
  - **Opening:** an entry opens its document through FR-001's own
    pipeline — same rendering, same watch, same envelopes (no second
    open path, no new budget); IF an entry's file has since become
    unavailable, THEN FR-006 applies unchanged — visible error, app
    responsive, never a crash, never a silent nothing (the entry's
    subsequent fate — dropped or kept — is design's, stated there).
  - **Where it lives:** shell-side end to end — the File menu is the
    shell's and the paths are the shell's — no crossing, no capability,
    zero messages; persistence across relaunch is FR-025's widening
    (paths only, never content), cited there, not restated here.
  - Source: O36 (item 11 — the Q-006 lift, authorized by the owner's
    pick; the review's §4 disposition 3 carried: "Recent-files list →
    LIFT (recommended; COULD, medium)").
  - Oracle: open three documents in sequence — the File menu's recent
    list reads, front to back, the last, the second-then-last, the
    first; re-open the oldest — it moves to the front and still appears
    once; choose an entry in a RELAUNCHED application — that document
    opens rendered and watched (FR-025's persistence leg); point an
    entry at a file renamed away — FR-006's visible error, the window
    responsive, nothing crashes. Headless: the store records paths only
    (a source pin: no content field) and the menu construction builds
    the list; the live click-through legs are owner-run, last stage.

- **FR-031 (back to the previously displayed document) - AMENDED per tab
  by FR-045/O47 (2026-12-13): the history is EACH TAB's own (a back and a
  forward stack per tab; this block's "SESSION's navigation chain"
  wording reads per tab from FR-045 on).** The File menu
  SHALL carry a **Back** entry: WHEN the user chooses it after this
  session has displayed more than one document, the MarkdownViewer
  SHALL display the previously displayed document — one step per
  choose, walking the session's document history backwards. Judged
  here, each rule stated:
  - **History depth:** the SESSION's navigation chain, in memory —
    every document open (FR-001's routes and FR-022's link-follows)
    pushes the document being left onto the history; Back pops one
    step. Full session depth, not one level (the reading loop the
    review names — follow a link, come back — may repeat); the history
    is session state and does NOT join FR-025's remembered set (a
    relaunch starts with no history — nothing in the pick asks for a
    persisted history). WHEN nothing is left to step back to, Back
    SHALL be inert — no error, no blank view, nothing moves (disabled
    or no-op, design's choice).
  - **Back re-runs the open path (restated by O41).** *Superseded,
    quoted old → new:* "Replaces, never stacks (judged against FR-002):
    every Back step IS an FR-002 switch — the current document is replaced
    wholesale and the watch re-arms on the step's path (the same rule any
    open follows); exactly one document stays on screen; no tabs, no second
    view, nothing multi-document enters — Back is temporal memory, not a
    second document, and FR-002's replace-never-merge stays untouched."
    *New (from here on):* every Back step re-runs the open path shell-side
    under FR-002 as amended: the step's document opens as the NEW ACTIVE
    TAB — or its EXISTING tab activates when it is still open (the dedupe
    rule) — while the document being left stays open in its own tab with
    its watch running; exactly one document stays on screen (the active
    tab's), and no second window ever opens. Back itself releases no watch
    (only a tab close or an in-tab link navigation does — FR-038(a)).
  - **Shell-side, zero crossing:** the history lives where the paths
    live (the shell), and a Back step re-runs the open path shell-side
    — the same class as File → Reload's shell-side re-read (the
    review's fenceless menu route, adopted): no message, no capability.
  - **Interactions:** a stepped-back-to document that no longer reads
    shows FR-006's visible error (a stale entry never fails
    silently); Back and the recent list (FR-030) are distinct
    affordances — back is "where was I", recent is "where have I
    been" — and either may follow the other; closing (FR-032) does not
    clear the history (that rule lives in FR-032).
  - **The chord — item 13 — GRANTED by architecture (AR-3, T-079,
    `26bbdc2`) and shipped (`8fab1e6`); never granted by this document.**
    The pick also asks for the habit chord **Alt+←** performing exactly
    what File → Back performs. That chord is a frontend keydown that
    must reach the shell with a request the closed set of seven
    messages does not carry — a bare frontend→shell "back" request
    would be an EIGHTH message, and the count is architecture's grant to
    move, not requirements'. THAT IS DONE: **AR-3 (T-079, `26bbdc2`)
    granted both of O36's pending chord asks in one round, five →
    seven**, adding the field-less `back` (the sixth) beside AR-1's
    fifth `OpenDialog`, and the implementation (`8fab1e6`) ships it —
    the bridge's `Alt+←` arm emits `"back"` (`frontend/bridge/bridge.ts`,
    `Alt+ArrowLeft` → `"back"`), the shell dispatches it into the SAME
    `open_back` implementation File → Back runs, and the menu entry
    carries the chord text. *Superseded, quoted old → new — the
    pre-grant wording this paragraph carried until AR-3:* "**The chord —
    item 13 — PENDING ARCHITECTURE, NOT granted here.** … would be a
    SIXTH message, and five→six is architecture's grant to make, not
    requirements'. Recorded therefore as **PENDING** … until that grant
    no chord ships by slip: no message is added here, none is silently
    reused, no hack stands in." *New (from here on):* the no-slip rule
    STANDS, re-keyed to the granted set — nothing ships but the granted
    pair, no message is added beyond the seven, none is silently reused,
    no hack stands in. The menu route above ships regardless — it is
    fenceless and complete on its own. The same honesty reaches the
    label: Back's menu entry NOW carries the chord text **Alt+←**,
    because the chord exists — FR-017's label rule shows routes that
    are, never routes that are pending, and the label↔arm truth pin is
    the pair: a label chord with no shipping arm fails, and an arm no
    label shows fails FR-017's visibility rule.
  - Source: O36 (items 12 and 13 of the pick — the back menu route, and
    the back chord whose grant this requirement recorded as pending at
    T-075 and which AR-3 granted at T-079).
  - Oracle: open A, then B (or follow a local link from A to B) — File
    → Back — A is displayed again, and a disk edit to A afterwards
    refreshes into the view (the watch re-armed by the step); Back
    again — inert (A stays, no error, nothing moves); with only one
    document ever opened — Back inert from the start. Headless: the
    history record lives shell-side (source pin: no history field in
    any message payload — no crossing) and the menu construction
    declares Back carrying **Alt+←**; plus the post-grant pins — a
    frontend key arm DOES claim Alt+← (the bridge's `Alt+ArrowLeft` arm
    emitting `back`), label and arm present TOGETHER (the label↔arm
    truth: either alone fails), and the contract carries exactly SEVEN
    messages (an EIGHTH would fail this pin; "exactly five" was the
    pre-AR-3 figure). The live menu legs are owner-run, last stage.

- **FR-032 (close the active tab's document — restated per tab by O41).**
  TWO routes, ONE ruling: **Ctrl+W**
  and **File → Close** SHALL both do exactly the same thing — WHEN
  either is invoked while a document is displayed, the MarkdownViewer
  SHALL close the ACTIVE TAB's document — where further tabs remain,
  the next tab's document becomes the displayed one (the view is NOT
  emptied); where the closed tab was the last, the view returns to the
  empty state — with the WINDOW staying open either way. *Amended by
  O41, quoted old → new:* "SHALL close the DOCUMENT and return the view
  to the empty state" — closing now closes the ACTIVE TAB and the empty
  state follows only when no tab remains; the single-tab reading below
  is unchanged. The ruling (the review left it open —
  "window vs back-to-empty-view"; requirements decides once, and both
  rows follow this one ruling):
  - **Close = the document closes, the window stays.** This is the
    common-viewer reading of the habit the pick names (Ctrl+W closes
    the DOCUMENT), it reuses a state the application already has (the
    empty view is what every no-file launch already shows — no new
    state invented), and it makes File → Close a real affordance:
    quitting is already served universally by the OS chrome (the
    title-bar X / Alt+F4 — the review's own tiering: Exit needs
    nothing from us), while dismissing the current document is the
    reflex with no route today. *Amended by O43 - quoted old: "quitting is
    already served universally by the OS chrome (the title-bar X / Alt+F4 -
    the review's own tiering: Exit needs nothing from us)". The OS chrome
    remains AND an explicit **File → Exit** joins the menu (FR-040):
    quitting is now a first-class route of its own, and this ruling's
    ACTUAL subject stands untouched - Close = the document, never the
    window: Close keeps ruling the document, Exit keeps quitting the
    application, and the two are distinct affordances that both exist.
    The window-close reading is the
    alternative, refused ON THE RECORD: under it, Ctrl+W would only
    duplicate the OS's quit and File → Close would become a redundant
    second Exit entry — building the redundant route and losing the
    missing one.
  - **The aftermath, stated:** where the closed tab was the last, the view
    shows the empty state; where another tab remains, that tab's document
    shows instead and the title names ITS file (FR-027) — O41's
    amendment; the
    file watch on the closed path is RELEASED — a change to the closed
    file must NOT resurrect it into the view (the strongest observable
    of "closed"); with the last tab closed, the title returns to the
    application name (FR-027);
    nothing is written (C-003 stands); the history (FR-031) survives —
    closing is display state, not memory, so Back from the empty view
    re-opens the most recent history entry; relaunch after closing is
    an ordinary no-file launch (no "closed" flag persists — FR-025's
    set does not grow).
  - **Mechanisms — cited, not solved, with the fence price stated
    honestly.** File → Close is shell-side: the shell clears the
    document state and returns the view to empty through the existing
    shell→webview message class (an empty re-present — zero new
    messages, zero capabilities; how the empty payload is spelled is
    design's shape question inside the contract). Ctrl+W is a frontend
    keydown chord (the proven class), and reaching the shell to close
    is a request the closed seven do not carry on their own: exactly as
    with item 13's chord, that is an architecture-shaped ask — a
    frontend→shell close request beyond the seven, an EIGHTH. It was
    RECORDED HERE, NOT GRANTED HERE, asked in the same architecture
    round item 13's chord asked for — and THAT GRANT HAS SINCE LANDED:
    **AR-3 (T-079, `26bbdc2`) granted it as the seventh field-less
    variant `CloseDocument` (wire `close_document`)**, five → seven in
    one round covering both asks, and the implementation (`8fab1e6`)
    ships it: the bridge's `Ctrl+W` arm emits `"close_document"`
    (`frontend/bridge/bridge.ts`) and the shell dispatches it into the
    SAME `pipeline::close_document` implementation File → Close runs —
    "TWO routes, ONE ruling" holds because both routes are one
    function. *Superseded, quoted old → new:* "RECORDED HERE, NOT
    GRANTED … what ships fenceless first is the menu route; what may
    not ship by slip is the chord … BOTH pending, neither assumed."
    *New (from here on):* both the menu route and the chord ship, and
    the no-slip rule keeps its teeth — NOTHING ships but the granted
    pair (the seventh message and its arm; item 13's sixth beside it):
    no message beyond the seven, no silent reuse, no hack. The SEMANTICS
    ruling above is untouched by the grant — if architecture had routed
    the chord through the window's own close API, that would have changed
    the ruling and come back to requirements first; it did not: the
    granted arm closes the DOCUMENT and keeps the window, exactly as
    ruled. This ruling stands until an owner round or an accepted review
    changes it, never a silent implementation choice.
  - Source: O36 (items 21 and 23 of the pick — Ctrl+W and File →
    Close, one ruling for both).
  - Oracle: with a document displayed (and it is the only tab), open the
    File menu and choose
    Close — the view returns to the empty state, the window stays
    open, the title shows the application name (FR-027); with TWO tabs and
    the active one closed (O41), the other tab's document is displayed and
    its file's name shows in the title — never the empty state; edit the
    just-closed file on disk — the view does NOT resurrect it (the
    watch was released — no refresh into a closed document); with the
    empty view afterwards — Back (FR-031) re-opens the last history
    entry if there was one, and File → Open works as always; close with
    no document open — inert (nothing to close, no error). Headless:
    the menu construction declares Close carrying **Ctrl+W**, the
    shell's close arm
    re-presents empty inside the existing message class (no message
    beyond the seven — the seven-message pin still holds), and Ctrl+W's
    chord arm is PRESENT and dispatches into the SAME implementation
    File → Close runs (the post-grant pin, the mirror of FR-031's —
    arm and label together; an EIGHTH message fails it). The live legs
    are owner-run, last stage.

- **FR-033 (document properties).** The File menu SHALL carry a
  **Properties** entry: WHEN the user chooses it while a document is
  displayed, the MarkdownViewer SHALL show a dialog with that
  document's identifying facts — **file name, file size, and
  last-modified time** — read from the file on disk. Judged here:
  placement is File, the conventional home for document properties; the
  dialog is SHELL-side, exactly like About (the established
  zero-crossing pattern — a native message dialog handled shell-side,
  crossing nothing: the shell already holds the path and reads the
  file's metadata itself); and THE PATH BOUNDARY HOLDS - whatever of
  the path appears (at minimum the file name) is shown BY THE SHELL
  and never crosses to the page (the payload's no-path rule keeps paths
  in the shell; requirements requires name, size and modified, and
  does not require the full path to be displayed) - AMENDED BY O42,
  bounded, quoted old: "shown BY THE SHELL and never crosses to the
  page" now holds for EVERY payload EXCEPT the one display FR-039
  grants (the tab-hover tooltip's full-path text; WHICH field carries
  it and with what guards - display-only, never stored - is
  ARCHITECTURE's grant, cited not solved). History, `tab_action`
  ordinals, this dialog and every storage key stay pathless exactly as
  before. Formatting -
  human-readable size, timestamp format — is design's; accuracy against
  the file on disk is the requirement. WITH NO DOCUMENT displayed there
  are no properties to show: the entry is inert there (disabled or
  no-op, design's choice — never an error dialog about a file that
  is not open). The dialog reads only (C-003 stands).
  - Source: O36 (item 16 of the pick).
  - Oracle: with fixture B displayed, open File → Properties — the
    dialog shows B's exact file name, a size equal to the file's byte
    size, and a modified time matching what the filesystem reports
    (headless leg: the dialog's source reads file metadata shell-side
    with no path or metadata written into any message payload (the
    no-path pin, bounded by FR-039: the tab-tooltip display field is
    the ONE payload exception; the dialog itself writes none); the
    dialog reading itself is owner-run); with no document open — no
    dialog appears, no error. Owner-run legs, last stage.

- **FR-034 (the keyboard-shortcuts help).** The Help menu SHALL carry a
  **Keyboard Shortcuts** entry beside About: WHEN the user chooses it,
  the MarkdownViewer SHALL display a static dialog listing the
  keyboard routes this document requires — at least: Ctrl+O (open),
  Ctrl+F (find), F3 / Ctrl+G (find repeat), F11 / Ctrl+Cmd+F and Esc
  (fullscreen and its find-first rule), Ctrl++ / Ctrl+- / Ctrl+0 and
  Ctrl+wheel (zoom), Ctrl+P (print), Ctrl+R / F5 (reload), Alt+← (Back)
  and Ctrl+W (close the document) — the pair AR-3 granted at T-079,
  required here from that grant on — and the
  navigation keys (Home / End / PageUp / PageDown / Ctrl+Home /
  Ctrl+End). Two floors, both binding — completeness and truth:
  **completeness** — every working keyboard route this document
  requires is listed (this dialog is the discoverability home FR-017's
  label rule points to: the labels show what menus carry, this carries
  the rest, including the rules no label can hold); **truth** — the
  dialog lists only routes that ACT in this build: a chord whose
  architecture grant is still pending is NOT
  advertised until it exists — a shortcuts list that lies is worse
  than a short one, and the entry grows when the grants land. THAT
  GROWTH HAS HAPPENED: the pair this text withheld pre-grant (Ctrl+W,
  Alt+←) is listed now, because **AR-3 (T-079, `26bbdc2`) granted both
  and `8fab1e6` ships both** — the completeness floor above carries them
  too, and it contains no pending chord because none is left to
  withhold. This is FR-017's companion requirement, stated as
  such: same menu-structure class, same zero-crossing route — a
  shell-side static dialog of the About pattern ("an arm that crosses
  nothing at all"), static text, no page involvement. Whether the
  dialog also names the mouse routes (TOC, context menu, drag) is
  design's option above the floor; wording and layout are design's.
  - Source: O36 (item 17 of the pick — the review's Help-row COULD:
    the chord set "is otherwise undiscoverable").
  - Oracle: headless — the menu source declares Help → Keyboard
    Shortcuts, and the dialog's static content covers every chord
    named in the floor list (a source check enumerating listed chords
    against this list; a listed chord with no shipping arm
    is a FAILURE, the truth floor pinned — the post-grant teeth: the
    granted Alt+← and Ctrl+W lines are listed, so a dead one of THOSE
    fails it too);
    owner-run — open Help → Keyboard Shortcuts in the live
    application: the dialog appears with the routes listed, spot-check
    two listed chords (Ctrl+F, F11) and confirm each does what the
    listing claims; the entry works with no document open as well.

- **FR-035 (fit-width — an additional reading-measure toggle).** WHEN
  the user invokes the fit-width toggle (a View-menu entry — FR-017's
  required route, the only route this pick asks for), the MarkdownViewer
  SHALL switch the INFINITE mode's content width between the
  window-width default and a fit-width reading measure; invoking it
  again SHALL restore the default. Judged against O26, each judgment
  stated:
  - **(a) O26's rule stays the DEFAULT, untouched.** "Infinite uses the
    size of the window" remains what every launch shows; fit-width is
    an additional option the reader opts INTO — never a replacement.
    The no-cap width was the owner's own decision, so this toggle adds
    BESIDE it rather than silently overturning it (the review's
    condition, adopted: an owner-preferenceable default is not changed
    by a new feature).
  - **(b) The observable.** With the toggle ON, infinite-mode content
    lays out at a bounded reading measure — long prose lines stop
    running the full width of a wide monitor (the readability need
    this row names); with it OFF (the default, and after every
    relaunch) the width follows the window exactly as O26 ruled. The
    two states are distinguishable and round-trip cleanly.
  - **(c) Scope: infinite only.** The A4 modes keep FR-019's sheet
    geometry byte-for-byte — a sheet is A4 (210 × 297 mm), no reading
    measure enters it, and this toggle changes nothing there.
  - **(d) Session-only.** FR-025's remembered set does not grow for
    this (the pick asks no persistence): a relaunch starts at O26's
    default.
  - **(e) Frontend-only.** A width treatment in the page — no message,
    no capability. The exact measure (a value, a proportion) and any
    mark on the entry are design's.
  - Source: O36 (item 18 — judged vs O26 per the pick's note: the
    window-width default stays, the toggle is additive).
  - Oracle: in a wide window with infinite mode, the content's width
    follows the window (O26's default leg — unchanged); choose View →
    Fit Width — the content re-lays out at a bounded measure (line
    length observably under the window width, no content lost or
    clipped); choose it again — the window-width default returns (the
    round trip is clean); switch to DIN A4 — the sheets still measure
    210 mm / 297 mm at default zoom as FR-019 pins (no fit-width in
    the A4 modes — absence observed); relaunch — the default is active
    (session-only). Headless: the toggle's handler exists in the page
    source and no store key exists for it (the session-only pin); the
    live legs are owner-run, last stage.

- **FR-036 (heading ids, and the two affordances that need them).**
  THE SCOPE-FENCE LIFT, recorded the way the fence demands: the
  renderer SHALL emit a **stable, unique id on every heading** — the
  slugger-derived anchor id markdown platforms use (kebab-case of the
  heading text, duplicates disambiguated rather than overwritten; the
  exact slug function design's, per the common idiom) — lifting the
  deferred line exactly where O36's pick needs it. THE ONE CONSUMER
  STATEMENT (the review's §4 disposition 4, quoted in full: "Scope
  fence (heading ids / slugger) → lift ONLY bundled with C2 (TOC-scroll)
  or D8 (copy-heading-link) — both rows die without it; either alone is
  an M-effort round. State in the O-entry which consumer justifies
  it"): **the consumers that justify this lift are exactly two — item
  14, copy-heading-link, and item 25, go-to-heading** — both die
  without ids, and both are picked; the table of contents (item 10) is
  deliberately NOT among them — FR-029 adopts element-view scrolling
  precisely so the fence need not open for it. Nothing else on the
  deferred list moves: the fence lifts for heading ids and the slugger,
  for these two consumers only; every other deferred entry stays
  behind it (the Scope paragraph says so). Two affordances ride the
  ids:
  - **Copy heading link (item 14).** WHEN the user invokes the
    copy-heading-link affordance on a heading, the MarkdownViewer SHALL
    place that heading's permalink fragment on the clipboard — the
    `#…` anchor reference that pastes back into a Markdown document as
    an in-page link to the heading (the markdown-platform sharing
    habit). Payload judged: the ANCHOR REFERENCE itself — not a
    `file://` URL, not a fabricated http URL (this viewer is offline
    and single-document; the reference is the reusable payload for a
    markdown author — the same reuse reasoning FR-013(iii) applies to
    formulas). The affordance's shape — a corner control beside the
    diagram/formula copy buttons, or the context-menu entry — is
    design's; the copy rides the clipboard message that already
    exists: no new message, no capability.
  - **Go-to-heading (item 25).** WHEN the user invokes go-to-heading
    and chooses a heading from the document's heading set, the view
    SHALL move to display that heading — the direct jump for long
    documents (the outline-jump habit). The surface is design's,
    flagged honestly so FR-017's completeness claim stays true: it may
    live inside FR-029's pane (a picker/filter over its entries — the
    review's "prefer solving via the TOC" route), as its own
    page-side control, or as a menu entry — in the last case that
    entry joins FR-017's enumerated set (flagged here, not slipped in).
    The jump itself is page-side: scroll to the id's target in the
    displayed document — no crossing.
  - **The consequences OF the ids, stated where they land:** FR-022's
    anchor rule activates its scroll half by its own terms (updated
    there, old → new); the zero-regression bases are unaffected (ids
    are neither A4 furniture nor a width change); and every stale
    claim this lift touches is re-derived IN THIS SAME ROUND —
    FR-022's "the renderer emits no heading ids" text and AC-027's
    deferred leg are already rewritten above, never left contradicting
    this requirement.
  - Source: O36 (items 14 and 25 — the Scope-fence lift, bundled per
    the review's §4 disposition 4 quoted above).
  - Oracle: a fixture whose headings include a duplicate title (two
    "Setup" headings) — every heading carries a unique id (the second
    slug disambiguated, not overwritten); invoke copy-heading-link on
    the first "Setup" heading — the clipboard holds the exact `#…`
    fragment matching the id the renderer emitted for it (compared
    headlessly against the emitted id); invoke go-to-heading and
    choose a deeply placed heading — the view moves to display it
    (owner-run); and FR-022's activated half — a document carrying
    `[x](#setup)` clicked: the view scrolls to the Setup heading with
    no navigation, no re-read, no re-render (AC-027's updated leg).
    Headless: slugger/id emission present in the render path (source
    pin) and the clipboard write riding the existing message (the
    contract still carries exactly seven — the pin holds).

- **FR-037 (command-line signature).** WHEN MarkdownViewer is started with a
  switch-shaped argument, the outcome SHALL be decided by the **first such
  argument, wherever it appears in the command line**, and SHALL match the
  operating system's customary signatures:
  - `--help`, `-h`, `/?` — plus the Windows-typical `-?`, `/help` and bare
    `?` forms, matched case-insensitively — → the usage text is written to
    **standard output** and the process exits with code **0**;
  - `--version`, `-v` → one version line (`MarkdownViewer <version>`) is
    written to **standard output** and the process exits with code **0**;
  - any other switch-shaped argument → one line **naming that switch** plus a
    usage hint is written to **standard error** (nothing to stdout) and the
    process exits with code **2** — the command line's own "this invocation
    is wrong" code.
  In all three cases **no window opens**: a text command ends the process at
  the command line, and WHEN one is issued while an instance is already
  running the new process SHALL answer locally and exit — a switch is never
  forwarded to the running instance. A file argument does not save a typo:
  the first switch-shaped token decides even when file arguments precede it
  (`foo.md --bogus` is the usage error, no window), and where several
  switches appear the first one wins (`--help --bogus` answers help).
  WHEN the command line carries **no switch**, the file arguments fall to
  FR-011 (open that file) and FR-002 (the first file wins, the extras are
  named on stderr); WHEN it carries **no arguments at all**, the plain window
  SHALL open with no document — never a usage error.
  - Source: O39 — "also, that the signature of the commands are exepcted and typical for an operating system"
    (the signature set, the stdout/stderr split, exit 0 / 0 / non-zero,
    "never a silent GUI window opening for a typo'd flag", "no arguments →
    the plain window"); O38 — "also, command line should be possible e.h. MarkdownViewer foo.md"
    (the no-switch routes this requirement's switch rule must not disturb).
  - Oracle: (headless) the pure intake decision, unit by unit — every
    signature above decides its own outcome case-insensitively; the first
    switch-shaped token decides wherever it sits; an unknown switch decides
    the usage error *naming that argument*; exit codes read 0 / 0 / 2; help
    and the version line target stdout while the usage error targets stderr;
    no switch → the file arguments in order; no argument → the plain window.
    (owner-run, the executable is never agent-run — the real process's
    streams and codes are read by the owner): `MarkdownViewer --help` writes
    the usage to stdout and exits 0 with no window (spot-check `-h` and `?`),
    `MarkdownViewer --version` writes one line and exits 0, `MarkdownViewer
    --bogus` writes the switch-naming error plus the usage hint to stderr and
    exits 2 with no window (redirected forms and `%ERRORLEVEL%` /
    `$LASTEXITCODE` read by the owner), and with an instance already running
    `MarkdownViewer --help` still prints locally and exits 0.

- **FR-038 (tabs — several documents in one window).** The MarkdownViewer
  SHALL display its open documents as **tabs** in the ONE existing window:
  a tab strip lists every open document by file name, the active tab's
  document is what the view renders, and the reader activates a tab to
  switch documents. This requirement states what tabs must deliver; HOW
  the strip and the tab state are built is design's, and WHICH tab
  commands may cross the shell↔webview boundary is architecture's to
  grant — priced here, never granted here (requirements states what).
  - **One window; parallel windows stay unrequested (architecture's line,
    answered).** Tabs add no window: exactly one window exists (FR-011's
    launches, FR-002's warm case, "no second window"). Architecture's
    recorded line — "If parallel windows are ever wanted, that is a new
    requirement, not a hidden behavior" — is answered BY this requirement
    for tabs only; parallel windows remain NOT requested, that line
    unchanged. T-071's NICE-NOT-FIT disposition for "tabs and windows" is
    superseded by O41's lift for TABS (cited here; the rest of that set
    stays out — Scope above).
  - **(a) Per-tab state.** Each tab SHALL carry its own document state:
    its path, its OWN file watch (every open tab's file is watched; a
    change to one file refreshes THAT tab — background tabs included —
    and never changes which tab is active), and its own scroll/read
    position for the session. History is NOT per tab: FR-031's chain
    stays SESSION-level — a Back step may land on a document open in
    another tab (activating that tab) or one no longer open (opening it
    as a tab), while clicks between tabs push no history (only opens and
    link-follows push, per FR-031). Closing a tab SHALL release
    that path's watch (FR-032's per-tab observable: edit the closed file —
    nothing resurrects — while the remaining tabs' watches keep working);
    an in-tab link navigation switches THAT tab's watch only (FR-022).
  - **(b) Persistence scope — the five-kind fence does NOT widen.**
    FR-025's remembered set stays exactly FIVE kinds, each kind's scope
    now explicit: skin, zoom and layout are APP-level (one value each,
    exactly as FR-025 restores them — one window, one reading session);
    the recent-files list is APP-level (one path list, paths only); the
    reading position is PER DOCUMENT (already content-hash keyed, so each
    tab's document keeps its own position with NO new record kind). The
    SET OF OPEN TABS is session state and SHALL NOT persist: a relaunch
    is an ordinary launch (empty view, or FR-011's single association
    file; FR-025's five kinds restore as written) — no sixth kind, no
    "restore my tabs" behavior.
  - **(c) Two placement rules — opens versus navigation — stated once for
    every route.** OPENS (bringing a document in) produce a NEW ACTIVE TAB
    and never discard the displayed document: File → Open and Ctrl+O
    (FR-001); drag-and-drop (FR-015 — its "a drop is a switch under
    FR-002" clause now reads as this tab-open rule); the recent-files list
    (FR-030); the OS association and path launches (FR-011); and the warm
    second-instance forward (FR-002's clause). NAVIGATION (moving through
    documents the reader is already reading) stays in the ACTIVE TAB — the
    browser habit, and FR-031's push: a local document link (FR-022)
    replaces the active tab's document in place. Two exceptions and two
    actives, each stated: opening a path already open in a tab ACTIVATES
    that tab (no duplicate — FR-002's clause); multi-file argv stays
    FIRST-WINS with the extras reported on stderr (unchanged by O41 —
    O38's shipped policy, quoted in FR-002); Back (FR-031) re-runs the open
    path over the session history (the step's document becomes the active
    tab, or its existing tab activates); Close (FR-032) closes the active
    tab. No route opens a second window, ever.
  - **(d) Scope: what is per-tab, what is app-level.** ACTIVE-TAB scoped:
    print (FR-020 prints the active tab's document), find (FR-012
    searches the active tab's document only), reload (FR-021 re-reads
    the active tab's file), Properties (FR-033), the table of contents
    (FR-029), and copy (FR-013 — within the active document). APP-level:
    skins (FR-014/FR-017), layout (FR-019/FR-024), zoom (FR-018 — one
    value, as FR-025 restores it), fullscreen (FR-016 — a window state),
    and the recent-files list (FR-030).
  - **Prices handed downstream (never granted here).** Tab commands that
    need to reach the shell (a strip-driven activate or close, if design
    routes them that way) MAY grow the seven-message set — PRICED here;
    architecture grants (its closed-set pin is architecture's to move,
    never this document's), and an ungranted eighth message FAILS the
    pin. No capability entry is requested (the two-entry floor stands);
    no network (Q-003) and no file write (C-003 — tabs are display
    state). NO new performance number: a tab switch re-displays an
    already-presented document, and the existing NFR-PERF envelopes
    govern every open and re-render as written (this round introduces no
    new number — the NFR preamble's non-regression rule carries it).
  - Source: O41 — "put on the roadmap, do not implement now: tabs in the
    MarkdownViewer" (2026-11-30), lifted by "implement the mentioned
    features and als fix issues if discovered" (2026-12-01).
  - Oracle: open A, then B — two tabs, B active, A still open and
    selectable; switch tabs — each shows its own document with its scroll
    position retained, and find/print act on the ACTIVE tab only (plant
    a term in A, switch away and back — the match count belongs to
    A when A is active); edit a background tab's file on disk — that
    tab's document refreshes and the active tab does not change; Ctrl+W
    with two tabs — the other tab's document shows (never the empty
    view) and the closed path's watch is released (edit it — no
    resurrection, while the remaining tab still refreshes on its own
    change); open a path already open — the existing tab activates (no
    duplicate tab); with a stored skin/zoom/layout and tabs closed,
    relaunch — the three restore, the tab set does not (still five
    kinds). Headless legs: the route unit (each open route yields
    tab-open; a repeat path yields activate-existing; argv first-wins
    unchanged), the persistence pin (the store's remembered set still
    counts exactly FIVE kinds), and the message pin (seven messages —
    or an architecture grant recorded verbatim before any eighth
    exists). Owner-run legs live, last stage — nothing launched before
    it.

- **FR-039 (tab hover tooltip: the file's full path).** WHILE an open tab
  is displayed in the strip, WHEN the user hovers the pointer over that
  tab, the MarkdownViewer SHALL display that tab's document's FULL PATH as
  a popup (a tooltip) for as long as the pointer rests on it. Judged here:
  - the popup is the strip entry's NATIVE hover tooltip — the browser-tab
    habit (no click, no action, no dismiss control; pointer placement
    governs it entirely);
  - it shows PATH TEXT only — nothing is written, nothing is keyed, and
    the page still never stores a path (FR-025's store rule stands
    byte-for-byte: this is display, not state);
  - it exists for EVERY open tab, active or background, showing the full
    path of that tab's document as the operating system presents it;
  - WHICH payload field carries the path, and the guards on that single
    crossing (display-only, never stored, never keyed — while history,
    `tab_action` ordinals and every storage key stay pathless), are
    ARCHITECTURE's grant: FR-033's boundary above is amended to its
    bounded form here, its SHAPE granted there. The tooltip's mechanism
    (the attribute, its rendering) is design's.
  - Source: O42 — "New feature: when i hover over the tab, the full path
    of the file should be displayed in a popup." (2026-12-01).
  - Oracle: owner-run (the executable is never agent-run) — open a
    document from a NESTED folder (a `readme.md` inside `docs/notes/`),
    hover its tab → the popup shows the COMPLETE path, directory + file
    name; hover each other open tab → each shows its own; move the
    pointer away → the popup leaves with the hover. Headless legs named
    for the test stage: a source pin (the strip entry's tooltip text is
    filled from the payload's per-tab path field), the mirror round-trip
    of that field (a non-string fails closed), and FR-033's bounded
    boundary grepped as written. The hover legs are the owner's, last
    stage.

- **FR-040 (quit the application).** WHEN the user chooses **File → Exit**,
  the MarkdownViewer SHALL quit: the process exits cleanly (exit code 0)
  and the window closes with it. Judged here:
  - Exit is the APPLICATION route; File → Close (FR-032) stays the
    DOCUMENT route — two distinct affordances that now both exist, and
    FR-032's ruling is untouched in its own terms (Close never quits);
  - the entry carries NO chord text (Alt+F4 remains the operating system's
    quit chord — the label is plain text, the no-accelerator rule
    unchanged) and it sits at the File menu's end after a separator (the
    convention every native menu follows);
  - it is ALWAYS enabled (nothing document-state gates a quit);
  - nothing is written by quitting (C-003 stands — the view-settings
    record's writes already happened at their own seams; exit adds none);
  - the exit arm is SHELL-side (a menu arm, like every File route): no
    message, no capability, no dependency, no network — and the exact
    call is design's.
  - Source: O43 — "In the Menu, File - Exit is missing." (2026-12-01).
  - Oracle: owner-run (the executable is never agent-run) — choose
    File → Exit → the window closes and the process ends (a clean exit,
    nothing left running); with no document open the entry still quits
    (it is not document-gated); an open document + unsaved-everything
    rule: quitting never writes (C-003) — the view-settings record was
    already written at its own seam. Headless legs named for the test
    stage: the menu declares the Exit leaf (id + label, no chord text)
    and the arm routes to the exit call; no new message, no capability
    entry, no dependency (the greps the gate already runs).

- **FR-041 (render document images).** WHEN a displayed document contains
  an image reference (Markdown `![alt](target)`), the MarkdownViewer SHALL
  render the image in place. Judged here:
  - LOCAL targets (relative to the document's directory, and absolute-local
    paths) render ALWAYS, through the shell-mediated route ARCHITECTURE
    grants: the shell resolves the target against the open document and
    serves it to the page read-only - the page never learns the document's
    path (the no-path rule as AR-5/AR-6 bound it), and the route serves
    files from the open document's tree ONLY (a traversal outside it fails
    closed).
  - a missing or unreadable local image shows its alt text / a visible
    broken affordance - never silent, never a crash (FR-006's spirit at
    resource scale);
  - REMOTE targets (http/https) follow FR-042's security setting (blocked
    by default);
  - nothing is written (C-003), no document-relative path is stored
    anywhere (the reading-position store's rule stands), and the route
    serves images/files only.
  - Source: O44 (2026-12-01) - the images question ("what is images
    doing?") and the follow-up ("lets add it").
  - Oracle: owner-run - a document beside its image renders the image in
    place; a missing image shows the alt/broken affordance; a traversal
    attempt (../outside.png) shows nothing and loads nothing. Headless
    legs named for the test stage: the route serves document-scoped files
    only (a traversal attempt outside the document tree fails closed), the
    payload/mirror carry the field, and no path leaks into any store.
- **FR-042 (the remote-content security setting).** The MarkdownViewer
  SHALL carry a user-facing security setting for REMOTE image content:
  - ENABLED (the DELIVERY DEFAULT - secure by default): remote images
    (http/https targets) SHALL NOT be fetched; each shows a visible
    blocked-affordance instead (its alt text + the blocked mark), and no
    network request for it is made;
  - WHEN the user disables the setting, remote images SHALL render,
    loaded through the viewer's own image-loading path (the carrier is
    ARCHITECTURE's, amended AR-6a: the OS webview's network stack carries
    the fetch - images are data, and no script can ever execute from
    image content); the IMAGES-ONLY scope stands;
  - the setting is REMEMBERED across relaunch - FR-025's remembered set
    widens from five kinds to SIX (the widening stated: old -> new,
    "beyond exactly FIVE kinds" -> "beyond exactly SIX kinds", the new
    kind = the remote-content choice);
  - the UX home (menu placement, wording) is DESIGN's; the fetcher's
    mechanics are ARCHITECTURE's grant (prices stated: images only,
    capped, shell-mediated - AMENDED BY AR-6a: NO HTTP crate - the
    carrier is the OS webview's stack, the page enforces the default
    block; no script, no capability growth beyond what
    the route needs - none today);
  - IMAGES ONLY: no script, style, frame, font or document is ever
    fetched (the offline constraint's bounded exception; everything else
    stays rejected).
  - Source: O44 — "so, lets add it as a security feature, if disabled,
    remotes are allowed." (2026-12-01).
  - Oracle: owner-run - default launch (setting untouched): a document
    with a remote image shows the blocked indication and no request for
    it is made; toggle off + reload: the remote image renders; toggle on
    + relaunch: blocked again (the choice survived). Headless legs: the
    settings record's sixth key with its default (blocked), the route's
    fail-closed/cap units + the render-surface blocked-marker source
    pin, and the mirror/wire round-trip for the setting's persistence.

- **FR-043 (O45):** Resting the pointer over a hyperlink in the rendered
  document shows the link's target as a popup. The popup text is the
  target AS WRITTEN in the markdown (document-relative links verbatim,
  e.g. `concepts/okr.md`; remote and scheme links verbatim, e.g.
  `https://…`) - never an absolute path (AR-5's no-path bound: the page
  never learns where the document lives); a link the author gave a title
  keeps the author's title. Display only: nothing is fetched, nothing
  stored (C-003).
  - Source: O45 - "feature: when staying over a link, the link url shout
    be shown as a popup." (2026-12-13). AMENDED by O48 (2026-12-13):
    "is it possible, that external links do have a different color
    compared to the local ones?" - YES, granted: EXTERNAL links (scheme-
    carrying: https:, mailto:) render in the skin's distinct external tone
    (a CSS variable per skin; the violet of the palette's own family);
    local (document-relative) links keep the default link color; same-page
    fragments stay default too. Display-only at the present seam - the
    classification uses the marker/scheme split the page already holds;
    nothing is fetched, nothing stored (C-003).
  - Oracle: owner-run - hover a document-relative link: the popup shows
    the markdown target; hover a remote link: the URL; hover a titled
    link: the author's title; no request is made either way. Headless
    leg: the render-surface source pin (the title pass exists, decodes
    the marker target, never overwrites an author title, never sets an
    absolute path).

- **FR-044 (O46):** Over the rendered document, right-click opens the
  VIEWER's context menu - Copy, Select All, and, over a navigable
  document-relative link, **"Open in New Tab"**. The webview engine's own
  menu is replaced there: its link items ("open link in new window") act
  outside the viewer model (owner-reported dead), and its page items
  ("save link as", "more tools") are removed by the owner's word. New-tab
  semantics: the target opens in a NEW tab - the current tab is preserved
  with its own history (FR-038's per-tab model); a target already open
  activates its existing tab (FR-002's dedupe clause). Right-clicks
  outside the rendered document are unchanged.
  - Source: O46 - "feature: for a link, right click, open in new tab.
    similar like in a web browser."; "bug: also, the link is not the html
    file. it is the markdown link."; "bug: link in neuem fenster öffnen
    does not work"; "remove: link speichern unrern not needed-";
    "remove: weieter tools"; "regression: you removed open in new window"
    - answered 2026-12-13: the engine's "open in new window" never worked
    for markdown links (dead surface, the reported bug itself); the owner
    ruled the NEW TAB is the viewer's unit - no multi-window (all
    2026-12-13).
  - Oracle: owner-run - right-click a markdown link: exactly the viewer's
    menu (no engine items); "Open in New Tab" opens the target in a new
    tab (dedupe on an already-open target); the current tab is unchanged;
    right-click selected text: Copy/Select All work. Headless legs:
    links.rs units (the tab-marker form routes to the open-in-new-tab
    pipeline) + the render-surface source pin (the engine menu suppressed
    over the document, the link row shown only over navigable links).

- **FR-022/FR-031 defect disposition (owner-reported 2026-12-13, fixed
  this round, verified by AC-053):** both broken link classes were
  DEFECTS in shipped behavior, not new asks: same-page `#fragment` links
  never scrolled (the shell cancelled the navigation that performs the
  scroll - W13 step 5's platform assumption is wrong on WebView2), and
  document-relative links carrying a fragment (`other.md#section`) never
  opened (the fragment entered the path resolution as literal filename
  bytes). Fixed page-side (fragment jumps) and in the route (fragment
  split) per AR-7/DS-035.

- **FR-045 (O47: per-tab click history - Back AND Forward, the HTML
  browser behavior).** Every tab keeps its OWN click history: a BACK
  stack and a FORWARD stack, session-only, in memory, never persisted
  (FR-025 untouched), never on the wire (no history field in any message
  - the no-path rule, by construction). The BEHAVIOR follows HTML
  browsers (the owner's word): WHEN any navigation opens a different
  document in a tab (FR-001's routes and FR-022's link-follows), the
  document being left is pushed onto THAT tab's back stack and its
  forward stack is CLEARED (the browser's new-branch rule - the old
  forward branch is gone); WHEN the user steps BACK (File > Back, the
  Alt+ArrowLeft chord, or the Back BUTTON), the current document moves to
  the forward stack and the popped entry is displayed (Keep mode -
  stepping never grows the back stack); WHEN the user steps FORWARD
  (File > Forward, the Alt+ArrowRight chord, or the Forward BUTTON), the
  mirror step runs; WHEN the user RELOADS the same document, nothing is
  pushed and nothing is cleared. The stacks belong to the tab: switching
  tabs switches history context (each tab resumes its own); closing a tab
  drops its history (FR-032's "the history survives" clause is RESTATED
  per tab - quote-old: the session-wide chain survives a close; new: a
  tab's history is the tab's own and dies with it; a last-tab close
  leaves nothing to step to). FR-031's History-depth clause is amended to
  the per-tab form (quote-old: "the SESSION's navigation chain"; new:
  each tab's own chain - Back pops that tab's stack). The affordances:
  the File menu's Back/Forward entries (depth-disabled), the
  Alt+ArrowLeft/Alt+ArrowRight chords, and a VISIBLE Back/Forward BUTTON
  pair in the tab-strip chrome (the owner's "more present" decree) -
  always present, disabled at zero depth, acting on the ACTIVE tab; the
  buttons are page controls emitting the SAME field-less messages the
  chords emit (one primitive, three routes - the close_document family).
  - Source: O47 - "feature: the markdown viewer should allow forward and
    backward navigation, meaning it keeps a click history per tab." +
    "also, the button should be more present per tab." + "to navigae
    forward or backward. you can orient the behaviour from html
    browsers." (2026-12-13).
  - Pricing: Forward is a NINTH message (field-less, the Back sibling) -
    priced HERE for architecture to grant (AR-8). The button depths ride
    TabInfo as fields (a widening, priced for architecture too).

- **FR-046 (O49: the Mermaid file formats - `.mmd` / `.mermaid` open
  directly).** The accepted document set is AMENDED from `.md` alone to
  **`.md`, `.mmd` and `.mermaid`** (case-insensitive parity unchanged -
  FR-015's "the dialog's filter and the drop cannot disagree" rule holds
  for all three). A `.mmd`/`.mermaid` file is ONE Mermaid diagram (the
  ecosystem's integration convention): WHEN opened by any route (File ->
  Open, drag-and-drop, the argument line, the OS association), the
  viewer renders its content as that single diagram - the same rendered
  diagram the fenced blocks already show, badged by FR-007's containment
  when the source does not parse. Everything downstream is unchanged and
  extension-agnostic: tabs, the per-tab history, the reading-position
  store, the watcher, Properties, the recents list. The build plane's
  association scripts (`registration/register.ps1` /
  `unregister.ps1`) register all THREE extensions as Open-with
  candidates (FR-010's shape unchanged: the default handler stays the
  user's OS designation).
  - Source: O49 - "Make sure, .mermaid or .mmd can be directly opened as
    well." + the Mermaid ecosystem page's "Building an Integration -
    File extensions: .mmd or .mermaid; MIME type: text/vnd.mermaid"
    (2026-12-19).
  - Oracle: owner-run - double-click a `.mmd` and a `.mermaid` file:
    the diagram renders; a broken one badges at its block; tabs/history
    behave as for `.md`. Headless legs: the mdcore wrap unit (the fence
    survives a backtick run in the source), the accepted-set unit +
    case-parity pin for all three extensions, the filter pin, the
    register/unregister mirror-pair probe (AC-015's family).

- **FR-022 amendment (P0, the link-safety gate).** The "external
  default" is amended: `http(s)` targets open in the default browser as
  ever; script- and data-carrying schemes (`javascript:`, `data:`,
  `vbscript:`, `blob:`, `about:`, `view-source:`, `file:`, `search-ms:`)
  are REFUSED (cancelled and logged - no handler ever sees them); every
  other scheme (`mailto:`, `ms-settings:`, unknown) and every
  gate-refused local target (a link to `setup.bat` and friends) is
  CONFIRMED in a native dialog before the OS handler is reached - a
  document can never silently launch anything.
  - Purpose (C-008's line): trust - everyone who opens documents from
    the internet; a README must never become a launchpad.
  - Oracle: the `link_safety` unit (the scheme table, pinned) + owner-run:
    click a `setup.bat` link - the confirm appears; Cancel - nothing
    happens; an `https:` link - the browser opens as ever.

- **FR-047 (P1 item 2: diagram zoom/pan + dark diagrams).** A rendered
  diagram is inspectable and legible in every skin:
  1. **Zoom/pan** - clicking a rendered diagram opens a modal viewer
     holding the figure: the wheel zooms toward the cursor, dragging pans,
     double-click returns to fit, and Esc / the scrim / the close button
     dismiss (Esc belongs to the viewer while it is open). The document's
     own figure keeps its pixels, its copy corners and its geometry - the
     viewer shows a CLONE; nothing crosses (no message, no capability).
  2. **Dark diagrams** - under the dark skin the diagrams render with
     mermaid's own dark theme (the engine ships it) AND on a matching
     dark figure canvas (the theme's own `#333` ground - a live capture
     proved dark-theme edges vanish on a light one); the light skins keep
     the default theme and the fixed light `--mv-figure-canvas` exactly
     as ruled. This AMENDS FR-014's diagram-pixels fence ("not re-themed")
     and design's watch item (a) "fixed canvas" call for the dark skin
     only - the owner's roadmap row supersedes both (both stay the rule
     for the light skins), because "dark skin becomes consistent" is the
     stated outcome. A skin flip re-renders the filled diagrams and closes
     the viewer (its clone carries the old theme's pixels).
  - Purpose (C-008's line): big architecture diagrams become readable
    (zoom/pan), and the dark skin becomes consistent - for everyone
    reading large documents at night.
  - Source: the decided roadmap (owner, 2026-12-20, P1 row 2 - "Big
    architecture diagrams become readable; dark skin becomes consistent").
  - Oracle: owner-run - click a large diagram: the viewer opens fit;
    scroll: zoom follows the cursor; drag: pans; double-click: fit again;
    Esc: closes. Switch to dark: diagrams render dark (mermaid's theme);
    back to bright: default again. Headless legs: the
    `the_diagram_viewer_and_the_dark_retheme_are_pinned` source pins (the
    viewer's arms, the one fill path, the theme-at-render derivation, the
    skin-flip retheme, the print-hide).

- **FR-048 (P1 item 3: session + window-geometry restore).** The
  application remembers the daily-driver's state across launches, and the
  state stays in the ONE config-dir record (`view-settings.json`):
  1. **Window geometry** - position, client size (physical pixels) and the
     maximized flag save on move/resize (throttled to one write per second)
     and flush at close and at File->Exit; the launch restores them,
     clamped to the current monitor so a saved rect from a disconnected
     monitor can never park the window off-screen.
  2. **Session** - the open tabs (paths, strip order) and the active index
     save on every tab-shape change (the record's write-on-change seam);
     the launch restores them LAZY: the tabs return payload-less (nothing
     reads and nothing watches until a tab is first activated, and
     activation of an unread tab runs the one open pipeline), the active
     one reads at once, and an argv document still wins the launch (the
     session's active is the fallback). Cap 20 tabs (this stage's figure,
     the recents cap's precedent).
  This AMENDS the old "no window geometry, no window state" fence
  (FR-025/FR-030/SW-007's wording) and the tab model's "the tab set never
  persists" line (FR-038(b)) - the owner's roadmap row supersedes them
  ("state stays in the config dir"); the C-003 fence is UNCHANGED: paths
  and five numbers, never document content, never file bytes.
  - Purpose (C-008's line): daily-driver comfort - reopen the app and the
    workspace is as it was, for everyone who reads across sessions.
  - Source: the decided roadmap (owner, 2026-12-20, P1 row 3 - "Session +
    window-geometry restore | Daily-driver comfort; state stays in the
    config dir").
  - Oracle: owner-run - open two documents, close the app, relaunch: both
    tabs return with the active one shown; move/resize the window, close,
    relaunch: the window is where it was (a maximized window relaunches
    maximized). Headless legs: the record round-trip units (geometry /
    session / caps / emission rules / pre-P1 records read fine), the lazy
    restore + read-target state units, the geometry-clamp unit, and the
    `the_session_and_geometry_wiring_is_pinned` source pins.

- **FR-049 (P1 item 4: embedding freshness SLA + versions in About).**
  "Always current embeddings" is a PROMISE, not luck (the no-updater rule
  stands - freshness is the substitute):
  1. **Versions in About** - the dialog names the bundled engines'
     versions (`Bundled engines: mermaid X, katex Y, highlight.js Z`) at
     its top, GENERATED from the locked tree by `tools/gen-credits.mjs` -
     the version shown IS the version the lock resolved (command 6's
     regenerate-and-compare keeps the two identical), never a hardcoded
     hope.
  2. **Freshness SLA** - three named legs (system.md's gate section owns
     the full wording): the visibility above; automation
     (`.github/dependabot.yml`, the established solution - GitHub's
     built-in dependency PRs, each gated by the six-command CI); and the
     online runbook cadence - `npm outdated` joins the weekly run, and at
     every release cut the bundled engines SHALL be current or the gap
     SHALL carry a written per-engine rationale (a gap older than one
     release cycle escalates to the owner).
  - Purpose (C-008's line): trust - the offline bundle is visibly and
    verifiably current, for everyone reading documents on the viewer.
  - Source: the decided roadmap (owner, 2026-12-20, P1 row 4 - "Embedding
    freshness SLA + versions in About | Trust").
  - Oracle: owner-run - Help -> About: the dialog's top line names the
    three engines with their versions, matching `package-lock.json`.
    Headless legs: the `bundled_engine_versions_are_pinned_in_the_credits`
    pin (the generator's line + the locked versions + the throw-on-missing)
    and gate step 6's credits freshness compare (a stale or drifted line
    fails the gate).

## Non-Functional Requirements

Only the qualities the owner named matter here: speed (dominant), cross-platform
feasibility (covered by FR-008/FR-009), and a clean lint gate.
Association-triggered launches (FR-011) are measured against these same
envelopes — NFR-PERF-003 for the window, NFR-PERF-001 for the first rendered
frame — and introduce no new budgets. In-document search (FR-012) is in the
same position: it introduces no new numbers and must not push NFR-PERF-001 or
NFR-PERF-002 out of range with the feature present. Drag-and-drop (FR-015) is
in that position again: it introduces no new numbers, it happens in an
already-running window (so NFR-PERF-003 does not bind it — nothing launches),
and with the feature present NFR-PERF-001, NFR-PERF-002 (the shared
open/refresh pipeline's envelope — drop-to-render warmth rides that same
pipeline and gets no separate budget of its own) and NFR-MEM-001 (a document
opened by dropping it is a document opened) SHALL all still hold as stated.
Fullscreen (FR-016) is in that position once more: it introduces no new
numbers, it happens in an already-running window (NFR-PERF-003 does not bind —
nothing launches), a toggle opens and refreshes no document (NFR-PERF-001 and
NFR-PERF-002's triggers are not re-armed), and with the feature present the
stated envelopes SHALL still hold as stated. The O13–O19 round
(FR-017…FR-023) is in that position once more: it introduces no new
numbers. Menu-selected skins (FR-017), zoom (FR-018), the layout modes
(FR-019) and print (FR-020) read no file and launch nothing, so no envelope
is re-armed; reload (FR-021) re-arms NFR-PERF-002's own trigger and rides
its stated budget; opening a linked document (FR-022) rides the shared open
pipeline with no separate budget, like every other open route before it; and
syntax highlighting (FR-023) is the only one of the seven that touches
rendering cost directly — its binding non-regression is NFR-PERF-001 and
NFR-PERF-002
re-measured with the feature ON and coming back unchanged, with
NFR-MEM-001's bound applying as stated. The O20–O22 round
(FR-024, FR-025 and the shortcut items folded into FR-001, FR-017, FR-020
and FR-021) is in that position once more: it introduces no new numbers —
the menu entries and their labels read no file and launch nothing, and
persistence (FR-025) reads one small stored record at launch, which re-arms
no trigger. The O23–O25 round (the FR-016, FR-017 and FR-018 amendments —
the View menu's grouping, the fullscreen toggle's menu route, the zoom
entries) is in that position once more: it introduces no new numbers — menu
construction and menu routes read no file and launch nothing, the zoom
entries drive the scaling feature already covered here, and the one reach
question the round opens (zoom's, cited in FR-018) is a mechanism question,
not a budget one. The O26–O27 round (FR-019's mode set and window-width
rule, FR-017's and FR-024's enumeration, FR-026's About) is in that
position once more: it introduces no new numbers — the geometry, the width
rule and the menu entries read no file and launch nothing, and About shows
credits over an already-running window (no launch, no document render, no
trigger re-armed). The O29–O30 round (FR-019's true-pagination rewrite,
with its print purpose) is the
second feature in this set that touches rendering cost directly, and it
introduces no new numbers either: infinite mode is untouched;
NFR-PERF-001 and NFR-PERF-002 are re-measured with pagination ON —
including a cold launch into a stored A4 mode (FR-025 restores the mode,
so a launch can start paginated) — and SHALL come back unchanged;
NFR-MEM-001's bound applies with pagination present (re-measured,
unchanged — a breach escalates to requirements, never a silent adjust);
and no time budget is invented for paginating the 10 MB fixture, which
binds through NFR-MEM-001's responsiveness clause as written (FR-019
frames this in full). The O36 round (the habit-parity family: FR-027's
title, the Esc/find/menu/key amendments to FR-012…FR-019, and FR-028…FR-036)
is in that position once more: it introduces no new numbers — the title,
menu entries, mnemonics, navigation keys, context menu, page readout,
properties and shortcuts dialogs read no file and launch nothing, so no
envelope is re-armed; Ctrl+wheel and the scale readout ride the zoom
feature already covered here; the recent-files list and Back re-open
documents through the shared open pipeline with no separate budget (like
FR-022's link opens before them); and the reading position's content hash
rides the open path, so its binding non-regression is NFR-PERF-001
re-measured with the feature ON and coming back unchanged — no new number
anywhere in the round. The O37–O39 round (FR-011's resolution rule, FR-002's
two launch-side clauses and FR-037's command-line signature) is in that
position once more: it introduces no new numbers — a text command writes and
exits instead of launching a window (NFR-PERF-003's trigger is not even
armed), and every windowed launch it covers rides NFR-PERF-003 and
NFR-PERF-001 exactly as FR-011 already states. With these features present, the stated envelopes SHALL hold as stated. Thresholds marked
*to be confirmed at system stage* depend on the technology stack, which is
deliberately not chosen yet (C-002); the numbers below are the requirements-stage
proposals, each defensible from the constraints stated alongside it.

- **NFR-PERF-001 (time to first render).** The MarkdownViewer SHALL display the
  first fully rendered view of a **1 MB** Markdown document (containing headings,
  tables, code, at least one mermaid block and math expressions) within
  **2.0 seconds** of launch on a defined reference machine. *To be confirmed at
  system stage* (the reference machine and the stack are fixed there).
  - Source: O4 — "Load and rendering speed is key."
  - Defense: parsing and laying out ~1 MB of text is a milliseconds-class job for
    modern rendering engines; the dominant cost is diagram and formula layout, so
    2 seconds keeps real headroom while still failing any stack that starts
    slowly or renders serially.
  - Oracle: an automated test launches the viewer with the 1 MB fixture and
    asserts the timestamp of the first complete painted frame ≤ 2.0 s.

- **NFR-PERF-002 (re-render latency).** The MarkdownViewer SHALL complete a
  re-render of the current document — triggered by re-opening it after the file
  changed on disk (the viewer's refresh path) — within **300 ms** for a typical
  document of **≤ 100 KB**. *To be confirmed at system stage.*
  - Source: O4 — "Load and rendering speed is key."
  - Defense: 300 ms stays inside the "immediate response" envelope a viewer needs
    (well under the ~1 s limit at which interaction stops feeling continuous),
    while leaving headroom for machine variance; actual engines should land in
    the tens of milliseconds. (The product has no editor — see C-003 — so the
    refresh trigger is a file change, not typing.)
  - Oracle: an automated test modifies the 100 KB fixture, triggers re-open, and
    asserts trigger → updated pixels ≤ 300 ms.

- **NFR-PERF-003 (startup responsiveness).** The MarkdownViewer window SHALL
  appear and respond to the user's first action (initiating a file open) within
  **1.5 seconds** of a cold launch on the reference machine. *To be confirmed at
  system stage.*
  - Source: O4 — "Load and rendering speed is key."
  - Defense: a viewer shell with no document loaded has almost nothing to
    compute; anything above ~1.5 s indicates a heavy runtime, which the owner's
    speed requirement rules out.
  - Oracle: an automated test cold-launches the viewer and asserts window-shown
    and input-responsive timestamps ≤ 1.5 s.

- **NFR-MEM-001 (large-document memory feasibility).** While displaying the
  **10 MB** fixture document — `fixtures/10mb.md`, whose composition is pinned
  in the Defense below — the MarkdownViewer **process tree** SHALL keep its
  peak resident memory at or below **1,600 MiB** and SHALL remain responsive
  (the window can be scrolled and closed normally).
  *Bound re-scoped at T-018 under system.md's escalation rule: the former
  512 MB bound was breached by T-016's measurement, and a breach escalates to
  requirements, never to a silent adjust. The system-stage scope pin —
  process-tree peak — stands unchanged.*
  - Source: O4 — "Load and rendering speed is key" (a viewer that thrashes on
    large documents is not fast; load speed includes memory feasibility).
  - Measurement basis (explicit): peak RSS **summed over the MarkdownViewer
    process tree** (main process + the webview child processes it owns — the
    system-stage scope pin, unchanged; measuring the main process alone would
    game the metric), taken as the **whole-run peak while the fixture is
    loaded**, compared in MiB (1 MiB = 1,048,576 bytes) on the pinned
    reference machine. The bound is a **loaded** figure and includes the
    **idle baseline**: with no document open the tree measured ≈ **352 MiB**
    (the webview stack itself), so the bound leaves ≈ 1,248 MiB for the
    document-driven part.
  - Defense (corrected at T-018 — the former premise was false): the previous
    text read "the source is 10 MB of text; a rendering tree is normally a
    small multiple of that. 512 MB is generous (~50×) yet still fails runaway
    duplication or an unbounded cache." Measurement contradicted the premise:
    `fixtures/10mb.md` is not 10 MB of text — it carries **1,129 mermaid
    fences + 1,080 `$$` blocks** (source 11,245,106 chars; live DOM innerHTML
    26,989,488 chars = 1,129 rendered SVGs), so the memory cost is N rendered
    diagrams/formulas, not text volume (parser unit cost is irrelevant:
    22–33 ms per 10 MB). T-016 measured whole-run process-tree peaks of
    **1494.7 / 1533.3 / 1523.6 MiB** (stable working range **1381–1401 MiB**)
    — ≈ 1.0–1.15 GB above the ≈ 352 MiB idle baseline — and the reviewer's
    probes confirmed the split: no document → ≈ 352 MiB, so the delta is
    **doc-driven, not a leak** (no growth over the run; single-DOM copy
    intact; `content-visibility: auto` present). **1,600 MiB** = worst
    measured peak (1533.3 MiB) + ≈ 4 % headroom, and it still fails the class
    it exists for: a second DOM copy alone adds ≈ 1.15 GB (→ ≈ 2.6 GB), as
    does unbounded cache growth.
  - Oracle: an automated test opens the pinned 10 MB fixture, samples peak RSS
    summed over the MarkdownViewer process tree across the whole run, and
    asserts peak ≤ 1,600 MiB, continued responsiveness, and a clean exit. The
    bound binds this pinned composition: raising the fixture's block density
    changes the measured cost and is a requirements re-scope — never a silent
    test adjustment (system.md's escalation rule).

- **NFR-QA-001 (zero errors, zero warnings — the lint gate).** The project's
  verification gate — the concrete tool set (linters, build, tests) is **defined
  by the system/architecture stage** — SHALL complete with **zero errors and
  zero warnings**: exit status 0 *and* no diagnostic reported at error or warning
  severity in any gate output. A run that passes only by suppressing or demoting
  diagnostics does not satisfy this requirement.
  - Source: O5 — "no errors and warnings, and we are linting things."
  - Defense: phrased as a gate rather than a tool list because the stack is not
    chosen yet; what must hold is the observable outcome (0 errors, 0 warnings),
    which the system/architecture stage turns into a concrete command plus rule
    configuration.
  - Oracle: run the gate command on a clean tree; assert exit code 0 and that the
    captured output contains zero error-severity and zero warning-severity
    diagnostics (counted, not eyeballed).

## Constraints & Assumptions

- **C-001 (location).** All code and project documentation live in
  the repository root - no machine-specific location is assumed.
  - Source: O6. Oracle: the repository contains the sources and `docs/` at that
    path (inspection).
- **C-002 (stack chosen later, by criteria).** This document fixes no language or
  library. The system stage selects the "optimal cross platform language and
  libraries" (O2) against stated criteria — single-codebase support for all three
  platforms and the performance budgets above — and records the choice and its
  justification.
  - Source: O2. Oracle: the system-stage document names a stack and the criteria
    it was judged against; this document names none.
- **C-003 (viewer only).** MarkdownViewer opens and renders files. It provides no
  editing, no saving of document changes, and no synchronization or
  collaboration features. Such features are out of scope unless the owner raises
  them as new requirements.
  - Source: O1 — "a markdown viewer" (viewer, not editor).
  - Oracle: inspection of the delivered UI finds no edit/save/sync affordance;
    every interaction in the acceptance criteria works read-only.
- **C-004 (desktop, three platforms).** Targets are desktop Windows, Linux and
  macOS; mobile and web deployment are out of scope.
  - Source: O1. Oracle: the per-platform deliverables of FR-009 — together
    with the standalone FR-010 registration scripts
    (`registration/register.ps1` / `unregister.ps1`) — are the only shipped
    artifacts.
- **C-005 (free and open-source components only).** Every component the
  project depends on, bundles or ships SHALL be free and open source. This is
  O9 read as a licensing constraint on the whole component set: it applies to
  all three per-platform deliverables of FR-009 equally — every build is
  FOSS-component-only — and it narrows no other rule (C-001…C-004 stand as
  written).
  **Boundary — this document's interpretation of O9, which the owner may
  overturn:** platform-provided material — the operating system's runtime,
  including the OS's own system webview — is not a component this project
  selects, builds with, bundles or ships, so it sits outside the constraint;
  the constraint governs what we *select, build with, bundle and deliver*,
  not what the platform we run on is made of. That reading is chosen on
  practicality, not as the sole option: the OS-provided webview is not ours
  to select or ship, the platform itself is not ours to choose, and the
  widening guard that follows pins the boundary in place. The stricter
  project-scoped variant is acknowledged here rather than dismissed —
  exclude the platform itself, hold every runtime dependency of ours to the
  constraint, and bundle a FOSS webview (a CEF- or QtWebEngine-class
  engine) instead of the OS-provided one. That variant satisfies O1 just as
  well, at the cost of a webview we bundle and ship ourselves; it is a real
  alternative the owner may prefer, and taking it would simply be this
  interpretation overturned. One consequence is
  stated so the boundary cannot quietly widen: if MarkdownViewer's
  distribution ever requires *us* to redistribute a platform runtime (a
  webview bootstrapper, for instance), that redistributed piece becomes a
  component we ship and falls under this constraint. Stated outright, because
  this is where it bites: there is no installation media today — O32 removed
  the installer; the deliverable is the portable executables of FR-009 — and
  shipping WebView2's bootstrapper were that ever to change would put an
  off-FOSS component in our shipped set and fail C-005.
  - Source: O9 — "and of course, requirements, free and only open source
    components."
  - Oracle: a third-party component inventory lists every component the
    project depends on, bundles or ships, together with its license, for
    **both** dependency trees — the Cargo (Rust) tree **and** the npm/JS
    tree — and the check asserts that every listed license is on the
    project's approved free/open-source list. The check is **enforced by
    the project's verification gate** (the gate NFR-QA-001 governs): it
    fails when any component is missing from the inventory or any listed
    license is not on that approved list. License coverage must reach both
    trees — the gate's license command covers the Cargo side today, and
    closing the npm/JS side is a system-stage action; this oracle states
    the requirement, the system stage makes it concrete. The two trees
    named follow the project as it stands — C-002 fixes no language, so a
    different stack brings its own dependency trees under this same rule.
    This document
    deliberately defines **no** license policy: which licenses count
    (copyleft versus permissive handling, any exceptions) is an approved
    list the system stage defines and records, like the stack choice
    (C-002) — what is fixed here is only that such a list exists, that
    every shipped component's license is on it, and that the gate enforces
    it.
  - Interactions checked: NFR-QA-001's gate carries this enforcement — an
    uninventoried component or an off-list license fails the gate (an
    error), leaving the zero-error/zero-warnings outcome itself unchanged;
    C-001…C-004 remain true (this adds a component-sourcing rule, not a
    new location, stack, scope or platform rule); FR-008 and FR-009 are
    unaffected — one source tree and the three named per-platform
    deliverables still build exactly as written, now with the added
    requirement that everything they depend on, bundle or ship be free and
    open source.
- **C-006 (architecture diagrams: mermaid source, C4 notation).** Every
  diagram in this project's architecture documentation SHALL be **Mermaid
  source** written in **C4 notation** — the C4 levels (Context, Container,
  Component, Deployment) expressed through mermaid's own C4 dialect. Two
  things are fixed here, both from O12's one sentence: a **deliverable** —
  the architecture documentation SHALL carry diagrams, and
  docs/architecture.md is prose and tables only today, so the architecture
  stage adds them — and a **convention** — every
  architecture diagram produced for this project from now on follows the same
  mermaid+C4 rule.

  Read as a constraint, not a functional requirement: that is this document's
  stated reading, and it follows from the sentence itself — O12 governs how
  this project's *documentation* is written, not what the software does at
  runtime, so it is the same class of rule as C-001 (where documentation
  lives), and its deliverable clause is carried by the Oracle below, which the
  verification stage executes (per the Acceptance Criteria preamble:
  constraints are checked via their Oracles). Nothing about the shipped
  product changes: the diagrams' source is plain Markdown text in this
  repository — not a shipped component, so C-005 is untouched — and the
  product's own mermaid rendering (FR-003) is unrelated to how we draw our
  docs. What is fixed here is WHAT; the drawing belongs to the architecture
  stage — the subject scope is only what docs/architecture.md already
  describes (the system and its parts, and how they interact), while which
  diagrams to draw, how many, and which C4 levels fit that subject are
  decided there.
  - Source: O12 — "when you make architecture diagrams, use mermaid for
    documenttation and C4 notation."
  - Oracle: inspect docs/architecture.md — it contains mermaid diagram blocks
    in C4 notation, each parses as valid mermaid and renders as a diagram
    (checked by any mermaid/C4 parse check and, since this product renders
    mermaid, by opening docs/architecture.md in MarkdownViewer itself — a
    dogfood check available for free, not a new product feature), and the
    levels used fit the subject the document describes; later architecture
    diagrams added anywhere in this repository's docs follow the same
    convention (inspection). Honest limit on enforcement: the verification
    gate as defined today — NFR-QA-001's six commands — lints no markdown and
    syntax-checks no diagram, so whether a doc-mermaid check joins the gate is
    a gate-definition decision for the system/architecture stage, like the
    rest of NFR-QA-001's tool set; requirements defines no gate commands, and
    this Oracle is an inspection check unless that stage wires it in.
  - Interactions checked: C-001 (the docs live in this repository — the
    diagrams are files there); C-005 (no new component — mermaid source is
    text we write, nothing added to what we depend on, bundle or ship);
    FR-003 (the dogfood check rides the product's existing mermaid rendering —
    no runtime feature added); NFR-QA-001 (gate deferral as stated in the
    Oracle).

Assumptions (reasonable defaults taken from the owner's text; challenged in
*Open questions* where they matter):
- **C-007 (modular for community give-back).** The architecture SHALL stay
  **modular so that its parts can be given back to the community**: the
  render core, the wire contract, the file watcher, the offline asset
  bundling, the verification gate and the test corpus are to remain
  extractable and publishable as standalone open-source components. Two
  things are fixed here, both from O50's one sentence: a **purpose** -
  the module boundaries are not hygiene alone but a product goal (others
  can reuse the parts) - and a **guardrail** - future work SHALL NOT blur
  the boundaries that make extraction possible (no framework imports into
  the pure core, no path knowledge in the wire types, no behavior in the
  contract crate - the D2/D6 rules serve this goal literally).

  Read as a constraint, not a functional requirement: it governs how the
  software is SHAPED (its architecture), not what it does at runtime -
  the same class of rule as C-001 and C-006. Its deliverable clause is
  the architecture stage's: the modularity map (which module is
  publishable as what) belongs in docs/architecture.md beside the D-rules,
  and the community-give-back research round's ADD list is judged against
  it.


- **C-008 (purpose before output).** Every addition to this product SHALL
  be justified by the **outcome and value** it delivers against the
  stated mission - never by the ease of producing it. Two things are
  fixed here, both from O51's one sentence: the AI-era reading - that
  producing output (code, features, pages of documentation) is now
  cheap, so producibility is NOT a reason to build - and the decision
  rule - every roadmap item, requirement and refinement records **what
  outcome it serves and for whom**, and an item whose purpose cannot be
  stated is not added ("if the changes are minimal, we use it" applies
  to HOW, never to WHETHER).

  Read as a constraint on selection, not on behavior: it governs which
  requirements enter this document and which roadmap items ship - the
  same class as C-007, and the companion to it (C-007 says what the
  architecture must keep possible; C-008 says why anything exists at
  all). Its Oracle: every new FR/roadmap item carries a Purpose line
  (outcome + beneficiary) - a missing Purpose line is a failed review.

- **C-009 (established solutions first).** Before implementing anything of
  our own, the work SHALL research whether an **established solution
  already exists** - a library, a crate, an upstream feature flag, a
  documented pattern - and ADOPT it where it does. Custom implementation
  happens only where no established solution fits the mission. Owner,
  2026-12-20: "before implementing, research if already an established
  solution already exists." / "before we implement something on our own."

  Read as a constraint on how work STARTS, the companion to C-008 (which
  asks WHETHER, this asks HOW): the research step precedes design and
  implementation, and the evidence ("no established solution exists,
  because ...") is recorded with the item's Purpose line. The P0
  round's own proof: GitHub alerts and YAML front matter turned out to
  be pulldown-cmark feature flags (ENABLE_GFM / metadata blocks) - adopt,
  do not rebuild.

- **A-001:** Input documents are local files on the user's machine, in Markdown.
  (Source: O1 — "open a file, render it".)
- **A-002:** A rendering pass is deterministic for a given file: the document as
  opened is what is shown, with no live collaboration or remote state.
  (Source: O1/C-003.)

## Acceptance Criteria

Given/When/Then scenarios for every functional and non-functional
requirement (AC-001…AC-050 below, mapping onto FR-001…FR-042 and the five
NFRs — one scenario per requirement, except three that carry a *second*
scenario on their owning requirement: AC-031 for FR-016's fullscreen
toggle, AC-032 for FR-018's zoom entries, AC-034 for FR-019's true
pagination — 50 scenarios over 46 requirements, counted honestly rather
than stretched to a 1:1 claim).
Constraints and assumptions are checked via the Oracles stated alongside
them rather than by separate scenarios; together, those scenarios and
Oracles are what the verification stage at the end of the pipeline
executes. Where a scenario has a live leg, it is written as an owner-run
step: the owner performs the live checks at the last stage (the owner's
directive), while the headless legs — static checks, units and gate runs —
execute earlier.

- **AC-001 (FR-001):** Given the fixture `basic.md` starting with `# Title`,
  When the user invokes the open command (File → Open…) and picks it in the
  simple file open dialog, Then the dialog appears and, after the pick, a
  formatted heading "Title" is displayed with no literal `#` marker visible;
  When the user presses **Ctrl+O** (Cmd+O on macOS), Then the same native
  single-file dialog appears and the same pick renders the same way — the
  keyboard route this round demands (mechanism per design flag 4:
  architecture decides, never a hack) — and File → Open…'s label carries
  Ctrl+O as text. Headless legs, named: source-level checks behind the gate
  (lint and TypeScript checks counted zero) assert the label text; the
  dialog-opening legs are the owner-run step, last stage (nothing is
  launched before it).
- **AC-002 (FR-002):** *Superseded, quoted old → new:* "Given file A is
  displayed, When the user opens file B, Then the view shows B's content and
  none of A's." *New (O41):* Given file A displayed, When the user opens
  file B (dialog, drop, recent entry, launch), Then B's content is
  displayed in a NEW active tab AND A remains open in its own tab —
  selecting A's tab restores A's content; Given file A displayed, When the
  reader follows a local link to B (FR-022's navigation), Then B replaces
  A's tab content in place (no new tab) and Back returns to A; Given the
  same path opened twice, Then the existing
  tab activates (no duplicate). Launch-side legs (O38, restated for tabs),
  owner-run — the executable is never agent-run: Given the app running with
  A displayed, When the owner runs `MarkdownViewer bar.md` from a folder
  that is not A's, Then the existing window comes to the front and shows
  `bar.md` as a NEW tab, with no second window (the pre-O41 "no second
  document" leg retires with FR-002's amendment — quoted there); Given the
  app running, When the owner runs `MarkdownViewer` with no argument from
  another folder, Then the existing window only comes to the front, no tab
  opens and the displayed document is unchanged; Given a launch naming
  `a.md b.md`, Then `a.md` is the document displayed and `b.md` is named on
  the launching shell's standard error (first wins — unchanged by O41).
  Headless legs, named: the intake policy's units (first file argument wins,
  further arguments reported on stderr, a relative input joined onto the
  directory the launch carried) plus the tab-open unit (every open route
  yields a new active tab; a repeat path activates the existing tab).
- **AC-003 (FR-003):** Given a document containing a ` ```mermaid ` flowchart
  block, When it is opened, Then a diagram image is displayed in place of the
  block and the mermaid source text is not displayed.
- **AC-004 (FR-004):** Given a document containing `$x^2$`, When it is opened,
  Then a formatted x² is displayed with no literal `$` delimiters or raw `x^2`
  source visible.
- **AC-005 (FR-005):** Given a document containing `$$\int_0^1 x\,dx$$`, When it
  is opened, Then a formatted integral is displayed as its own block with no
  literal `$$` delimiters visible.
- **AC-006 (FR-006):** Given a file that cannot be read, When the user selects
  it, Then a visible error message appears, the window stays responsive, and
  opening a valid file afterwards succeeds.
- **AC-007 (FR-007):** Given a document with one malformed mermaid fence and one
  malformed math expression, When it is opened, Then both spots show a visible
  indication, the rest of the document renders, and the application does not
  crash.
- **AC-008 (FR-008):** Given the same commit, When the project is built on
  Windows, Linux and macOS, Then all three builds succeed from one source tree
  with no forked product sources.
- **AC-009 (FR-009):** Given a build on each target platform, When the build
  finishes, Then `MarkdownViewer.exe` (Windows), `MarkdownViewer` (Linux) and
  `MarkdownViewer.app` (macOS) exist and each launches a windowed viewer on its
  platform.
- **AC-010 (NFR-PERF-001):** Given the 1 MB fixture document and a cold launch,
  When the viewer is started with that document, Then the first fully rendered
  frame appears within 2.0 s (measured automatically; reference machine and
  threshold confirmed at system stage).
- **AC-011 (NFR-PERF-002):** Given a 100 KB document displayed, When the file is
  changed on disk and re-opened, Then the refreshed view is painted within
  300 ms (measured automatically; confirmed at system stage).
- **AC-012 (NFR-PERF-003):** Given a cold launch with no document, When the
  viewer starts, Then the window is shown and accepts input within 1.5 s
  (measured automatically; confirmed at system stage).
- **AC-013 (NFR-MEM-001):** Given the 10 MB fixture document (`fixtures/10mb.md`
  — composition pinned in NFR-MEM-001: 1,129 mermaid fences + 1,080 `$$`
  blocks), When it is opened and displayed, Then peak resident memory summed
  over the MarkdownViewer process tree (whole-run peak; the ≈ 352 MiB idle
  baseline is included in the number) ≤ 1,600 MiB, the window stays responsive,
  and the application exits cleanly (measured automatically; bound re-scoped at
  T-018 from T-016's measurements 1494.7 / 1533.3 / 1523.6 MiB against the
  former 512 MB).
- **AC-014 (NFR-QA-001):** Given a clean tree, When the project's verification
  gate (defined at system/architecture stage) runs, Then it exits 0 and its
  output contains zero error-severity and zero warning-severity diagnostics.
- **AC-015 (FR-010):** Given the portable executable of FR-009 on a target
  platform and its registration material applied **by the owner** (on
  Windows: the shipped script `registration/register.ps1` run by the owner;
  agents never run registration — no installs, the standing rule), When the
  user makes MarkdownViewer the default handler for `.md` files (by that
  platform's means), Then the OS lists it as a handler for Markdown files
  and right-clicking or double-clicking a `.md` file in the file manager
  launches MarkdownViewer — demonstrated on Windows, Linux and macOS.
  Headless legs, named: the mirror-pair scripts exist and declare the
  association material, and the shipped application source performs no
  registration. Owner-run cleanup leg: Given the registration created by
  `register.ps1`, When the owner runs `registration/unregister.ps1`, Then
  exactly that material is removed — `.md` no longer lists
  MarkdownViewer.Markdown, any pre-existing handlers are untouched — and
  nothing of ours is left behind on the machine.
- **AC-016 (FR-011):** Given a `.md` file in the file manager and the
  association registered per FR-010 (the owner-run registration script —
  never an installer), When the user double-clicks it (or uses right-click
  → Open), Then a MarkdownViewer window opens with that file rendered and no
  open-file dialog appears; a cold-start launch additionally stays within
  the NFR-PERF-003 and NFR-PERF-001 envelopes (AC-012, AC-010). Terminal
  leg (O38; owner-run — the executable is never agent-run): Given a folder
  containing `foo.md`, When the owner runs `MarkdownViewer foo.md` from that
  folder's terminal, Then the window renders that folder's `foo.md` with no
  open-file dialog and no error; Given the same file's absolute path, When it
  is run the same way, Then it opens unchanged — the relative argument read
  against the directory the launch came from, the absolute one untouched.
- **AC-017 (FR-012):** Given the 1 MB fixture containing a planted term whose
  match count N is known, When the user presses Ctrl+F (Cmd+F on macOS) and
  enters the term, Then every occurrence is indicated in the view, the count
  reads N, and next/previous walks all N matches in document order with
  wrap-around; When the user enters a term absent from the document, Then the
  count reads zero with a no-match indication; And Given that search run,
  When the find bar is closed and the user presses F3 (then Ctrl+G), Then
  stepping continues through the same N matches with the indication moving
  and wrap-around intact, and reopening the bar still reads N (the
  item-3 repeat leg); Given no query ever entered, When F3 is pressed, Then
  the find bar opens — nothing-silent fails; Given a word selected in the
  document, When find is invoked, Then the query input carries that
  selection and its matches show with the count as if typed (the item-20
  prefill leg); And the NFR-PERF-001 and
  NFR-PERF-002 tests still pass with search present (AC-010, AC-011 — no new
  numbers).
- **AC-018 (FR-013):** Given the rendered fixture document, When the user
  selects a known phrase and copies it (Ctrl/Cmd+C), Then the clipboard holds
  exactly that phrase as plain text; When the user right-clicks a selection,
  Then a context menu offers Copy and Select All, and choosing Copy puts the
  selection on the clipboard — the owner-run probe records WHICH menu
  carried it (the native one, or the viewer's own where none appears); the
  guarantee passes either way (the item-6 leg); When the user activates the copy control
  on the rendered mermaid diagram, Then the clipboard holds image data of the
  diagram and no mermaid source text; When the user invokes the source-copy
  affordance on the same diagram, Then the clipboard holds that diagram's
  mermaid source text, fence line included — image and source side by side
  (the item-26 flip leg); When the user activates the copy control
  on the `$$\int_0^1 x\,dx$$` block, Then the clipboard holds exactly
  `$$\int_0^1 x\,dx$$`; And a checksum of the file on disk is unchanged
  before and after all copies.
- **AC-019 (FR-014):** Given the OS color preference set to dark, When
  MarkdownViewer launches, Then the document surface is dark with light text;
  When the user selects bright at runtime, Then it becomes light with dark
  text while the document stays displayed; When the user selects dark, Then
  dark again; When the user selects system, Then the appearance matches the OS
  preference again; And Given dark was selected, When the app is quit and
  relaunched, Then it starts in dark mode — the choice was remembered
  (FR-025); And Given no stored selection (a first run or an empty store),
  When the app launches, Then it starts in system mode.
- **AC-020 (FR-015):** Given file A displayed in the open viewer, When the user
  drags the fixture `.md` file B onto the view and drops it, Then B is
  rendered and none of A's content or badges remains (FR-002 switch), and a
  subsequent change to B on disk refreshes into the view (the watch follows the
  dropped path); When the user drags a non-Markdown file (a `.png`) or a folder
  onto the view, Then a visible error appears per FR-006, the window stays
  responsive, nothing crashes, the drop is not silently swallowed, and dropping
  a valid document afterwards opens it; And checksums of all involved files are
  unchanged before and after every drop — a drop opens, it never writes, moves
  or imports. The live drag legs ride bug T-032's re-diagnosis (FR-015's route
  note cites it): once its outcome lands — drop events arriving on this
  machine, or the upstream race reaffirmed with that datum — this scenario is
  the live proof path, run by the owner at the last stage; And When a
  `.md` file is dragged over the view without releasing, Then a visible
  acknowledgment appears while the drag hovers and clears when it leaves or
  completes (the item-24 guarantee — owner-run, in that same live leg).
- **AC-021 (FR-016):** Given a document displayed in the windowed viewer, When
  the user presses F11 (Windows/Linux; Ctrl+Cmd+F on macOS), Then the view
  fills the screen with that document still displayed — no reload, no re-open,
  the previously selected skin still applied — and When the user presses the
  same chord again, Then the previous windowed size and position are restored
  with the document still displayed; And repeating the enter→exit cycle at
  least twice keeps the document displayed throughout, the exit is performed
  with the chord alone (no title-bar or window-chrome button used or needed),
  and relaunching starts windowed (fullscreen is not remembered — a transient
  window state, not one of FR-025's remembered records, so
  fresh-launch-windowed
  stands and the remembered skin applies); And Given the window fullscreen
  with NO find bar open, When Esc is pressed, Then the window returns to
  windowed with size and position restored (the item-2 exit leg);
  Given fullscreen WITH the find bar open, When Esc is pressed once, Then the
  find bar closes and the window STAYS fullscreen, and a second Esc then
  exits fullscreen — the find-bar-first priority observed; Given windowed
  with the find bar open, When Esc is pressed, Then only the find bar closes
  (FR-012 unchanged) — all three legs owner-run with live keys, last stage.
- **AC-022 (FR-017):** Given the application running with a document open,
  When the user opens the View menu with the mouse, Then it opens onto the
  two grouped submenus FR-017 states — the skin submenu listing exactly
  dark, bright and system with the active skin marked, and the second
  submenu carrying the rest (Infinite, DIN A4 Portrait, DIN A4 Landscape,
  the fullscreen toggle, Zoom In / Zoom Out / Reset, Fit Width); When the user opens that skin submenu and
  chooses
  bright, Then the surface switches to bright's colors while the document
  stays displayed (AC-019's observed-color method) and the View menu's mark
  moves to bright; When system is chosen with the OS preference flipped,
  Then the surface follows the OS preference again; And Given dark was
  chosen, When the application is quit and relaunched, Then it starts in
  dark with the View mark on dark — the choice was remembered (FR-014 and
  FR-025; a launch with no stored selection still starts in system); And the
  window header shows no skin button row — the row moved into the menu;
  And the O36 legs: the bar carries exactly **File, Edit, View, Help**;
  the Edit menu opens listing **Find, Select All, Copy** — clicking Find
  opens the find bar with FR-012's elements live (the shell-click-to-page
  reach observed end-to-end), clicking Select All selects the document's
  text, and Copy puts the selection on the clipboard (all owner-run);
  and the mnemonic legs — headless: the menu-building source declares the
  Edit menu's three entries and all four top-level labels carry their
  `&` markers (`&F` `&E` `&V` `&H`, no plain-literal top level left);
  owner-run (the Alt probe): press Alt+F, Alt+V, Alt+H (and Alt+E) with
  the page focused and record exactly what the platform does — menu
  focus, underline, or nothing — while the construction leg has already
  passed either way.
  Headless legs, named: source-level checks behind the gate (lint and
  TypeScript checks counted zero) assert the header markup no longer
  carries the `#mv-skins` row and the menu-building source declares the
  View menu's skin submenu with its three skin entries (the O23 grouping) —
  there is no JS unit runner, so every
  runtime observation above is the owner-run step, last stage: perform the
  menu selection in the live application and read the surface colors and
  the menu's mark (which also closes T-023's unobserved item-dispatch
  leg). The grouped shape supersedes the flat one this scenario used to
  assert — "it lists exactly dark, bright and system with the active skin
  marked (the three skin entries — FR-024's two layout entries join the same
  submenu)".
- **AC-023 (FR-018):** Given a document at default zoom, When the user
  presses Ctrl++ twice, Then two distinct measured scales are observed,
  both above the default; When the user presses Ctrl+-, Then the scale
  steps back down; When the user presses Ctrl+0, Then the rendering returns
  exactly to the pre-zoom default — the same computed scale and layout as
  before the first zoom-in; When zoom-in is pressed repeatedly at the
  maximum, Then the scale stays at the maximum — clamped, no error, no
  wrap; And Given a non-default zoom, When the application is quit and
  relaunched, Then it starts at that non-default zoom — remembered (FR-025;
  with no stored zoom, a launch starts at the default scale). Headless legs, named: the gate itself — lint and
  TypeScript checks counted zero with the zoom handler present; the scale,
  clamp and reset observations have no headless home in this project (no
  JS unit runner exists), so they are the owner-run step, last stage:
  press each chord in the live application, reading the scale before,
  between and after, and confirming the reset restores the original
  rendering. Then the O36 legs (owner-run with live input): When
  Ctrl+wheel is rolled up over the document, Then the content scales in
  FR-018's steps with the clamp holding at the top, and Ctrl+0
  afterwards restores EXACTLY the pre-wheel default — the one-system
  proof (the item-7 probe) — while a plain wheel roll scrolls the
  document without zooming it; When the zoom changes by any route
  (chord, wheel or menu), Then the page-side readout shows the new
  percentage, reading 100 % after Reset, and no scale value appears in
  the menu labels or any shell-side surface (the item-19 leg — headless
  half: no zoom figure in the menu construction).
- **AC-024 (FR-019):** Given the existing fixture opened in the default
  mode in a window wider than the old fixed column, When it is viewed
  against the window-width default, Then the content blocks, their order,
  their styling and the continuous scroll are as before, the document's
  width follows the window (no fixed column, no cap), and the default view
  contains no sheet wrapper — the zero-regression leg under FR-019's
  RESTATED basis: *old*, identical to the pre-feature fixed-column render;
  *new*, identical to this window-width default going forward (FR-019
  states and quotes the flip, old → new); When the user switches to DIN A4
  portrait, Then the sheets measure 210 mm wide at default zoom and the
  document paginates; When the user switches to DIN A4 landscape, Then the
  sheets measure 297 mm wide at default zoom and the document paginates —
  in both orientations, scrolling reaches the document's end with every
  part of the content present. The band-era observation this scenario used
  to carry — "the sheets measure 210 mm wide at default zoom **with
  visible separation**" (and its landscape twin) — is superseded by O29:
  "visible separation" named the painted-band mechanism, and the real
  break observables (content never crossing a page end, page count and
  tail, the printed match) live in AC-034; When the user switches portrait → landscape →
  infinite → portrait, Then the same document is displayed throughout, the
  view sits on the same content region after the round trip, and nothing
  is lost or duplicated; And
  Given a non-default zoom, When the mode is switched, Then the zoom level
  is unchanged — and zooming inside an A4 mode scales the sheets while they
  keep their A4 proportions; When the application is relaunched, Then the
  mode last selected is active — remembered (FR-025) — and with no stored
  mode, infinite (the default) is active. Headless legs, named: static checks —
  the default mode's markup and styles carry no sheet wrapper and no
  fixed or capped width — the base rule follows the window (source
  inspection) — and the gate runs counted zero;
  the measured geometry (both orientations), the round-trip and the zoom
  legs are the owner-run steps, last stage. Then the item-9 legs
  (owner-run): Given DIN A4 portrait on a multi-sheet fixture, When read,
  Then the position readout shows n/m with m equal to the sheets counted
  on screen; When scrolled so the last sheet sits at the viewport's
  leading edge, Then n reads m; When go-to-page is given a mid-range j,
  Then sheet j's content is displayed and n reads j, and an out-of-range
  entry neither crashes nor blanks the view; Given infinite mode, When
  looked for, Then no position readout and no go-to control exists
  anywhere (the A4-only absence), and PageDown's move agrees with n (the
  FR-028 interplay, spot-checked).
- **AC-025 (FR-020):** Given a document open, When the stylesheet is
  inspected, Then `@media print` rules exist that hide every chrome element
  on FR-020's list — the check quotes them: a rule hiding `#mv-chrome`
  (which covers the find bar `#mv-find` with its query field, match count,
  Previous, Next and Close, and the skin row `#mv-skins`), a rule hiding
  `#mv-find-overlay`, rules hiding `.mv-copy-corner` and `.mv-copy-chip`,
  and a rule pinning the printed document to the light surface — and
  `#mv-document` stays shown for printing, and the menu source declares
  File → Print with **Ctrl+P** in its label text (FR-017's menu-label
  rule); When those rules apply, Then none of the listed elements is
  printed and the document content is.
  Owner-run step, last stage: press Ctrl+P with a multi-page document
  open — the platform print dialog opens with the document previewed on
  the light surface, none of the chrome in the preview, paginating across
  pages with all content present; then open the File menu — its Print
  entry reads "Print — Ctrl+P" — and click it: the same print dialog
  opens (the live chord leg rides bug T-033, which owns the chords'
  firing).
- **AC-026 (FR-021):** Given a document displayed and the same file edited
  on disk, When the user presses Ctrl+R — and, separately, F5 — Then the
  modified content is displayed (the re-read is pinned headless by the
  existing unit `refresh_with_a_presented_document_re_runs_the_open_path`
  — the refresh arm re-runs the open path — together with the units for
  the two cells below); Given no document open, When the user presses
  Ctrl+R, Then nothing changes — no error, no flicker, a silent no-op;
  Given an error displayed for a document that has since become readable,
  When the user presses Ctrl+R, Then the document's content replaces the
  error; Given an error for a document still unreadable, When the user
  presses Ctrl+R, Then the visible error remains — never cleared
  silently, never a crash; And the menu source declares File → Reload with
  **Ctrl+R** in its label text (FR-017's menu-label rule). Owner-run step,
  last stage: the disk-edit → reload → changed-content leg in the live
  application, plus the empty-view and error-view legs, plus the File menu's
  Reload entry reading "Reload — Ctrl+R" and its click re-reading (the live
  chord legs — Ctrl+R and F5 — ride bug T-033, which owns the chords'
  firing).
- **AC-027 (FR-022):** Given a document in a subdirectory containing a
  relative link to a sibling document, When checked headless, Then the
  relative href resolves against the SOURCE document's directory (a unit
  for design's chosen resolution side), absolute http/https hrefs are
  untouched by resolution, and in-page anchor hrefs are untouched; Given a
  new dependency entering for the mechanism, Then its license row lands in
  `deny.toml`, `system.md` and `tools/verify.mjs` in one motion and the
  gate still runs counted zero. Owner-run step, last stage: click the
  local link — the related document renders in the viewer, and a
  subsequent edit of that file refreshes into the view (the watch
  followed); click an http link — the system default browser opens
  carrying that URL; click an in-page anchor whose matching heading id
  exists (a document carrying `[setup](#setup)` against the id the
  renderer emitted for its "Setup" heading) — no navigation, no re-read
  and no re-render, and the view scrolls to that heading (the half O36
  activated — heading ids arrived as FR-036, so a target now exists to
  scroll to); click an anchor with no matching target — no navigation,
  no re-read, no re-render and no scroll (the unchanged routing-only
  half of FR-022's rule; the claim this leg used to carry — "heading-id
  emission is explicitly deferred under Scope's fence (vi), so no target
  exists" — is superseded by this round, old text quoted here).
- **AC-028 (FR-023):** Given a fixture with `rust`- and `ts`-tagged fenced
  code blocks, When checked headless, Then the tagged fences render
  token-colored output (engine-appropriate unit), a fence tagged with an
  unknown language renders as a plain block with no diagnostic badge, the
  gate runs counted zero with the engine's dependency and license recorded
  in `deny.toml`, `system.md` and `tools/verify.mjs` in one motion, and
  NFR-PERF-001 (≤ 2.0 s) and NFR-PERF-002 (≤ 300 ms) re-measure unchanged
  with highlighting ON; Owner-run step, last stage: open the fixture in
  the live application — the rust and ts blocks show colored tokens;
  switch through dark, bright and system — every highlighted block stays
  legible (DS-012's contrast method); select a highlighted block's text
  and copy — the exact code text is on the clipboard.
- **AC-029 (FR-024):** Given the application running with a document open,
  When the user opens the View menu, Then its second submenu lists exactly
  the three layout entries Infinite, DIN A4 Portrait and DIN A4 Landscape
  — beside the fullscreen toggle, the zoom entries and Fit Width (FR-035),
  the skins living in their own submenu (FR-017's O23 grouping) — with the
  current mode marked (Infinite on a
  fresh launch); When the user chooses DIN A4 Portrait, Then the sheets
  appear as FR-019 defines — 210 mm wide at default zoom — and the View
  mark moves to DIN A4 Portrait; When the user chooses DIN A4 Landscape,
  Then the sheets appear 297 mm wide at default zoom and the mark follows;
  When the user chooses Infinite, Then the continuous default returns and
  the mark follows; And
  the window header carries no layout toggle control. Headless legs, named:
  source-level checks behind the gate (lint and TypeScript checks counted
  zero) assert the menu-building source declares the three layout entries and
  the header markup carries no `#mv-layout` control — there is no JS unit
  runner, so every runtime observation above is the owner-run step, last
  stage: perform the selections with the mouse and read the sheets and the
  marks (which crossing carries the click is FR-024's cited question —
  design's and architecture's pick, never a hack). The second-submenu shape
  supersedes the flat one this scenario used to assert — "it lists exactly
  Infinite and DIN A4 alongside the three skins".
- **AC-030 (FR-025):** Given a running session with skin **dark**, a
  non-default zoom and layout **DIN A4 Portrait** set, When the application
  is quit and relaunched, Then the surface is dark, the zoom level is the
  one set, the sheets are portrait DIN A4, and the View menu's marks read
  dark and DIN A4 Portrait — all three view values restored and the menu
  agreeing (the other two records — recent list, reading position — ride
  the legs below); Given no stored values
  (a first run or an empty store), When the application launches, Then the
  launch defaults apply — system skin, default zoom, infinite layout — and
  the marks say so; And the NFR-PERF-003 and NFR-PERF-001 tests still pass
  with persistence present (AC-012, AC-010 — no new numbers). Headless
  legs, named: source-level checks behind the gate assert a stored record
  is read at launch and the launch-default paths exist (skin, zoom and
  layout keys; defaults applied on an empty store) — there is no JS unit
  runner, so the restore legs are the owner-run step, last stage: set the
  three view values, quit, relaunch, read them back with the marks, then clear
  the store (or use a fresh profile) and launch again for the defaults;
  And Given two documents opened in sequence, When the app is quit and
  relaunched, Then the File menu's recent list still carries both,
  most-recent-first, and choosing one opens that document (headless pin:
  the store holds paths, never content); Given a long document scrolled
  past its start, When the app is quit, relaunched and that document
  reopened, Then the view restores the position (content-hash hit), and
  Given the same document edited on disk, When it is reopened, Then it
  opens at the top (hash miss — no stale position) — the item-11 and
  item-15 legs, owner-run at the last stage.
- **AC-031 (FR-016):** Given a document displayed in the windowed viewer,
  When the user opens the View menu and chooses the fullscreen toggle, Then
  the view fills the screen with that document still displayed — no reload,
  no re-open, the previously selected skin still applied — **with the menu
  bar GONE (File/Edit/View/Help absent)** — and When that toggle is chosen again,
  Then the previous windowed size and position are restored with the
  document still displayed **and the menu bar RESTORED**; And when
  enter→exit cycles alternate the two routes (menu in, chord out, chord in,
  menu out), Then every step reaches the same window state with the document
  displayed throughout — both routes drive one and the same toggle — **the
  menu bar following every step (gone on each entry, restored on each exit,
  on both routes)** — while relaunching starts windowed as AC-021 states
  (fullscreen is still not remembered).
  Headless legs, named: source-level checks behind the gate (lint and
  TypeScript checks counted zero) assert the menu-building source declares
  the fullscreen entry in the View menu's second group and that its handler
  is a shell-side window call (no message crossing added for the route),
  **and assert the menu-hide sync the clause above observes: the shell's
  window-event handler re-derives menu visibility from the two authoritative
  getters on both the resize and the move observable and applies it directly
  at the menu route's toggle — stateless (no stored state, no mirror), no
  polling (no timer) and no message crossing of its own** — there is no JS
  unit runner, so every runtime observation above is the owner-run step,
  last stage: perform the menu route in the live application, read the
  window state, the document's presence and the menu bar's visibility on
  each step (gone on entry, restored on exit, on both routes), and note
  whether design gave the entry a mark or made it a plain action (FR-016's
  flagged question) and whether the mark — if any — stayed true after a
  chord-driven change. This is FR-016's second scenario: AC-021 covers the
  chord route (O36's Esc legs were added THERE, in this round — this
  scenario's own scope unchanged).
- **AC-032 (FR-018):** Given a document at default zoom, When the user opens
  the View menu and chooses Zoom In, Then the content scales up by the same
  measured step the Ctrl++ chord produces (the two routes drive one
  behavior); When Zoom Out is chosen, Then the scale steps back down; When
  Reset is chosen, Then the rendering returns exactly to the pre-zoom
  default — the same computed scale and layout as before the first zoom
  step, exactly as Ctrl+0 does; When Zoom In is chosen repeatedly at the
  maximum, Then the scale stays at the maximum — clamped, no error, no wrap;
  And Given a non-default zoom set from the menu, When the application is
  quit and relaunched, Then it starts at that non-default zoom — the menu
  route writes the same single value FR-025 remembers (with no stored zoom,
  a launch starts at the default scale). Headless legs, named: source-level
  checks behind the gate (lint and TypeScript checks counted zero) assert
  the View menu's three zoom entries are declared, and — whichever reach
  mechanism design picks from FR-018's cited candidates — that it stays
  inside the closed message set; there is no JS unit runner, so the scale,
  clamp, reset and relaunch observations are the owner-run step, last stage:
  perform the three entries in the live application, reading the scale
  before, between and after. This is FR-018's second scenario: AC-023
  covers the chord route (O36's Ctrl+wheel and readout legs were added
  THERE, in this round — this scenario's own scope unchanged).
- **AC-033 (FR-026):** Given the application running (with a document open
  and, separately, with none), When checked headless, Then a credits source
  exists in the repository and names every direct third-party dependency of
  `package.json`'s dependency list and of the Cargo manifests (the
  project's own workspace crates excepted) with its license, each license
  matching what the locked tree (`package-lock.json` / `Cargo.lock`)
  records — the credits consistent with the locked tree, under C-005's
  gate — plus the author credit "Author: Norbert Nopper" present — and
  the menu source declares the Help submenu with its About
  entry; Owner-run step, last stage: open Help → About in the live
  application — the credits are visible, listing the components and their
  licenses with the author credit among them, with no document open as
  well as with one.
- **AC-034 (FR-019 — true pagination; FR-019's second scenario):** Given a
  document open in DIN A4 portrait at default zoom, When it is viewed,
  Then no rendered content crosses a sheet's bottom edge — content ends at
  the page end and resumes on the next sheet — the sheets measure 210 mm
  wide, and the sheets displayed are exactly those the content needs:
  every sheet carries content (no empty trailing sheet; a partially filled
  last sheet is the expected tail); the same with DIN A4 landscape (297 mm
  wide); Given a non-default zoom in an A4 mode, When zoomed, Then
  content still never crosses a page end at the scaled geometry; Given
  the same document in infinite mode and in an A4 mode, When the user
  searches a planted term, Then the match set and the count are identical
  in both modes, and next/previous in the paginated mode lands on the
  match with the indication on it — re-derived after the mode switch,
  never stale; and **the print leg, which is O30's goal made observable**
  ("the goal is, when it is dina4, that i can properly print it!"): Given
  an A4 paginated mode active, When the user presses Ctrl+P, Then the
  print preview shows the same N sheets with the same page breaks as the
  screen, content never crossing a page end on paper either (on A4 paper,
  the dialog being where the paper choice lives), with no blank and no
  double-paginated sheets — the printed pages matching the on-screen
  sheets. Headless legs, named — and what is headless here is SOURCE, not
  geometry: this project has no JS unit runner and no browser harness, so
  the gates are source-level — the shipped frontend source carries the
  pagination path for both A4 values; the band-era assertions are
  re-derived to the pagination truth with the gate's census delta recorded
  (a re-derived pin, never a silent swap); FR-020's `@media print` checks
  stay green (AC-025's hide-list and light-surface rules unchanged); and
  the print rule's band-era flattening ("the browser's natural
  fragmentation", `max-width: none` / `zoom: 1` / `width: auto`) is
  reconciled with pagination in source per FR-020's supersession. The
  page-break geometry, the page count and tail, the zoom and find legs,
  and the printed match itself are the OWNER-RUN step, last stage: count
  the sheets against the content at default zoom and again after a zoom
  step (no crossing either way), run the same find in infinite and in the
  paginated mode and compare the counts, then A4 mode → Ctrl+P and
  compare the preview's sheets with the screen's — same N, same breaks —
  in both orientations and both skins (page ends staying clearly
  readable). AC-024 covers the mode set, geometry, round trip and
  relaunch (its O36 page-position legs were added there, in this round).
- **AC-035 (FR-027):** Given fixture `basic.md` open in the viewer, When
  the window is looked at, Then the title carries `basic.md`; When fixture
  B is opened (dialog, drop or link — any route), Then the title follows to
  B's name and no longer names A; Given no document displayed (fresh
  launch, or after Close), Then the title reads the application name;
  Headless leg: the title is set shell-side (source pin on the shell's
  title call) and the page receives no path for it. Owner-run step, last
  stage: read the title across those three states in the live
  application.
- **AC-036 (FR-028):** Given the fixture in infinite mode, When End /
  Ctrl+End is pressed, Then the view jumps to the document's end, and
  Home / Ctrl+Home back to its beginning; When PageDown / PageUp is
  pressed, Then the view moves one screenful forward / back; Given the
  same fixture in DIN A4 portrait (and landscape), When the keys are
  pressed, Then Home lands on the first sheet, End on the last, PageDown
  advances exactly one sheet, PageUp retreats one — and FR-019's readout
  agrees at each landing (n/m true to the position). Native fall-through
  or frontend handler delivers the same observations; which one did is
  recorded as the probe's answer. Owner-run probe, last stage (both
  layout families — the live key behavior is native).
- **AC-037 (FR-029):** Given a fixture with `#`, `##`, `###` headings,
  When the TOC pane is viewed, Then the headings are listed in document
  order with levels distinguishable; When the third entry is chosen, Then
  the view moves so that heading is displayed; Given a second document
  opened, Then the pane re-derives to its headings; Given a fixture with
  no headings, Then the pane shows empty, with no error; Headless leg:
  the pane derives from the presented DOM with no heading-id or slugger
  dependency (source pin — element-view scrolling, the fence stays shut).
  Owner-run legs, last stage: the open, choose and re-derive observations
  in the live application.
- **AC-038 (FR-030):** Given three documents opened in sequence (A, B,
  C), When the File menu's recent list is read, Then it shows C, B, A —
  most-recent-first, each path once; When A is re-opened, Then A moves to
  the front and still appears once; Given the app quit and relaunched,
  When the list is read, Then the entries survive (FR-025's leg) and
  choosing one opens that document rendered and watched; Given an entry
  whose file was renamed away, When chosen, Then FR-006's visible error
  appears, the window stays responsive, nothing crashes; Headless leg:
  the store holds paths only (no content field) and the menu construction
  builds the list. Owner-run click-through, last stage.
- **AC-039 (FR-031):** Given documents A then B displayed (as two tabs
  under O41, or A → B via a local link inside one tab), When File → Back
  is chosen, Then A is displayed again — its EXISTING tab activating where
  it is still open, never a duplicate tab — and a disk edit to A
  afterwards refreshes into the view (A's watch never released under the
  tab model; under the link path, re-armed by the step as before); When
  Back is chosen again, Then nothing moves — no error, no
  blank view (history empty); Given only one document ever opened, When
  Back is chosen, Then it is inert from the start; Headless legs: no
  history field in any message payload (shell-side pin — no crossing),
  the menu construction declares Back WITH the chord text **Alt+←**, a
  frontend key arm DOES claim Alt+← and emits `back` (the bridge's
  `Alt+ArrowLeft` arm — label and arm present together), and
  the contract carries exactly seven messages (an EIGHTH fails this
  pin; the pre-grant wording this leg carried — "declares Back with NO
  chord text … no frontend key arm claims Alt+←, the contract still
  carries exactly five messages" — expired with AR-3 at `26bbdc2` and
  the implementation at `8fab1e6`, quoted here as the record). Owner-run menu
  legs, last stage.
- **AC-040 (FR-032):** Given ONE document displayed (the only tab), When
  File → Close is chosen, Then the view returns to the empty state, the
  window stays open, and the title shows the application name (FR-027);
  Given TWO tabs with A active (O41's amendment), When Close is chosen,
  Then A's tab closes and B's document is displayed — never the empty
  state — with the title naming B's file; Given that
  just-closed file edited on disk, When watched, Then the view does NOT
  resurrect it (the watch was released — closed stays closed); Given the
  empty view with history, When Back is chosen, Then the last history
  entry re-opens (FR-031's rule held); Given the empty view, When Close
  is chosen again, Then nothing happens — no error; Headless legs: the
  menu declares Close WITH the chord text **Ctrl+W**, the shell's close arm re-presents empty inside the
  existing message class (the seven-message pin holds), and Ctrl+W's chord
  arm is PRESENT and dispatches into the SAME implementation File →
  Close runs (post-grant pin, like
  AC-039's; the pre-grant wording this leg carried — "the five-message
  pin holds … Ctrl+W's chord arm is ABSENT until its architecture grant
  (negative pin)" — expired with AR-3 at `26bbdc2` and the
  implementation at `8fab1e6`, quoted here as the record). Owner-run: the close legs live, last stage; the Ctrl+W
  chord is a shipping route now, advertised as one — FR-034's truth
  floor is the check that keeps the listing honest.
- **AC-041 (FR-033):** Given fixture B displayed, When File → Properties
  is chosen, Then a dialog shows B's exact file name, a size equal to the
  file's byte size, and a modified time matching the filesystem's;
  Given no document open, When Properties is chosen, Then no dialog
  appears and no error fires; Headless leg: the dialog's source reads
  file metadata shell-side, with no path or metadata in any message
  payload (the no-path pin, as FR-039 bounds it: no path in ANY payload
  except the tab-tooltip display field; the dialog writes none).
  Owner-run dialog reading, last stage.
- **AC-042 (FR-034):** Given the application running (with and without a
  document), When Help → Keyboard Shortcuts is chosen, Then a static
  dialog appears listing the floor's routes (Ctrl+O, Ctrl+F, F3/Ctrl+G,
  F11/Ctrl+Cmd+F, Esc, the zoom keys and Ctrl+wheel, Ctrl+P, Ctrl+R/F5,
  the navigation keys); When two listed chords (Ctrl+F, F11) are pressed,
  Then each performs what its listing claims (the truth floor); Headless
  legs: the menu declares the entry, the static content covers every
  floor chord — including the granted **Alt+←** and **Ctrl+W** lines,
  each with a shipping arm — and NO listed chord is armless (the
  pre-grant leg "NO pending chord (Ctrl+W, Alt+←) appears in the list"
  expired with AR-3 at `26bbdc2` + `8fab1e6`: those two are listed
  now; the discriminator is unchanged — a listed chord with no shipping
  arm fails the check). Owner-run open
  and spot-check, last stage.
- **AC-043 (FR-035):** Given infinite mode in a wide window, When read,
  Then the content's width follows the window (O26's default leg —
  unchanged); When View → Fit Width is chosen, Then the content re-lays
  out at a bounded reading measure (line length observably under the
  window width, nothing lost or clipped); When chosen again, Then the
  window-width default returns (clean round trip); Given DIN A4 active,
  When checked, Then the sheets still measure 210 mm / 297 mm at default
  zoom and no fit-width state exists there; Given a relaunch, Then the
  default is active (session-only); Headless legs: the toggle's handler
  exists in the page source and no store key exists for it. Owner-run
  legs, last stage.
- **AC-044 (FR-036):** Given a fixture whose headings include two
  "Setup" titles, When checked headless, Then every heading carries a
  unique id (the second slug disambiguated, not overwritten); When
  copy-heading-link is invoked on the first "Setup" heading, Then the
  clipboard holds the exact `#…` fragment matching the id the renderer
  emitted (compared against it headlessly); When go-to-heading is invoked
  and a deep heading is chosen, Then the view moves to display it
  (owner-run); Given a document carrying `[x](#setup)`, When that link is
  clicked, Then the view scrolls to the Setup heading with no navigation,
  no re-read and no re-render (FR-022's activated half — AC-027's
  updated leg); Headless legs: slugger/id emission present in the render
  path, the clipboard write riding the existing message, and the contract
  still at exactly seven messages. Owner-run legs, last stage.
- **AC-045 (FR-037):** Given a terminal in any folder, When the owner runs
  `MarkdownViewer --help` (spot-checking `-h`, `/?` and bare `?`), Then the
  usage text is written to stdout, the process exits 0 and no window opens;
  When run as `MarkdownViewer --version` (and `-v`), Then one version line
  naming `MarkdownViewer <version>` is written to stdout, the process exits 0
  and no window opens; When run as `MarkdownViewer --bogus`, Then stdout
  carries nothing, stderr carries a line naming `--bogus` plus a usage hint,
  the process exits 2 and no window opens; Given the arguments `foo.md
  --bogus`, Then the switch decides — the usage error again (exit 2, no
  window), a file argument not saving the typo; Given `--help --bogus`, Then
  help answers (usage to stdout, exit 0) — the first switch wins; Given no
  arguments at all, When the owner starts the deliverable, Then the plain
  window opens with no document (AC-012's cold-launch leg), never a usage
  error; Given an instance already running, When the owner runs
  `MarkdownViewer --help`, Then it prints from its own terminal and exits 0 —
  never forwarded to the running instance. Headless legs, named: the intake
  decision's units — every signature and its exit code (0 / 0 / 2), the
  stdout-vs-stderr split, case-insensitive matching, first-switch-token
  decides wherever it sits, the usage error naming its argument, no switch →
  file arguments in order, no argument → plain window — plus the source
  checks the gate already counts. Owner-run legs, last stage: every stream
  and exit code above is read by the OWNER from the real executable — the
  executable is never agent-run.

- **AC-046 (FR-038):** Given file A displayed, When the owner opens file B
  by an open route (File → Open, drop, recent entry, warm
  `MarkdownViewer bar.md`, association), Then B is displayed in a NEW active
  tab while A remains open in its own tab — and no second window ever
  appears; Given file A displayed, When a local link to B is followed,
  Then B navigates A's tab in place (tab count unchanged) and File → Back
  returns to A (its watch switching per FR-022); Given tabs [A, B] with B
  active, When File → Back is chosen, Then A's EXISTING tab activates —
  never a duplicate tab — and B stays open; Given two tabs, When the owner activates the other tab, Then its
  document shows with its own scroll position retained, and Find's match
  count and Print act on the ACTIVE tab's document only; Given a
  background tab's file edited on disk, Then that tab's document refreshes
  without changing which tab is active; Given two tabs with A active, When
  Ctrl+W (or File → Close) is used, Then A's tab closes and B's document is
  displayed — never the empty view — and editing A's closed file afterward
  resurrects nothing (its watch released) while B's watch still works;
  Given a path already open in a tab, When any open route names it again,
  Then the EXISTING tab activates (no duplicate tab); Given multi-file argv
  `a.md b.md`, Then first-wins with `b.md` on stderr (unchanged by O41);
  Headless legs: the route unit (every open route yields tab-open; repeat
  path yields activate-existing; argv policy unchanged), the persistence
  pin (FR-025's remembered set still counts exactly five kinds and the tab
  set is not among them — relaunch restores skin/zoom/layout, not tabs),
  and the message pin (seven crossing messages, or an architecture grant
  recorded before any eighth — an ungranted eighth FAILS; no capability
  entry beyond the two). Owner-run legs live, last stage — the executable
  is never agent-run before it.

- **AC-047 (FR-039):** Given tabs open for documents in different folders
  (one in a NESTED directory), When the owner hovers the nested
  document's tab, Then a popup shows its FULL path — directory + file
  name, complete; When the owner hovers each other tab, Then each shows
  its own full path; When the pointer leaves the tab, Then the popup goes
  with the hover (no click involved anywhere); Given the hover, Then
  nothing is written and no storage key gains a path (FR-025's store rule
  intact). Headless legs: a source pin (the strip entry's tooltip text is
  fed from the payload's per-tab path field), the mirror round-trip of
  that field (string, fails closed otherwise), and FR-033's bounded
  boundary quoted (the ONLY payload path is FR-039's display field;
  history/ordinals/keys stay pathless). Owner-run hover legs, last stage —
  the executable is never agent-run.

- **AC-048 (FR-040):** Given the application running (with or without a
  document), When the owner chooses File → Exit, Then the application
  quits — the window closes and the process ends cleanly; Given a document
  displayed, When Exit is chosen, Then quitting writes nothing (C-003 —
  the view-settings record's writes already happened at their own seams);
  Headless legs: the menu declares the **Exit** leaf (id + plain label, no
  chord text), the arm routes to the exit call, and the greps hold (no new
  message in the closed set — still EIGHT — no capability beyond the two,
  no dependency). Owner-run quit legs, last stage — the executable is
  never agent-run.

- **AC-049 (FR-041):** Given a document with a local image beside it,
  When opened, Then the image renders in place; Given a missing image
  file, Then the alt text / broken affordance shows (never silent, never a
  crash); Given a traversal target (../outside.png), Then nothing renders
  and nothing outside the document tree is served (the route fails
  closed); Headless legs: the route serves document-scoped files only, no
  path leaks into any store, and the payload carries the reference.
  Owner-run image legs, last stage.
- **AC-050 (FR-042):** Given the security setting ENABLED (the delivery
  default), When a document with a REMOTE image is opened, Then the
  blocked-affordance shows and no request for it is made; When the user
  disables the setting, Then the remote image renders (fetched by the OS
  webview's own stack - AR-6a); Given the setting DISABLED and the app
  relaunched, Then it stays disabled (the sixth remembered kind); Given
  it re-enabled and relaunched, Then remote images are blocked again;
  Headless legs: the settings record's sixth key + its default, the
  route's fail-closed/cap units + the render-surface blocked-marker
  source pin, and the mirror/wire round-trip for the persistence. Owner-run legs, last stage - the
  executable is never agent-run.
- **AC-051 (FR-043, O45):** Given a rendered document with a
  document-relative link, When the pointer rests over it, Then the popup
  shows the target verbatim; Given a link the author titled, Then the
  popup shows the author's title; no absolute path ever appears; no
  request is made. Headless leg: the render-surface source pin (the
  title pass, the marker decode, the author-title precedence). Owner-run
  leg, last stage - the executable is never agent-run.
- **AC-052 (FR-044, O46):** Given a document-relative link, When
  right-clicked, Then the viewer's menu shows Copy / Select All /
  "Open in New Tab" and NO engine item (no save-as, no more-tools, no
  open-in-new-window); When activated, Then the target opens in a new
  tab - or activates the already-open tab (dedupe) - and the current tab
  keeps its place; Given a right-click over non-link text, Then
  Copy/Select All work; Given a right-click outside the rendered
  document, Then the behavior is unchanged. Headless legs: links.rs
  units (tab-marker routing) + the render-surface source pin. Owner-run
  legs, last stage - the executable is never agent-run.
- **AC-053 (the FR-022/FR-031 defect disposition):** Given a same-page
  `#fragment` link, When clicked, Then the view jumps to that heading
  (paginated or continuous) with no reload and no re-render; Given a
  document-relative link WITH a fragment (`other.md#section`), When
  clicked, Then the target document opens in-tab (FR-031's history push)
  and the view lands on that heading; Given `href="#"`, Then the view
  returns to the top. Headless legs: links.rs units (the fragment split:
  the path resolves, the fragment is carried, never path bytes) + the
  round-trip mirror (the optional payload field) + the render-surface
  source pin (the fragment-click branch, the payload-anchor jump).
  Owner-run leg, last stage - the executable is never agent-run.
- **AC-054 (FR-045, O47):** Given a tab that followed two links, When
  Back runs twice (chord, menu, or button), Then the two departed
  documents return in order; When Forward runs, Then the step forward
  returns; When a NEW navigation follows a Back, Then the forward branch
  is forgotten (the browser's new-branch rule); Given a same-document
  reload, Then neither stack moves; Given two tabs with independent
  histories, When the user switches tabs, Then each tab's Back/Forward
  depths follow ITS OWN history; Given a tab closed, Then its history is
  gone; and a step NEVER opens a new tab (the tab navigates in place).
  Headless legs: the state units (the transition walk), the route units,
  the mirror round-trip (25/12/14). Owner-run legs, last stage - the
  executable is never agent-run.
- **AC-055 (FR-045's buttons, O47):** Given the tab strip, Then the
  Back/Forward button pair is PRESENT at all times; When the active
  tab's stacks are empty, Then the matching button is disabled; When a
  step is available, Then it enables; When clicked, Then the same
  navigation runs as the chord (one primitive, three routes). Headless
  legs: the markup + wiring source pins (render-surface), the TabInfo
  depth fields in the mirror. Owner-run leg, last stage - the executable
  is never agent-run.
- **AC-056 (FR-046, O49):** Given a `.mmd` or `.mermaid` file, When
  opened by ANY route (File -> Open, drop, argument line, OS
  association), Then it renders as the ONE diagram it contains; Given a
  broken one, Then FR-007's block badge shows, never a crash; Given
  `report.MD` / `report.MMD` casing variants, Then the accepted set
  matches the dialog filter (FR-015's parity); tabs, history, positions
  and the watcher behave as for `.md`. Headless legs: the mdcore wrap
  unit (fence safety), the accepted-set + case-parity unit, the filter
  pin, the register/unregister mirror-pair probe. Owner-run legs, last
  stage - the executable is never agent-run.

## Open Questions

Not requirements — undecidable at this stage or deliberately left for the owner:

- **Q-001:** Which minimum OS versions must be supported (e.g. Windows 10+, a
  macOS floor, a glibc baseline for Linux)? Affects the stack choice; answer at
  system stage.
- **Q-002 (re-disposed by O17):** the explicit side is now **required** —
  O17 asks for a reload, derived as FR-021 — and the automatic side is
  already the viewer's file watch (NFR-PERF-002's trigger, unchanged by
  FR-021: the watch refreshes when the file changes on disk, reload is the
  manual sibling). What the question asked is therefore settled as
  requirements: both refresh routes exist, each under NFR-PERF-002's stated
  budget.
- **Q-003 (re-disposed by O44):** must rendering work fully offline (all
  mermaid/math assets bundled), or may the first render fetch assets over
  the network? RE-DISPOSED: rendering stays fully offline - all
  mermaid/math/highlight assets remain bundled and nothing in the RENDER
  pipeline fetches - with the ONE bounded exception the owner ordered
  (O44): remote IMAGE content follows the user's security setting
  (FR-042, blocked by default, fetched by the OS webview's own stack
  when disabled - AR-6a, images only, no script). The exception is a
  content feature, not a
  rendering dependency.
- **Q-004:** Which Markdown dialect/fidelity is expected (plain CommonMark vs
  GitHub-flavoured with task lists, strikethrough, footnotes)? The owner did not
  specify; it determines the test fixtures.
- **Q-005 (re-disposed by O32):** the packaging story is **NOT NEEDED** —
  settled by the owner's word: "the executables are sufficient, so remove
  the installer part" (O32). The portable executables (FR-009) are the
  deliverable; the `.md` association is carried by the standalone owner-run
  registration scripts (FR-010), not by packaging; so no installer format,
  distribution channel, package-manager packaging or auto-update is
  required *or* deferred — the question is closed, not parked at
  system/architecture. (Superseded text, kept as the record of what O32
  removed — pre-O32: "association registration (FR-010) now makes a
  packaging story that supports the association **required**: each
  platform's deliverable must carry whatever creates the `.md` association —
  a bundle-declared document type, a registration step, or an installer
  step; the form is a system/architecture decision. Still open and
  deliberately deferred to system/architecture: installer formats and
  distribution channels, package-manager packaging and auto-update — the
  owner has asked for nothing beyond association support.")
- **Q-006 (re-disposed by O8, then by O36):** the dark-theme item formerly
  listed here is **required** — O8 asks for dark, bright and system skins,
  derived as FR-014 (so it is no longer a nice-to-have and no longer out of
  scope). The other two extras the owner may still want to request
  explicitly were the table-of-contents sidebar and the recent-files list —
  both are now **required** too: O36's pick lifts them (items 10 and 11),
  derived as FR-029 (table of contents, element-view scrolling so the
  Scope fence stays shut) and FR-030 (recent files, widening FR-025's
  remembered set), carrying the review's §4 dispositions verbatim —
  "TOC sidebar → LIFT (recommended; COULD, strong)" and "Recent-files
  list → LIFT (recommended; COULD, medium)". What stays OUT of this
  document is exactly one of the original three: **export to PDF — KEEP
  DEFERRED** (the review's §4 disposition 2, carried: "PDF export → KEEP
  DEFERRED (recommended)", because the user need is already met by the
  print path — Ctrl+P reaches the OS "Print to PDF" through FR-020's
  real-sheet print — while a dedicated export would write files, which
  sits in C-003's "no saving" orbit). Re-evaluate only if the owner asks
  for programmatic or batch export, which would be a different product
  question; until then export-to-PDF is deferred, and nothing else is
  parked here.
- **Q-007 (re-disposed by O36):** mermaid **source** copy on request —
  now **required**: the owner's pick of item 26 grants the request this
  question parked ("for the owner to request if wanted" — requested, in
  O36), so FR-013(ii) carries the flip, old → new, and the affordance
  SHALL exist. The review's §4 disposition 5 rides along, quoted:
  "Q-007 (mermaid source copy) → owner's parked item, surfaced as row D9
  — a cheap S lift whose only cost is flipping FR-013(ii)'s 'SHALL NOT'".
  The question is closed, not parked: superseded by FR-013(ii)'s new
  text, which quotes both sides.
