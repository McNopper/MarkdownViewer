//! mdcore — the pure Markdown render core (architecture component C1).
//!
//! Total functions over `&str`: no files, no windows, no Tauri, no IPC types
//! (dependency rule D2). `render_document` turns a Markdown source into
//! self-contained HTML (GFM + footnotes per SW-002 / Q-004); the mermaid and
//! math placeholder blocks and the contained diagnostics arrive with the full
//! pipeline in implementation part 2, so `blocks` and `diagnostics` are empty
//! until then — the contract's shape exists from the start, its coverage grows
//! in part 2.

use pulldown_cmark::{html, Options, Parser};

/// Document-order id of a marked block (design C1: `BlockId = u32`).
pub type BlockId = u32;

/// The block kinds a payload can carry a placeholder for (design C1/C4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    Mermaid,
    MathInline,
    MathDisplay,
}

/// A placeholder mark: which document block an id or diagnostic refers to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockMark {
    pub id: BlockId,
    pub kind: BlockKind,
}

/// The kinds mdcore can judge on its own (design C1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticKind {
    UnterminatedMath,
}

/// Fragment-level diagnostics carried *inside* the output — never returned as
/// a failure: `render_document` is total ("never a panic, never a
/// whole-document failure", architecture C1; FR-007 containment).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub kind: DiagnosticKind,
    pub span: std::ops::Range<usize>,
    pub block: BlockId,
}

/// The parsed document representation (design: `mdcore::RenderedDocument`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderedDocument {
    /// Self-contained HTML — nothing in it may reference anything outside the
    /// bundle (architecture C1; Q-003's offline rule).
    pub html: String,
    /// Placeholder marks for mermaid/math blocks (empty until part 2).
    pub blocks: Vec<BlockMark>,
    /// Contained diagnostics (empty until part 2).
    pub diagnostics: Vec<Diagnostic>,
}

/// Render a Markdown source into a [`RenderedDocument`].
///
/// GFM tables, strikethrough, task lists and footnotes are enabled
/// (SW-002 / Q-004). The function is total: any input yields a payload;
/// malformed input is contained, not raised (architecture C1).
pub fn render_document(source: &str) -> RenderedDocument {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);

    let mut rendered = String::new();
    html::push_html(&mut rendered, Parser::new_ext(source, options));

    RenderedDocument {
        html: rendered,
        blocks: Vec::new(),
        diagnostics: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_document_yields_empty_payload() {
        let doc = render_document("");
        assert_eq!(doc, RenderedDocument::default());
    }

    #[test]
    fn heading_renders_without_markers() {
        // FR-001 / AC-001's oracle at the parse level: "# Title" becomes a
        // heading element, the literal '#' marker is gone.
        let doc = render_document("# Title");
        assert_eq!(doc.html, "<h1>Title</h1>\n");
    }

    #[test]
    fn paragraph_and_emphasis_render_as_html() {
        let doc = render_document("Some *emphasis* and `code`.");
        assert_eq!(
            doc.html,
            "<p>Some <em>emphasis</em> and <code>code</code>.</p>\n"
        );
    }

    #[test]
    fn gfm_table_renders() {
        // Q-004: GitHub-flavoured dialect, not plain CommonMark.
        let doc = render_document("| a | b |\n|---|---|\n| 1 | 2 |");
        assert!(doc.html.contains("<table>"));
        assert!(doc.html.contains("<td>1</td>"));
    }

    #[test]
    fn rendering_is_deterministic() {
        // A-002: same input => same output.
        let src = "# Title\n\nA paragraph with a [link](https://example.com).\n\n- one\n- two\n";
        assert_eq!(render_document(src), render_document(src));
    }
}
