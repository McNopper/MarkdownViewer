# MarkdownViewer roadmap

> Public, deliberately short. The authoritative requirement set lives in
> [`docs/requirements.md`](docs/requirements.md) (its Q-block is the source
> of truth for every deferral); this file is the at-a-glance view.

## Under consideration

### Tabs (multi-document)

- **Status:** on the roadmap, **not scheduled** — "put on the roadmap, do not
  implement now: tabs in the MarkdownViewer." (owner, 2026-11-30)
- **Why it is gated, not rejected:** the viewer is single-document by
  requirement today — a different file replaces the current one (FR-002),
  and the architecture records the same rule ("If parallel windows are ever
  wanted, that is a new requirement, not a hidden behavior"). The
  2026-11-29 UI review listed tabs as *not-fit for now, recorded, not
  rejected forever*.
- **What lifting it takes:** a requirements round that revisits FR-002
  (single- vs multi-document), the store/persistence shape for per-tab
  state, and the Window-menu/OS-window conventions — then design and
  implementation through the usual stages.

## Shipped recently

- `v0.2.0` — the UI-parity round: menu/shortcut/feature work from the
  muscle-memory review (file name in the title, Esc, find in the menu, TOC,
  recent files, back/close chords, …), plus the command line, the one-file
  build proof, and C4/mermaid documentation.

*(Deferred features other than tabs live in `docs/requirements.md`'s
Q-block — e.g. PDF export stays deferred; the print path already covers
"save as PDF" through the OS dialog.)*
