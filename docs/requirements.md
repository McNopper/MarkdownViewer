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
"Source: O1…O12"). Anything the owner's text does not support is either absent or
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
only; it adds no product feature (C-006).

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
  simple dialog, not a custom file browser — no preview pane, no recent-files
  list, no file-management actions (any of those would exceed the owner's
  words). The other two routes into this same rendered state are unaffected:
  the association launch (FR-011) opens with **no** dialog at all, and
  drag-and-drop (FR-015) is the gesture route.
  - Source: O1 — "It should be a markdown viewer…" (open a file, render it);
    O10 — "or just has a simple file open dialog" (the in-app mechanism).
  - Oracle: invoke File → Open… — the native single-file open dialog appears;
    pick a fixture file whose first line is `# Title`; the view shows a
    styled heading "Title" and no literal `#` marker.

- **FR-002 (switch documents).** WHEN the user opens a different file while a
  document is displayed, the MarkdownViewer SHALL replace the current view with
  the newly opened document.
  - Source: O1 — a viewer lets the user open a file.
  - Oracle: open file A, then file B; the view shows B's content and none of A's.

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

- **FR-010 (default Markdown handler).** WHERE MarkdownViewer is installed on
  a target platform, the deliverable SHALL register MarkdownViewer as an
  operating-system handler for Markdown files (`.md`) on Windows, Linux and
  macOS, and the user SHALL be able to make MarkdownViewer the **default**
  handler for those files, so that opening a Markdown file from the file
  manager launches MarkdownViewer. The per-platform mechanism class may be
  named as options — Windows shell/registry association, Linux `.desktop`
  entry with a Markdown MimeType set as default via `xdg-mime`, macOS
  `Info.plist` document type registered with Launch Services — while the
  exact mechanics are decided at system/architecture stage. Registration
  support is what makes a packaging story required (see Q-005); installer
  formats, distribution channels and auto-update remain deferred.
  - Source: O7 — "this should become my default Markdown viewer".
  - Oracle: on each platform, after installation the OS lists MarkdownViewer
    among the handlers for `.md` files, and after the user designates it the
    default handler, double-clicking a `.md` file in the file manager launches
    MarkdownViewer — both states observable through that platform's own
    handler query or file-manager "Open with" UI.

- **FR-011 (launch with file path).** WHEN the operating system launches
  MarkdownViewer with a Markdown file path (double-click, right-click → Open,
  or any equivalent association-triggered launch), the application SHALL open
  a window showing that file's rendered content, with **no intervening
  open-file dialog**. This is the association-entry counterpart of FR-001: it
  lands in the same rendered state the in-app open produces, while FR-002
  (switching documents inside a running instance) and FR-006 (a file that
  cannot be read) continue to apply unchanged. This launch path is measured
  against the existing envelopes — NFR-PERF-003 (window shown and interactive
  within 1.5 s of cold launch) and NFR-PERF-001 (first fully rendered frame
  within 2.0 s) — and introduces no new numbers.
  - Source: O7 — "right clicking and fast opening and rendering" (path in,
    rendered window out, no dialog, within the existing speed budgets).
  - Oracle: with MarkdownViewer associated, double-click a fixture `.md` file
    in the file manager; a window opens showing the file rendered and no
    open-file dialog appears, and a cold-start launch meets NFR-PERF-003 and
    NFR-PERF-001 as stated there.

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
  stays consistent with FR-003 keeping its source out of view. Search
  introduces no new time budget: with the find feature present,
  NFR-PERF-001 (first fully rendered frame of the 1 MB document ≤ 2.0 s) and
  NFR-PERF-002 (re-render ≤ 300 ms) SHALL still hold as stated — the feature
  must not push these existing envelopes out of range.
  - Source: O8 — "text search" (the envelope non-regression: O4 — "Load and
    rendering speed is key").
  - Oracle: open a fixture containing a planted term with a known match
    count N; invoke find and enter the term — all N occurrences are
    indicated, the count reads N, and repeated next (then previous) visits
    every occurrence in document order with wrap-around; enter an absent
    term — the count reads zero with a no-match indication. Then run the
    NFR-PERF-001 and NFR-PERF-002 tests unchanged: both pass with the find
    feature present (no new numbers introduced).

- **FR-013 (copy content).** The MarkdownViewer SHALL let the user copy each
  of the three content forms O8 names, each putting a precisely defined
  payload on the system clipboard:
  (i) **selected document text** — WHEN the user selects text in the rendered
  document and invokes the platform-standard copy command (Ctrl/Cmd+C or the
  context menu's Copy), the MarkdownViewer SHALL place exactly the selected
  text, as displayed, on the clipboard as plain text. No new control is
  needed: the rendered document is already selectable text, so the
  requirement is that selection-copy works and reaches the clipboard.
  (ii) **the rendered mermaid content** — WHEN the user activates the copy
  control on a rendered diagram, the MarkdownViewer SHALL place image data of
  that rendered diagram on the clipboard, and SHALL NOT place the mermaid
  source there. Reasoning, because FR-003's oracle says the mermaid source
  text is not shown after rendering: selection-copy cannot reach the source
  (there is no source text in the view to select), and the owner asked for
  "the rendered mermaid" — what is rendered is the diagram, so the payload is
  the diagram as an image. A source-copy affordance is deliberately not
  provided: it would go beyond O8's wording; if the owner later wants mermaid
  source on request, that is a new requirement (parked as Q-007).
  (iii) **math content** — WHEN the user activates the copy control on a
  rendered formula, the MarkdownViewer SHALL place that formula's original
  markup exactly as written in the document, `$…$` / `$$…$$` delimiters
  included (e.g. `$$\int_0^1 x\,dx$$`), on the clipboard as plain text.
  Reasoning: the rendered glyphs do not survive a plain-text selection
  faithfully (layout, super-/subscripts and ordering are lost), while the
  markup is reachable from the original file — it exists there even though
  FR-004/FR-005 keep it out of view — and pastes back into any Markdown
  document unchanged. That asymmetry with (ii) is deliberate: mermaid's
  source is unreachable after rendering (FR-003), so the diagram travels as
  an image, while a formula's original markup is itself the reusable payload
  — it pastes back into any Markdown document unchanged — and an image of
  the rendered expression would be neither searchable nor reusable, so image
  copy is deliberately not offered for formulas.
  The block-level copy control (one per rendered diagram and one per rendered
  formula) is the minimal affordance for (ii) and (iii); its placement and
  appearance belong to the design stage. In every case copying writes only to
  the system clipboard — no document or file is modified — so copy is not
  editing and C-003 stands untouched.
  - Source: O8 — "copy function e.g. text or the rendered mermaid or math
    content."
  - Oracle: (i) select a known phrase in a rendered paragraph, copy, and read
    the clipboard — it holds exactly that phrase as plain text; (ii)
    activate the copy control on the fixture's rendered flowchart — the
    clipboard contains image data depicting that diagram and contains no
    mermaid source text; (iii) activate the copy control on the fixture's
    `$$\int_0^1 x\,dx$$` block — the clipboard text is exactly
    `$$\int_0^1 x\,dx$$`. In all three cases no file on disk changes
    (checksum before/after identical), so C-003 holds.

- **FR-014 (display skins).** The MarkdownViewer SHALL provide exactly three
  skins — **dark**, **bright** (the light skin), and **system** — and SHALL
  apply the selected skin at runtime to the whole window: title bar/chrome,
  document background, text, and controls. **system** follows the operating
  system's color preference (`prefers-color-scheme` or the platform's
  equivalent), including a preference changed while the application is
  running. WHEN the user selects a different skin, the MarkdownViewer SHALL
  switch the appearance immediately while the current document stays
  displayed — no reload and no file re-open. WHEN the application starts it
  SHALL default to **system**, and the previous session's selection SHALL NOT
  be remembered: every launch begins in system mode. This no-memory behavior
  is a deliberate requirement, not an omission — O8 asks for the three skins
  but says nothing about remembering a choice, and keeping the choice
  session-only preserves the system-stage decision SW-007 (no persisted
  application state); making it stick would be a new requirement. The skin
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
    **system** (matching the OS), proving the choice was not remembered.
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
  - **A drop is a switch under FR-002.** The dropped document replaces the
    current one wholesale: the view shows the new document and none of the old
    one's content or badges (FR-002's replace semantics, unchanged), and the
    file watch follows — the previous document's watch is released and the
    dropped path becomes the watched path — so the refresh path
    (NFR-PERF-002's trigger) tracks the document now displayed, not the one
    that was.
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
  - **The condition "if the markdown is open" is the case O10 names, not a
    restriction.** With a document displayed is the case that must work; the
    same drop into the empty view is the same open route with nothing to
    replace, so no separate requirement for it is invented either way.
  - Source: O10 — "if the markdown is open, that one can drag and drop a
    document into the view…" (a second, gesture-based open route for the
    already-running viewer).
  - Oracle: with file A displayed, drag fixture file B (a `.md`) onto the view
    and drop it — B's content is rendered and none of A's remains, and a
    change to B on disk then refreshes into the view (the watch follows the
    dropped path); drag a non-Markdown file (a `.png`) or a folder onto the
    view — a visible error appears per FR-006, the window stays responsive,
    nothing crashes and nothing is silently swallowed, and dropping a valid
    document afterwards opens it; checksums of all involved files before and
    after every drop are identical (open only — nothing written, moved or
    imported).

- **FR-016 (full screen).** WHILE a document is open, WHEN the user invokes
  the fullscreen trigger — the platform-conventional fullscreen chord, **F11**
  on Windows and Linux and **Ctrl+Cmd+F** on macOS, the chord browsers and
  media viewers already use — the MarkdownViewer window SHALL enter fullscreen:
  the view fills the screen and the document currently displayed stays
  displayed. WHEN the user invokes the same chord again, the window SHALL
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
  - **Skins — FR-014 untouched.** The selected skin applies in fullscreen and
    a skin switch works there exactly as in the windowed view; the
    session-only rule is unchanged — neither the skin choice nor the window
    state is remembered across launches (SW-007's no-persisted-state rule
    stands), so a fresh launch starts windowed.
  - **Search — FR-012 unaffected.** The find bar works the same in fullscreen;
    the toggle changes no document text, so search results are unaffected.
  - **No new numbers.** Fullscreen introduces no new time or size budget: it
    happens in an already-running window (NFR-PERF-003 does not bind — nothing
    launches), a toggle opens and refreshes no document (NFR-PERF-001 and
    NFR-PERF-002's triggers are not re-armed), and with the feature present
    the stated envelopes SHALL still hold as stated.
  - Source: O11 — "also, feature: full screen".
  - Oracle: with a document displayed in the windowed viewer, invoke the
    chord — the view fills the screen with that document still displayed (no
    reload, no re-open) and the skin selected beforehand still applied;
    while fullscreen, select a different skin — the surface switches as
    AC-019 requires — and open the find bar and locate a planted term —
    search works as in the windowed view (FR-012 unchanged); invoke the chord
    again — the previous windowed size and position are restored with the
    document still displayed; repeat the enter→exit cycle at least twice, the
    document staying displayed throughout, and perform the exit with the
    chord alone (no title-bar or window-chrome button used or needed).
    NFR-PERF-001 and NFR-PERF-002 run unchanged with the feature present (no
    new numbers introduced).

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
stated envelopes SHALL still hold as stated. Thresholds marked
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
  `C:\Temp\HephaestusTest\MarkdownViewer`.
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
    with the FR-010 registration material that ships as part of them — are the
    only shipped artifacts.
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
  stated so the boundary cannot quietly widen: if installing MarkdownViewer
  ever requires *us* to redistribute a platform runtime (a webview
  bootstrapper, for instance), that redistributed piece becomes a component
  we ship and falls under this constraint. Stated outright, because this is
  where it bites: under today's packaging, redistributing WebView2's
  bootstrapper would put an off-FOSS component in our shipped set and fail
  C-005.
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

- **A-001:** Input documents are local files on the user's machine, in Markdown.
  (Source: O1 — "open a file, render it".)
- **A-002:** A rendering pass is deterministic for a given file: the document as
  opened is what is shown, with no live collaboration or remote state.
  (Source: O1/C-003.)

## Acceptance Criteria

Given/When/Then scenarios, one per functional and non-functional requirement
(AC-001…AC-021 below, mapping 1:1 onto FR-001…FR-016 and the five NFRs).
Constraints and assumptions are checked via the Oracles stated alongside
them rather than by separate scenarios; together, those scenarios and
Oracles are what the verification stage at the end of the pipeline
executes.

- **AC-001 (FR-001):** Given the fixture `basic.md` starting with `# Title`,
  When the user invokes the open command (File → Open…) and picks it in the
  simple file open dialog, Then the dialog appears and, after the pick, a
  formatted heading "Title" is displayed with no literal `#` marker visible.
- **AC-002 (FR-002):** Given file A is displayed, When the user opens file B,
  Then the view shows B's content and none of A's.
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
- **AC-015 (FR-010):** Given MarkdownViewer installed on a target platform,
  When the user makes it the default handler for `.md` files (by that
  platform's means), Then the OS lists it as a handler for Markdown files and
  double-clicking a `.md` file in the file manager launches MarkdownViewer —
  demonstrated on Windows, Linux and macOS.
- **AC-016 (FR-011):** Given a `.md` file in the file manager, When the user
  double-clicks it (or uses right-click → Open), Then a MarkdownViewer window
  opens with that file rendered and no open-file dialog appears; a cold-start
  launch additionally stays within the NFR-PERF-003 and NFR-PERF-001
  envelopes (AC-012, AC-010).
- **AC-017 (FR-012):** Given the 1 MB fixture containing a planted term whose
  match count N is known, When the user presses Ctrl+F (Cmd+F on macOS) and
  enters the term, Then every occurrence is indicated in the view, the count
  reads N, and next/previous walks all N matches in document order with
  wrap-around; When the user enters a term absent from the document, Then the
  count reads zero with a no-match indication; And the NFR-PERF-001 and
  NFR-PERF-002 tests still pass with search present (AC-010, AC-011 — no new
  numbers).
- **AC-018 (FR-013):** Given the rendered fixture document, When the user
  selects a known phrase and copies it (Ctrl/Cmd+C), Then the clipboard holds
  exactly that phrase as plain text; When the user activates the copy control
  on the rendered mermaid diagram, Then the clipboard holds image data of the
  diagram and no mermaid source text; When the user activates the copy control
  on the `$$\int_0^1 x\,dx$$` block, Then the clipboard holds exactly
  `$$\int_0^1 x\,dx$$`; And a checksum of the file on disk is unchanged
  before and after all three copies.
- **AC-019 (FR-014):** Given the OS color preference set to dark, When
  MarkdownViewer launches, Then the document surface is dark with light text;
  When the user selects bright at runtime, Then it becomes light with dark
  text while the document stays displayed; When the user selects dark, Then
  dark again; When the user selects system, Then the appearance matches the OS
  preference again; And Given dark was selected, When the app is quit and
  relaunched, Then it starts in system mode — the choice was not remembered.
- **AC-020 (FR-015):** Given file A displayed in the open viewer, When the user
  drags the fixture `.md` file B onto the view and drops it, Then B is
  rendered and none of A's content or badges remains (FR-002 switch), and a
  subsequent change to B on disk refreshes into the view (the watch follows the
  dropped path); When the user drags a non-Markdown file (a `.png`) or a folder
  onto the view, Then a visible error appears per FR-006, the window stays
  responsive, nothing crashes, the drop is not silently swallowed, and dropping
  a valid document afterwards opens it; And checksums of all involved files are
  unchanged before and after every drop — a drop opens, it never writes, moves
  or imports.
- **AC-021 (FR-016):** Given a document displayed in the windowed viewer, When
  the user presses F11 (Windows/Linux; Ctrl+Cmd+F on macOS), Then the view
  fills the screen with that document still displayed — no reload, no re-open,
  the previously selected skin still applied — and When the user presses the
  same chord again, Then the previous windowed size and position are restored
  with the document still displayed; And repeating the enter→exit cycle at
  least twice keeps the document displayed throughout, the exit is performed
  with the chord alone (no title-bar or window-chrome button used or needed),
  and relaunching starts windowed (fullscreen is not remembered — FR-014's
  session rule and SW-007 unchanged).

## Open Questions

Not requirements — undecidable at this stage or deliberately left for the owner:

- **Q-001:** Which minimum OS versions must be supported (e.g. Windows 10+, a
  macOS floor, a glibc baseline for Linux)? Affects the stack choice; answer at
  system stage.
- **Q-002:** Should the viewer reload automatically when the file changes on
  disk, or is an explicit re-open enough? The owner's text does not say; if
  auto-reload is wanted, NFR-PERF-002's budget applies to that trigger.
- **Q-003:** Must rendering work fully offline (all mermaid/math assets
  bundled), or may the first render fetch assets over the network? This affects
  both the speed budgets and the stack.
- **Q-004:** Which Markdown dialect/fidelity is expected (plain CommonMark vs
  GitHub-flavoured with task lists, strikethrough, footnotes)? The owner did not
  specify; it determines the test fixtures.
- **Q-005 (re-disposed by O7):** association registration (FR-010) now makes a
  packaging story that supports the association **required**: each platform's
  deliverable must carry whatever creates the `.md` association — a
  bundle-declared document type, a registration step, or an installer step;
  the form is a system/architecture decision. Still open and deliberately
  deferred to system/architecture: installer formats and distribution
  channels, package-manager packaging and auto-update — the owner has asked
  for nothing beyond association support.
- **Q-006 (re-disposed by O8):** the dark-theme item formerly listed here is
  now **required** — O8 asks for dark, bright and system skins, derived as
  FR-014 (so it is no longer a nice-to-have and no longer out of scope). The
  remaining extras the owner may still want to request explicitly —
  table-of-contents sidebar, export to PDF, recent-files list — stay out of
  this document as before: none of them is a requirement here.
- **Q-007 (stated, not in O8):** mermaid **source** copy on request. FR-013(ii)
  offers only the rendered diagram as an image, because O8 names "the
  rendered mermaid" and FR-003 keeps the source out of the view; an explicit
  source-copy affordance would go beyond the owner's words, so it is parked
  here for the owner to request if wanted.
