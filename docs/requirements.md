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
"Source: O1…O7"). Anything the owner's text does not support is either absent or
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

**Scope.** MarkdownViewer is a *viewer*: open a file, render it. It is not an
editor and not a synchronization/collaboration service — see constraint C-003.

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

## Functional Requirements

Each requirement is written in EARS syntax and carries **Source** (the owner
sentence it distills) and **Oracle** (the observable pass/fail check).

- **FR-001 (open and render).** WHEN the user opens a local Markdown file
  (`.md`), the MarkdownViewer SHALL display the file's content rendered as a
  formatted document (headings, lists, links, emphasis, tables and code blocks
  styled) rather than as raw source text.
  - Source: O1 — "It should be a markdown viewer…" (open a file, render it).
  - Oracle: open a fixture file whose first line is `# Title`; the view shows a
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

## Non-Functional Requirements

Only the qualities the owner named matter here: speed (dominant), cross-platform
feasibility (covered by FR-008/FR-009), and a clean lint gate.
Association-triggered launches (FR-011) are measured against these same
envelopes — NFR-PERF-003 for the window, NFR-PERF-001 for the first rendered
frame — and introduce no new budgets. Thresholds marked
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

- **NFR-MEM-001 (large-document memory feasibility).** While displaying a
  **10 MB** Markdown document, the MarkdownViewer process SHALL keep its peak
  resident memory at or below **512 MB** and SHALL remain responsive (the window
  can be scrolled and closed normally). *To be confirmed at system stage.*
  - Source: O4 — "Load and rendering speed is key" (a viewer that thrashes on
    large documents is not fast; load speed includes memory feasibility).
  - Defense: the source is 10 MB of text; a rendering tree is normally a small
    multiple of that. 512 MB is generous (~50×) yet still fails runaway
    duplication or an unbounded cache.
  - Oracle: an automated test opens the 10 MB fixture, samples the process's
    resident memory, and asserts peak ≤ 512 MB, continued responsiveness, and a
    clean exit.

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

Assumptions (reasonable defaults taken from the owner's text; challenged in
*Open questions* where they matter):

- **A-001:** Input documents are local files on the user's machine, in Markdown.
  (Source: O1 — "open a file, render it".)
- **A-002:** A rendering pass is deterministic for a given file: the document as
  opened is what is shown, with no live collaboration or remote state.
  (Source: O1/C-003.)

## Acceptance Criteria

Given/When/Then scenarios, one per functional and non-functional requirement
(AC-001…AC-016 below, mapping 1:1 onto FR-001…FR-011 and the five NFRs).
Constraints and assumptions are checked via the Oracles stated alongside
them rather than by separate scenarios; together, those scenarios and
Oracles are what the verification stage at the end of the pipeline
executes.

- **AC-001 (FR-001):** Given the fixture `basic.md` starting with `# Title`,
  When the user opens it in MarkdownViewer, Then a formatted heading "Title" is
  displayed with no literal `#` marker visible.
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
- **AC-013 (NFR-MEM-001):** Given the 10 MB fixture document, When it is opened
  and displayed, Then peak resident memory ≤ 512 MB, the window stays
  responsive, and the application exits cleanly (measured automatically;
  confirmed at system stage).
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
- **Q-006:** Nice-to-haves the owner may want to request explicitly: dark theme,
  table-of-contents sidebar, export to PDF, recent-files list. None of these are
  requirements in this document.
