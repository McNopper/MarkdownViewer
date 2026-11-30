# testdata/

Copies of the local owner-checklist inputs, kept in the repo so a fresh clone
and any checklist run have them.

- `REPORT.MD` — the dialog-pick report: opening it exercises picking a file
  whose name is an UPPERCASE `.md` through the open dialog (the heading must
  render styled, with no literal `#`).
- `not-utf8.md` — an intentionally invalid-UTF-8 file: exercises the
  unreadable-file error path (visible error, window stays responsive).
- `drop-a.md` / `drop-b.md` — the drag-and-drop discriminators: after
  dropping `drop-b` into a view showing `drop-a`, only B's content may remain.
- `any.png` — a non-Markdown file: exercises a rejected drop (the visible
  error path, same as an unreadable file).
- `lean.md` — the Lean 4 highlight sample: exercises the `lean` and `lean4`
  fence labels (both resolve to the one registered grammar), the `lean9`
  unknown-tag case (stays plain, no badge) and the `sorry` marker.
