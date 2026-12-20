# MarkdownViewer

A fast, fully offline desktop viewer for local Markdown (`.md`) and Mermaid
diagram (`.mmd` / `.mermaid`) files.

## What it is

MarkdownViewer opens a Markdown file from your disk and shows it as a formatted
document — headings, lists, tables, links, emphasis and code, styled — instead
of raw source text. It is built with **Tauri 2**: a small Rust shell that hosts
your operating system's own web view, so no browser engine ships with the app
and it starts quickly.

It is a **viewer only** - no editing, no saving, no sync. Documents are opened
read-only, and at runtime the app has **zero network access**: nothing is
fetched, ever.

**Purpose before output.** In the age of AI, producing output is easy -
outcome and value are the hard parts. Every addition to this viewer is
judged by the outcome it serves against the mission above, never by how
easy it is to make; and the architecture stays **modular on purpose** -
the render core, the wire contract, the watcher, the offline asset
bundler and the gate are extractable, publishable open-source pieces, so
the community can reuse them (constraints C-007 / C-008).

What it renders:

- **GitHub-flavoured Markdown** — tables, strikethrough, task lists — plus
  **footnotes**
- **mermaid diagrams** (` ```mermaid ` fenced blocks)
- **math** — inline `$…$` and display `$$…$$` — rendered with KaTeX
- **code blocks** with syntax highlighting

What it does:

- **Open files** three ways: File → Open… (or Ctrl+O) with the native file
  dialog, drag-and-drop onto the window, or — once the association is
  registered — double-clicking a document: run `registration/register.ps1`
  to make the file types right-click open in MarkdownViewer (a build-plane
  script the owner runs - the running app never does this itself; no
  installer is involved)
- **Find in page** — a find bar searches the open document
- **Skins** — dark, bright, or follow the system setting; the choice is
  remembered across launches
- **Copy out** — copy rendered content to the clipboard
- **Single instance** — opening another file reuses the running window
- Remembers between launches: skin, layout, zoom, reading positions and
  your recent files

One source tree targets **Windows, Linux and macOS**.

## Supported files

| Extension | What opens |
|---|---|
| `.md` | **Markdown documents** — the full viewer: GitHub-flavoured Markdown + footnotes, ` ```mermaid ` fences, `$…$` / `$$…$$` math |
| `.mmd`, `.mermaid` | **Mermaid diagram files** — the ecosystem's standard extensions (see [Building an Integration](https://mermaid.js.org/ecosystem/integrations-community.html#building-an-integration)); rendered as the ONE diagram the file contains |

Extensions match case-insensitively (`REPORT.MD` opens), every route
treats them identically (File → Open…, drag-and-drop, the argument line,
the OS association), and `registration/register.ps1` registers all three
as Open-with candidates — the OS default handler stays yours to
designate. Everything else about a document behaves the same whatever
its extension: tabs, the per-tab back/forward history, reading
positions, the file watcher.

## Build

Prerequisites:

- Rust stable toolchain (via [rustup](https://rustup.rs), default profile —
  `rustc`, `cargo`, `rustfmt`, `clippy` on your `PATH`)
- Node.js 20 or newer, with npm
- **To run the app on Windows:** Microsoft's WebView2 Evergreen Runtime —
  preinstalled on Windows 10/11; without it the executable does not start

Steps, in order:

```bash
git clone <repository-url>
cd MarkdownViewer
npm ci
npm run build
cargo build --release
cargo run
```

`npm run build` **must run before any cargo command** — it is the project's
documented generation point: it type-checks and bundles the frontend into
`dist/` and regenerates the third-party credits (`src-tauri/credits.txt`) from
the locked dependency trees. The Rust build embeds both, so they must exist
and be current before the binary compiles. (`tauri build` / `tauri dev` run
the same step automatically via their `before-build`/`before-dev` hooks.)

**One file.** `cargo build --release` produces a single self-contained
`target/release/MarkdownViewer.exe`: the frontend tree, the credits and the
WebView2 loader are compiled into it — no `.dll`, data folder or resource
directory is needed beside it, so copying the executable alone is enough (the
WebView2 prerequisite above is part of Windows, not a file of the app).
Everything else the build leaves in `target/release/` (`.pdb`, `.d`, `.rlib`,
build folders) is build output and is never loaded at runtime.

## Test

- `npm run gate` — the verification gate: a six-step headless run, in order —
  Rust format check, Clippy, release build, Rust tests, ESLint, and a
  supply-chain check (licenses across both dependency trees plus a credits
  freshness check). It passes only when every step exits 0 and the counted
  errors and warnings are all zero; full output lands in `gate-logs/`. The
  supply-chain step needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
  installed once (`cargo install cargo-deny`).
- `npm run fixtures` — regenerate the generated test fixtures under
  `fixtures/`.
- `npm run lint` — ESLint over the JavaScript/TypeScript sources.

After the one-time setup (`npm ci` and `cargo fetch --locked`, which need
network), the gate itself runs fully offline.

## Project layout

| Path | What it is |
|---|---|
| `src-tauri/` | The Tauri shell: window and lifecycle, native open dialog, single-instance handling, app configuration, and the `MarkdownViewer` binary — the only crate that talks to Tauri. |
| `mdcore/` | The pure Rust render core: Markdown source in, self-contained HTML payload out. No files, no windows, no Tauri. |
| `ipc-contract/` | The message types that cross between the Rust shell and the web page — types only. |
| `watcher/` | Debounced file watcher for the document currently open; reports when it changed or was removed. |
| `frontend/` | The page itself: the entry point and HTML, the bridge to the shell, the message-contract mirror, and the render surface — document display, find bar, per-block copy controls, and applying the selected skin and zoom (the skin selector itself lives in the app's View menu) — plus the pagination pass. |
| `tools/` | Build and verification scripts: frontend bundler, fixtures generator, credits generator, and the gate driver. |
| `docs/` | The four project documents — see Documentation below. |
| `registration/` | Helper scripts to register/unregister the `.md` file association for a bare (uninstalled) executable. |
| `testdata/` | Small sample input files used by the manual feature checklist (see `testdata/README.md`). |
| `dist/` | The built static tree the app embeds — generated by `npm run build`; git-ignored apart from a committed placeholder that keeps a fresh checkout compiling. |
| `fixtures/` | Generated inputs for the test suite (`npm run fixtures`); git-ignored apart from a committed placeholder. |

## Documentation

`docs/requirements.md`, `docs/system.md`, `docs/architecture.md` and
`docs/design.md` form the project's contract set: written in V-model order —
each derived from the one before it, requirements first — and kept as the
source of truth the implementation is checked against.

## Offline and privacy

- **No network capability.** The runtime declares no network access at all —
  no requests, no telemetry, no updates. All rendering assets (diagram,
  math and highlighting libraries) are bundled at build time.
- **No registry writes.** The app never writes to the operating system's
  registry — the `.md` file association comes from the owner-run registration
  scripts in `registration/`, never from the running app.
- **Read-only file access.** Documents are opened for reading only —
  MarkdownViewer never modifies, moves or saves the files you view.
- **What it remembers: your view settings and recent files.** Skin and
  layout are saved at that moment, together with the paths of up to ten
  recent files, to a small settings file in the app's own configuration
  folder (`view-settings.json`); your zoom level and reading positions are
  remembered in the app page's own local storage. Nothing else persists —
  never any document content, never window geometry.

## License and third-party credits

This project is licensed under the MIT License — see [LICENSE](LICENSE).

Third-party dependencies and their licenses are listed in
[`src-tauri/credits.txt`](src-tauri/credits.txt), generated from the locked
dependency trees and also shown in the app's Help → About dialog.

## Status

**v0.10.0** - the community-give-back round, all tiers green (209 tests,
the six-command gate counted-zero): **P0** - the link-safety gate (a
document can never become a launchpad), the CSP + hostile-content
fixture (author raw HTML escapes, tested), the fidelity trio (GitHub
alerts, YAML front matter, `\(...\)` / `\[...\]` math) and lazy mermaid
(diagrams never cost a diagram-less document); **P1** - the
browser-parity keys (middle-click / Ctrl+click, Ctrl+Tab, Ctrl+Shift+T),
the diagram lightbox + dark diagrams, session + window-geometry
restore, and the embedding freshness SLA with the engine versions in
About; **P2** - the give-back prep, prepared and published NOWHERE (the
offline-embed npm package, the `mdcore` crate + headless CLI, the
counted-zero gate + corpus). Two owner-reported defects root-caused and
fixed along the way (the black-and-white diagrams; the super-small
window). Below, the v0.9.x trail:

**v0.9.1** - the patched release: jumps land **at the top** (the browser's
own behavior - a link, TOC entry or anchor presents its target at the
top of the reading area, below the measured sticky bars, instead of the
old minimal scroll), the window bar keeps the stored skin's coloring
after a restart (the startup theme pin is re-applied once the window is
on screen), and fragment links forgive slug drift (punctuation-run
differences in real-world documents) - on top of v0.9.0's feature
release: **mermaid 13** opens whole new diagram families (Agentflow,
Architecture, Block, C4, Kanban, Mindmaps, Treemap and more) alongside
the classic ones, and **KaTeX 0.19** with the math render fixed (the
root-cause find: the raw placeholder source reached KaTeX unstripped;
the regression net keeps it fixed). The tree also carries tauri 2.13.1,
notify 9, esbuild 0.28 and ESLint 10, the serde_json advisory fixes,
and a smoke corpus (`mv-corpus`) covering markdown, diagrams and
formulas; v0.8.1 was the Mermaid file formats + the same-page anchor
fix, v0.8.0 the navigation round (per-tab Back/Forward history, the
link context menu), v0.7.0 the images + security round, and every
release cut runs
the six-command gate on all three platforms
six-command gate on all three platforms
(ubuntu, windows, macos) in CI; v0.6.0 was the tab tooltip, v0.5.0 the
tabs round and v0.4.0 the double-click freeze hotfix. Still 0.x software:
the owner-run acceptance checklist is verified live on a real machine.
