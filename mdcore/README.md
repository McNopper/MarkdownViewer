# mdcore

The pure Markdown render core that powers
[MarkdownViewer](https://github.com/McNopper/MarkdownViewer) — given to the
community under its give-back constraint (C-007: "our architecture should be
modular. that we can give things back to the community.", the
Markdig-in-PowerToys pattern: a product's render core, extracted).

**CommonMark + GFM + math + mermaid-marking in → self-contained HTML out.**

```rust
use mdcore::render_document;

let document = render_document("# Hello\n\nSome $math$ and a diagram:\n\n```mermaid\ngraph TD; A-->B;\n```");
assert!(document.html.contains("<h1"));
assert_eq!(document.blocks.len(), 2); // the math span and the mermaid block
assert!(document.diagnostics.is_empty());
```

## What makes it a *core*

- **Pure and total.** `render_document(&str) -> RenderedDocument` — no I/O,
  no paths, no window, no webview, no Tauri. Any input yields a payload;
  malformed input is *contained* (a `Diagnostic`, never a panic). The
  dependency tree is **pulldown-cmark + std, nothing else** — the rule
  MarkdownViewer's architecture enforces (D2) and this crate keeps.
- **Math-aware.** `$…$` / `$$…$$` (and the `\(...\)` / `\[\]` LaTeX forms,
  normalized before parse) render as *placeholder spans* carrying the
  original markup — a host with KaTeX fills them; a host without shows
  badges. The copy source keeps the author's delimiters.
- **Mermaid-aware.** Fenced `mermaid` blocks become placeholders with the
  diagram source attached — a host with mermaid fills them; a host without
  shows badges. `render_mermaid_document` renders a whole `.mmd` /
  `.mermaid` file as the one diagram it is.
- **GitHub-alert and front-matter aware.** `[!NOTE]`-style alerts and YAML
  front matter render the way GitHub renders them.

The `RenderedDocument` also carries `blocks` (document-order placeholder
marks) and `diagnostics` (contained parse problems, each pointing at its
block) — everything a host needs to fill the placeholders or badge them.

## Headless CLI

The crate ships a `mdcore` binary (the thinnest possible wrapper — std-only
argument parsing; the dependency tree stays pulldown-cmark alone):

```sh
mdcore README.md                    # a self-contained HTML page on stdout
mdcore --fragment README.md         # just the HTML fragment
mdcore --mermaid graph.mmd          # one .mmd diagram -> HTML
mdcore -o out.html README.md        # write to a file
cat README.md | mdcore -            # stdin
```

Diagnostics (contained, non-fatal) are reported on stderr.

## License

MIT. The rendered output is yours — the function is pure and its result
carries no additional terms.
