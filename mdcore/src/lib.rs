//! mdcore — the pure Markdown render core (architecture component C1).
//!
//! Total functions over `&str`: no files, no windows, no Tauri, no IPC types
//! (dependency rule D2). `render_document` parses GitHub-flavoured Markdown
//! with footnotes and `$…$`/`$$…$$` math (Q-004 / SW-002, via pulldown-cmark's
//! native math events — "without string hackery") into self-contained HTML
//! whose mermaid fences, math spans and contained unterminated `$`/`$$`
//! delimiters are placeholder elements carrying their block id, kind and
//! source verbatim (design C1; FR-003…FR-005). mdcore runs no JavaScript: the
//! payload carries exactly what the webview's mermaid.js / KaTeX need (DS-001 —
//! byte spans and the block index stay mdcore-internal, only the contract
//! payload crosses later, in the shell's `to_payload`).
//!
//! **Containment (FR-007 / architecture C1: "never a panic, never a
//! whole-document failure").** Malformed input never fails the function:
//!
//! - *Math delimiters* (the one construct mdcore can judge, design C1): a
//!   `$`/`$$` that pulldown-cmark treated as a math opener but that never found
//!   its closer — "an unterminated `$`/`$$` span", design W6(b) step 1 — is
//!   replaced **in place** by a placeholder and recorded as
//!   `Diagnostic { kind: UnterminatedMath, span, block }` inside the output;
//!   the surrounding text keeps rendering ("the rest of the document parses
//!   normally"), and the delimiter itself never reaches the output as raw
//!   text. The detection mirrors the parser's own `can_open` rule exactly, so
//!   escaped `\$`, code spans, code blocks and closer-only dollars (`5$`) stay
//!   literal text with no diagnostic.
//! - *Mermaid syntax* is not mdcore's business — only mermaid.js in the
//!   webview can judge it (design C1) — so a broken fence still becomes a
//!   placeholder carrying its source, and the surface badges it at resolution
//!   time (FR-007's second detection point, W6b step 3).
//! - *I/O* is not representable here: mdcore never touches a file, so
//!   unreadable-input errors stay on the shell's `open_path` (D2 / FR-006).
//!
//! **Placeholder contract (handoff to implementation part 2 — C5 reads these):**
//!
//! ```text
//! <div  data-mv-block="N" data-mv-kind="mermaid"      data-mv-source="…fence body…"></div>
//! <span data-mv-block="N" data-mv-kind="math_inline"  data-mv-source="$…$"></span>
//! <span data-mv-block="N" data-mv-kind="math_display" data-mv-source="$$…$$"></span>
//! ```
//!
//! - `data-mv-block` is the document-order `BlockId`; every `blocks` entry has
//!   exactly one element in `html`, and every `diagnostics[].block` names one
//!   (the `RenderedDocument` invariants, design *Data structures*).
//! - `data-mv-source` carries the source **as written** — the byte range of the
//!   fence body, of the delimited span (delimiters included: FR-013(iii) copies
//!   them exactly), or of the unterminated delimiter run — escaped for the
//!   attribute context (`&`, `<`, `>`, `"`), so `getAttribute` yields it back
//!   byte-faithfully.
//! - The elements are empty slots: the surface replaces each one (badge,
//!   resolved diagram, rendered formula). Presentation is the webview's job
//!   (AD-004); a `math_display` slot is made block-level by the surface's CSS,
//!   since pulldown-cmark reports display math inside its paragraph and mdcore
//!   may not emit a `<div>` where an inline context is possible.

use std::collections::VecDeque;
use std::ops::Range;

use pulldown_cmark::{html, CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};
use std::borrow::Cow;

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
    /// Placeholder marks for mermaid/math/unterminated-delimiter blocks, in
    /// document order (design's `BlockId` invariant).
    pub blocks: Vec<BlockMark>,
    /// Contained diagnostics (FR-007) — each `block` names a `BlockMark`.
    pub diagnostics: Vec<Diagnostic>,
}

/// Render a Markdown source into a [`RenderedDocument`].
///
/// The function is total: any input yields a payload; malformed input is
/// contained, not raised (architecture C1, FR-007). Nothing here can fail as
/// I/O — the function takes a `&str` and touches no file (D2).
/// O49 / FR-046 - the Mermaid file formats (`.mmd` / `.mermaid`): the file's
/// content IS one diagram, so it renders as a single mermaid block - the
/// source wrapped in a fence and delegated to [`render_document`]. The fence
/// is one wider than the longest backtick run inside the source, so a
/// diagram containing backticks can never break out of the wrap (the wrap
/// unit pins it). Pure `&str` -> `RenderedDocument`, D2 unchanged
/// (pulldown + std only).
pub fn render_mermaid_document(source: &str) -> RenderedDocument {
    let mut longest = 0usize;
    let mut run = 0usize;
    for byte in source.bytes() {
        if byte == b'`' {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    let fence = "`".repeat(longest.max(2) + 1);
    render_document(&format!("{fence}mermaid\n{source}\n{fence}\n"))
}

/// P0 / the fidelity trio - the backslash math delimiters (`\(..\)`, `\[..\]`,
/// the LaTeX / AI-paste convention): normalized to the canonical `$..$` /
/// `$$..$$` BEFORE parse. This is the established practice (VS Code's math
/// extensions normalize the same way), and it is the ROBUST choice here:
/// pulldown-cmark CONSUMES the escape backslashes (`\(` arrives as a text
/// event starting at `(`), so post-parse detection cannot see the pair -
/// while the parse-level math engine then handles cross-inline formulas, the
/// `$` diagnostics and the whole math pipeline unchanged. Fenced code blocks
/// and inline code spans are SKIPPED - their bytes stay literal (no code
/// text can be corrupted). std-only (D2). Bound recorded: a formula's copy
/// source is the CANONICAL `$..$` form after normalization.
fn normalize_backslash_math(source: &str) -> Cow<'_, str> {
    if !source.contains("\\(") && !source.contains("\\[") {
        return Cow::Borrowed(source);
    }
    let mut out = String::with_capacity(source.len());
    let mut in_fence = false;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            out.push_str(line);
            continue;
        }
        if in_fence {
            out.push_str(line);
            continue;
        }
        let mut in_code = false;
        let bytes = line.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'`' => {
                    // an inline code span: copy the run and the span verbatim
                    let run_start = i;
                    while i < bytes.len() && bytes[i] == b'`' {
                        i += 1;
                    }
                    out.push_str(&line[run_start..i]);
                    in_code = !in_code;
                }
                b'\\' if !in_code => {
                    let next = bytes.get(i + 1).copied();
                    match next {
                        Some(b'(') | Some(b')') => {
                            out.push('$');
                            i += 2;
                        }
                        Some(b'[') | Some(b']') => {
                            out.push_str("$$");
                            i += 2;
                        }
                        Some(other) => {
                            out.push('\\');
                            out.push(other as char);
                            i += 2;
                        }
                        None => {
                            out.push('\\');
                            i += 1;
                        }
                    }
                }
                _ => {
                    // copy the UTF-8 char verbatim
                    let start = i;
                    i += 1;
                    while i < bytes.len() && (bytes[i] & 0xC0) == 0x80 {
                        i += 1;
                    }
                    out.push_str(&line[start..i]);
                }
            }
        }
    }
    Cow::Owned(out)
}

pub fn render_document(source: &str) -> RenderedDocument {
    let normalized = normalize_backslash_math(source);
    let source = normalized.as_ref();
    let mut renderer = Renderer::new(
        source,
        Parser::new_ext(source, options()).into_offset_iter(),
    );
    let mut rendered = String::new();
    html::push_html(&mut rendered, &mut renderer);
    let Renderer {
        blocks,
        diagnostics,
        ..
    } = renderer;
    RenderedDocument {
        html: rendered,
        blocks,
        diagnostics,
    }
}

/// Q-004's decided dialect set — GFM tables, strikethrough and task lists,
/// plus footnotes and `$…$`/`$$…$$` math (SW-002 / Q-004 name exactly this
/// enumeration). Since the P0 fidelity round (the owner's roadmap,
/// 2026-12-20) `ENABLE_GFM` is ON: the flag carries EXACTLY the blockquote
/// alert tags (`[!NOTE]`/`[!TIP]`/`[!IMPORTANT]`/`[!WARNING]`/`[!CAUTION]` —
/// the pulldown-cmark docs name nothing else behind it), and real-world and
/// AI-written documents start with them. `ENABLE_YAML_STYLE_METADATA_BLOCKS`
/// joins for the front-matter table (GitHub's own rendering). Both are
/// ADOPTED upstream solutions (C-009: established solutions first).
fn options() -> Options {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_MATH);
    options.insert(Options::ENABLE_GFM);
    options.insert(Options::ENABLE_YAML_STYLE_METADATA_BLOCKS);
    options
}

/// P0 / the fidelity trio - YAML front matter's established rendering
/// (GitHub's own): a two-column key/value table. std-only by D2 (no YAML
/// crate may enter mdcore): simple `key: value` lines become rows; a line
/// without a separator carries its text in the value column; empty lines
/// and `#` comments are skipped. Cell text is escaped (the same discipline
/// as author HTML - nothing in this table is ever live markup).
fn metadata_table(content: &str) -> String {
    fn escape_into(out: &mut String, text: &str) {
        for ch in text.chars() {
            match ch {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                other => out.push(other),
            }
        }
    }
    let mut out = String::with_capacity(content.len() * 2 + 96);
    out.push_str(
        "<table class=\"mv-metadata\"><thead><tr><th>Key</th><th>Value</th></tr></thead><tbody>",
    );
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once(':').unwrap_or((line, ""));
        out.push_str("<tr><td>");
        escape_into(&mut out, key.trim());
        out.push_str("</td><td>");
        escape_into(&mut out, value.trim());
        out.push_str("</td></tr>");
    }
    out.push_str("</tbody></table>");
    out
}

/// The event-stream transform: one pass over pulldown-cmark's offset iterator
/// that swaps mermaid fences, math spans and unterminated `$`/`$$` delimiters
/// for placeholder elements and records their marks and diagnostics, and lets
/// every other event through to `html::push_html` untouched.
struct Renderer<'src, I> {
    source: &'src str,
    inner: I,
    /// Inside a *non-mermaid* code block: its `Text` events are block content,
    /// never prose, so no delimiter detection runs there.
    in_plain_code_block: bool,
    /// Byte range of the last placeholder replacement — a `$$` run arrives from
    /// the parser as two one-byte `Text` events; the second one sits inside the
    /// range the first already replaced and must not reappear (nor re-diagnose).
    last_replaced: Option<Range<usize>>,
    /// Events produced while splitting one `Text` event (prefix / placeholder /
    /// suffix), drained on the following `next()` calls.
    pending: VecDeque<Event<'src>>,
    /// P0 / the fidelity trio: the YAML front matter's raw content, captured
    /// between `MetadataBlock` boundaries and re-emitted as GitHub's
    /// key/value table (never as body text - the parser would otherwise
    /// drop the block silently).
    metadata: Option<String>,
    blocks: Vec<BlockMark>,
    diagnostics: Vec<Diagnostic>,
    next_id: BlockId,
}

impl<'src, I> Renderer<'src, I>
where
    I: Iterator<Item = (Event<'src>, Range<usize>)>,
{
    fn new(source: &'src str, inner: I) -> Self {
        Renderer {
            source,
            inner,
            in_plain_code_block: false,
            last_replaced: None,
            pending: VecDeque::new(),
            metadata: None,
            blocks: Vec::new(),
            diagnostics: Vec::new(),
            next_id: 0,
        }
    }

    /// Allocate the next document-order id and record its placeholder mark.
    fn push_mark(&mut self, kind: BlockKind) -> BlockId {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.blocks.push(BlockMark { id, kind });
        id
    }

    /// The mermaid arm of `next()`: consume the fence's events, keep the
    /// block's byte range as its source, emit the placeholder instead.
    fn mermaid_placeholder(&mut self, block: Range<usize>) -> Option<Event<'src>> {
        let mut content: Option<Range<usize>> = None;
        for (event, range) in self.inner.by_ref() {
            if matches!(event, Event::End(TagEnd::CodeBlock)) {
                break;
            }
            let range = clamp(range, &block);
            match &mut content {
                Some(taken) => {
                    if range.start < taken.start {
                        taken.start = range.start;
                    }
                    if range.end > taken.end {
                        taken.end = range.end;
                    }
                }
                None => content = Some(range),
            }
        }
        let id = self.push_mark(BlockKind::Mermaid);
        let source = content.map_or("", |range| &self.source[range]);
        Some(Event::Html(
            placeholder(BlockKind::Mermaid, id, source).into(),
        ))
    }

    /// The math arm: the event's byte range covers the delimiters as written
    /// (pulldown-cmark spans the delimiter run), so the source slice *is* the
    /// original markup — FR-013(iii) copies exactly that.
    fn math_placeholder(&mut self, kind: BlockKind, range: Range<usize>) -> Event<'src> {
        let id = self.push_mark(kind);
        let source = &self.source[range];
        Event::Html(placeholder(kind, id, source).into())
    }

    /// The `Text` arm: find the first unterminated `$`/`$$` opener in the
    /// event's source span (W6(b) step 1). `Ok(event)` emits — unchanged text,
    /// or the split prefix/placeholder/suffix; `Err(())` drops the event
    /// because its bytes were already replaced as part of a `$$` run.
    fn text_event(&mut self, text: CowStr<'src>, range: Range<usize>) -> Option<Event<'src>> {
        let source_span = &self.source[range.clone()];
        let bytes = source_span.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            if bytes[index] != b'$' {
                index += 1;
                continue;
            }
            let position = range.start + index;
            if self
                .last_replaced
                .as_ref()
                .is_some_and(|taken| taken.contains(&position))
            {
                // Second byte of an already-replaced `$$` run: the placeholder
                // for it is out; emitting this text would resurrect the raw `$`.
                return None;
            }
            if escaped(self.source, position) {
                index += 1;
                continue;
            }
            // pulldown-cmark's own `can_open` rule: a math opener is a `$`
            // followed by a non-whitespace byte. A `$` the parser never
            // considered an opener (closer-only, `5$ here`) stays literal text.
            let opener = match self.source.as_bytes().get(position + 1) {
                Some(next) => !next.is_ascii_whitespace(),
                None => false,
            };
            if !opener {
                index += 1;
                continue;
            }
            // The delimiter run decides inline vs display; `$$` always opens
            // (its second byte is `$`, never whitespace).
            let mut run = 1usize;
            while self.source.as_bytes().get(position + run) == Some(&b'$') {
                run += 1;
            }
            let kind = if run >= 2 {
                BlockKind::MathDisplay
            } else {
                BlockKind::MathInline
            };
            // The split below indexes the event's content at the source's
            // byte offsets — valid for raw text runs (content == source), not
            // for synthesized runs (entities). A synthesized run cannot carry
            // a `$` in its source, so this is belt-and-suspenders: emit the
            // text unchanged rather than guess. Silent pass-through, not
            // `unreachable!()`: the defense fires rather than crashes, keeping
            // this renderer total (no panic, no stderr side effect).
            if text.as_bytes() != bytes {
                return Some(Event::Text(text));
            }
            let span = position..position + run;
            let id = self.push_mark(kind);
            self.diagnostics.push(Diagnostic {
                kind: DiagnosticKind::UnterminatedMath,
                span: span.clone(),
                block: id,
            });
            self.last_replaced = Some(span.clone());
            if index > 0 {
                self.pending.push_back(Event::Text(
                    self.source[range.start..range.start + index].into(),
                ));
            }
            self.pending.push_back(Event::Html(
                placeholder(kind, id, &self.source[span]).into(),
            ));
            // A `$$` run may extend past this one-byte event; the remainder is
            // dropped by the `last_replaced` check when its own event arrives.
            let after = index + run.min(bytes.len() - index);
            if after < bytes.len() {
                self.pending.push_back(Event::Text(
                    self.source[range.start + after..range.end].into(),
                ));
            }
            return self.pending.pop_front();
        }
        Some(Event::Text(text))
    }
}

impl<'src, I> Iterator for Renderer<'src, I>
where
    I: Iterator<Item = (Event<'src>, Range<usize>)>,
{
    type Item = Event<'src>;

    fn next(&mut self) -> Option<Event<'src>> {
        if let Some(event) = self.pending.pop_front() {
            return Some(event);
        }
        loop {
            let (event, range) = self.inner.next()?;
            match event {
                // P0 / the fidelity trio - YAML front matter (the established
                // solution: pulldown's metadata block, rendered as GitHub's
                // key/value table): the block is CONSUMED here - its Start and
                // End never reach push_html, its lines are captured, and the
                // table is emitted as OUR html at the End position.
                Event::Start(Tag::MetadataBlock(_)) => {
                    self.metadata = Some(String::new());
                    continue;
                }
                Event::End(TagEnd::MetadataBlock(_)) => {
                    let content = self.metadata.take().unwrap_or_default();
                    return Some(Event::Html(metadata_table(&content).into()));
                }
                Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                    if info.split_whitespace().next() == Some("mermaid") =>
                {
                    return self.mermaid_placeholder(range);
                }
                Event::Start(Tag::CodeBlock(_)) => {
                    self.in_plain_code_block = true;
                    return Some(event);
                }
                Event::End(TagEnd::CodeBlock) => {
                    self.in_plain_code_block = false;
                    return Some(event);
                }
                Event::Text(text) if self.metadata.is_some() => {
                    // Inside a front-matter block: capture verbatim, never
                    // math-scanned, never body text.
                    if let Some(buffer) = self.metadata.as_mut() {
                        buffer.push_str(&text);
                    }
                    continue;
                }
                Event::Text(text) if !self.in_plain_code_block => {
                    if let Some(event) = self.text_event(text, range) {
                        return Some(event);
                    }
                    // Dropped: its bytes are already inside a replacement.
                }
                Event::InlineMath(_) => {
                    return Some(self.math_placeholder(BlockKind::MathInline, range));
                }
                Event::DisplayMath(_) => {
                    return Some(self.math_placeholder(BlockKind::MathDisplay, range));
                }
                // P0 / the hostile fixture: AUTHOR raw HTML never reaches the
                // DOM as live markup - block AND inline classes alike become
                // TEXT, which push_html escapes. OUR placeholder events are
                // constructed in the arms above (and queued in `pending`) and
                // stay raw HTML - the seam that tells the two apart is exactly
                // this match. (The probe that caught the gap: inline raw HTML
                // arrives as `Event::InlineHtml`, a DIFFERENT variant from the
                // block `Event::Html` - both must land here.)
                Event::Html(html) | Event::InlineHtml(html) => {
                    return Some(Event::Text(html));
                }
                // W13 step 2 / DS-015: classify at render — every href with no
                // scheme that is not fragment-only and not protocol-relative is
                // marked for the shell; every other href keeps its exact bytes.
                Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    title,
                    id,
                }) => {
                    let marked = mark_href(&dest_url);
                    let dest_url = match marked {
                        Some(marker) => marker.into(),
                        None => dest_url,
                    };
                    return Some(Event::Start(Tag::Link {
                        link_type,
                        dest_url,
                        title,
                        id,
                    }));
                }
                other => return Some(other),
            }
        }
    }
}

/// Was the `$` at `position` backslash-escaped? (Odd run of backslashes in
/// the source immediately before it — CommonMark's escape rule; the backslash
/// itself sits outside the text run that carries the `$`.)
fn escaped(source: &str, position: usize) -> bool {
    let bytes = source.as_bytes();
    let mut backslashes = 0;
    let mut cursor = position;
    while cursor > 0 && bytes[cursor - 1] == b'\\' {
        backslashes += 1;
        cursor -= 1;
    }
    backslashes % 2 == 1
}

/// Keep an inner event's range inside the fence range it belongs to (the
/// parser guarantees this; clamping keeps every slice construction below
/// within bounds by construction rather than by hope).
fn clamp(range: Range<usize>, within: &Range<usize>) -> Range<usize> {
    range.start.max(within.start)..range.end.min(within.end)
}

/// DS-015 / W13 step 2 (FR-022, O18) — render-time href classification: a
/// href with **no scheme** that is **not fragment-only** and **not
/// protocol-relative** becomes the shell's activation marker
/// `"/__mv_open/?h=" + encodeURIComponent(raw_href)`; `http(s):`, other
/// schemes (`mailto:` …) and `#…` return `None` and pass through
/// byte-identical (AC-027's headless legs are exactly that triple).
///
/// The marker is origin-relative and carries only the author's own link
/// text: mdcore stays `&str`-pure and path-free (D2/C1 — it *cannot* join a
/// source directory, so a base-path parameter would put filesystem knowledge
/// into the pure core for nothing), and the marker **form** is what survives
/// the page-origin problem: left raw, the browser would resolve the href
/// against the application's origin and clamp `..` against *that* origin
/// root, destroying the source-relative meaning before the shell ever sees
/// it — a query string is not dot-segment-normalized, so the author's raw
/// href arrives intact and the shell resolves it against the held source
/// document's directory at activation (W13 step 3).
fn mark_href(href: &str) -> Option<String> {
    if href.starts_with('#') || href.starts_with("//") || has_scheme(href) {
        return None;
    }
    Some(format!("/__mv_open/?h={}", encode_uri_component(href)))
}

/// RFC 3986 §3.1's scheme grammar — `ALPHA *( ALPHA / DIGIT / "+" / "-" / "." ) ":"`.
/// The scan stops at the first byte outside that alphabet, so `docs/x.md`
/// (a `/` before any `:`) has no scheme while `mailto:`, `https:` and a
/// drive-prefixed `C:` do.
fn has_scheme(href: &str) -> bool {
    let mut bytes = href.bytes();
    if !bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic()) {
        return false;
    }
    for byte in bytes {
        match byte {
            b':' => return true,
            byte if byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.') => {}
            _ => return false,
        }
    }
    false
}

/// `encodeURIComponent`'s encoding: the bytes `A–Z a–z 0–9 - _ . ! ~ * ' ( )`
/// pass through, every other byte — UTF-8 continuation bytes included — is
/// percent-encoded uppercase. The shell inverts this at activation with a
/// strict percent-decode of the marker's `h` value (W13 step 3); because the
/// payload is a *query string*, URL dot-segment normalization never touches
/// it, which is the whole reason the marker carries the raw href encoded.
fn encode_uri_component(href: &str) -> String {
    let mut out = String::with_capacity(href.len());
    for &byte in href.as_bytes() {
        let safe = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if safe {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The placeholder element — see the crate docs for the contract this spelling
/// hands to the frontend (part 2 reads `data-mv-*`).
fn placeholder(kind: BlockKind, id: BlockId, source: &str) -> String {
    let (element, kind_name) = match kind {
        BlockKind::Mermaid => ("div", "mermaid"),
        BlockKind::MathInline => ("span", "math_inline"),
        BlockKind::MathDisplay => ("span", "math_display"),
    };
    let mut out = String::with_capacity(source.len() + 96);
    out.push('<');
    out.push_str(element);
    out.push_str(" data-mv-block=\"");
    out.push_str(&id.to_string());
    out.push_str("\" data-mv-kind=\"");
    out.push_str(kind_name);
    out.push_str("\" data-mv-source=\"");
    escape_attr(&mut out, source);
    out.push_str("\"></");
    out.push_str(element);
    out.push('>');
    out
}

/// Attribute-context escaping: the source is carried in a double-quoted
/// attribute, so `&`, `<`, `>` and `"` must not terminate (or corrupt) it —
/// `getAttribute` in the DOM yields the original bytes back.
fn escape_attr(out: &mut String, source: &str) {
    for character in source.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(character),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    // ------------------------------------------------------------------
    // Fixture access (design's component-test split: mdcore's units run
    // "over the generated fixtures"). Test-only I/O: the fixture text is the
    // *input* handed to the pure function — the library source itself has no
    // `std::fs` (D2), and `render_document` is only ever exercised through
    // `&str`, exactly as architecture's D2 conformance row states. A missing
    // fixture set is regenerated through the project's own deterministic
    // generator (system.md's `tools/gen-fixtures.mjs`) so the gate stays green
    // on a fresh checkout.
    // ------------------------------------------------------------------
    static FIXTURE_LOCK: Mutex<()> = Mutex::new(());

    fn fixtures_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
    }

    fn fixture(name: &str) -> String {
        let path = fixtures_dir().join(name);
        if !path.exists() {
            generate_fixtures(&path);
        }
        std::fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "fixture {} unreadable: {error} — regenerate with `node tools/gen-fixtures.mjs`",
                path.display()
            )
        })
    }

    fn generate_fixtures(missing: &Path) {
        let _guard = FIXTURE_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if missing.exists() {
            return; // another test thread generated it while we waited.
        }
        let generator = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("tools")
            .join("gen-fixtures.mjs");
        let status = std::process::Command::new("node").arg(&generator).status();
        assert!(
            matches!(status, Ok(status) if status.success()),
            "fixtures missing and `node {}` failed — run it once",
            generator.display()
        );
        assert!(
            missing.exists(),
            "generator finished but {} is still missing",
            missing.display()
        );
    }

    /// Design's `RenderedDocument` invariants (small documents only — the
    /// occurrence scan is linear in the html per block):
    /// every diagnostic names an existing mark, ids run in document order, and
    /// each block has exactly one placeholder element.
    fn assert_invariants(document: &RenderedDocument, source: &str) {
        for diagnostic in &document.diagnostics {
            assert!(
                document
                    .blocks
                    .iter()
                    .any(|mark| mark.id == diagnostic.block),
                "diagnostic block {} names no BlockMark",
                diagnostic.block
            );
            assert!(
                diagnostic.span.start <= diagnostic.span.end && diagnostic.span.end <= source.len(),
                "diagnostic span {:?} out of source bounds",
                diagnostic.span
            );
        }
        for (index, mark) in document.blocks.iter().enumerate() {
            assert_eq!(
                mark.id as usize, index,
                "BlockId must be assigned in document order"
            );
            let needle = format!("data-mv-block=\"{}\"", mark.id);
            assert_eq!(
                document.html.matches(&needle).count(),
                1,
                "block {} must appear as exactly one placeholder",
                mark.id
            );
        }
    }

    /// The big fixtures: marks and diagnostics still hold, without the
    /// linear-scan-per-block occurrence check (thousands of blocks × megabytes).
    fn assert_light_invariants(document: &RenderedDocument, source: &str) {
        for diagnostic in &document.diagnostics {
            assert!(
                document
                    .blocks
                    .iter()
                    .any(|mark| mark.id == diagnostic.block),
                "diagnostic block {} names no BlockMark",
                diagnostic.block
            );
            assert!(diagnostic.span.end <= source.len());
        }
        for (index, mark) in document.blocks.iter().enumerate() {
            assert_eq!(mark.id as usize, index, "document-order ids");
        }
    }

    // ---------------------------------------------------------------
    // Existing part-1 contract tests (kept): total function, GFM tables,
    // determinism.
    // ---------------------------------------------------------------

    #[test]
    fn empty_document_yields_empty_payload() {
        let doc = render_document("");
        assert_eq!(doc, RenderedDocument::default());
    }

    // ---------------------------------------------------------------
    // O49 / FR-046 - the Mermaid file formats (`.mmd` / `.mermaid`): the
    // file's content IS one diagram.
    // ---------------------------------------------------------------

    #[test]
    fn a_mermaid_file_renders_as_one_diagram() {
        let doc = render_mermaid_document("graph TD;\n    A-->B;");
        assert_eq!(
            doc.html.matches("data-mv-kind=\"mermaid\"").count(),
            1,
            "exactly one diagram block - the file IS the diagram",
        );
        assert!(
            doc.diagnostics.is_empty(),
            "a valid diagram renders without diagnostics"
        );
    }

    /// P0 / the fidelity trio - GitHub alerts (the established solution:
    /// pulldown's ENABLE_GFM, its own markdown-alert-* classes).
    #[test]
    fn github_alerts_render_with_the_alert_classes() {
        let doc = render_document("> [!NOTE]\n> Remember this.\n\n> [!CAUTION]\n> Careful.\n");
        assert!(
            doc.html.contains("markdown-alert-note"),
            "a [!NOTE] blockquote carries the alert class (got: {})",
            doc.html,
        );
        assert!(
            doc.html.contains("markdown-alert-caution"),
            "a [!CAUTION] blockquote carries the alert class (got: {})",
            doc.html,
        );
        assert!(
            !doc.html.contains("[!NOTE]"),
            "the marker itself is consumed by the parser, never rendered",
        );
    }

    /// P0 / the fidelity trio - YAML front matter (the established solution:
    /// pulldown's metadata block, rendered as GitHub's key/value table).
    #[test]
    fn front_matter_renders_as_a_key_value_table() {
        let doc = render_document("---\ntitle: The doc\nstatus: draft\n---\n\nBody text.\n");
        assert!(
            doc.html.contains("mv-metadata"),
            "the front matter becomes a table, not body text (got: {})",
            doc.html,
        );
        assert!(
            doc.html.contains("<td>title</td>") && doc.html.contains("<td>The doc</td>"),
            "key and value land in the table cells (got: {})",
            doc.html,
        );
        assert!(
            doc.html.contains("Body text."),
            "the document body renders after the table (got: {})",
            doc.html,
        );
    }

    /// P0 / the fidelity trio - the backslash math delimiters (the AI-paste
    /// convention): `\(..\)` / `\[..\]` open math exactly like `$`/`$$`;
    /// the copy contract keeps the delimiters as written.
    #[test]
    fn backslash_math_delimiters_open_math() {
        let doc = render_document("Mass \\(E = mc^2\\) here.\n\n\\[x = y\\]\n");
        assert_eq!(
            doc.html.matches("data-mv-kind=\"math_inline\"").count(),
            1,
            "\\(..\\) opens INLINE math (got: {})",
            doc.html,
        );
        assert_eq!(
            doc.html.matches("data-mv-kind=\"math_display\"").count(),
            1,
            "\\[..\\] opens DISPLAY math (got: {})",
            doc.html,
        );
        assert!(
            doc.html.contains("data-mv-source=\"$E = mc^2$\""),
            "the normalizer's canonical form is the copy source (the recorded \
             bound of this class) (got: {})",
            doc.html,
        );
    }

    #[test]
    fn author_raw_html_is_escaped_never_live() {
        let doc = render_document(
            "<script>window.__pwned = true;</script>\n\n<img src=\"x\" onerror=\"pwn()\">\n\n<iframe src=\"https://x\"></iframe>\n",
        );
        assert!(
            !doc.html.contains("<script"),
            "no live script tag may ever reach the html (got: {})",
            doc.html,
        );
        assert!(
            !doc.html.contains("<iframe"),
            "no live iframe may ever reach the html (got: {})",
            doc.html,
        );
        assert!(
            !doc.html.contains("<img"),
            "no live img tag (with its onerror) may reach the html (got: {})",
            doc.html,
        );
        // ESCAPED, not dropped: the markup's text survives as text - the
        // reader sees what the author wrote, and nothing executes.
        assert!(
            doc.html.contains("&lt;script&gt;"),
            "the author's markup is escaped into text, not silently dropped \
             (got: {})",
            doc.html,
        );
        // The INLINE class too (the probe's lesson: inline raw HTML arrives
        // as `Event::InlineHtml`, a different variant - the gap that let a
        // live `<script>` through mid-paragraph).
        let inline = render_document("Script tag: <script>window.__pwned = true;</script>\n");
        assert!(
            !inline.html.contains("<script") && inline.html.contains("&lt;script&gt;"),
            "INLINE raw HTML is escaped exactly like the block class (got: {})",
            inline.html,
        );
    }

    #[test]
    fn a_math_placeholder_keeps_the_original_markup_for_copy() {
        let doc = render_document("Math $E = mc^2$ here.\n\n$$\\int_0^1 x$$\n");
        assert!(
            doc.html.contains("data-mv-source=\"$E = mc^2$\""),
            "the INLINE placeholder's source is the original markup, delimiters \
             included (got: {})",
            doc.html,
        );
        assert!(
            doc.html.contains("data-mv-source=\"$$\\int_0^1 x$$\""),
            "the DISPLAY placeholder's source is the original markup, delimiters \
             included (got: {})",
            doc.html,
        );
        assert_eq!(
            doc.html.matches("data-mv-kind=\"math_inline\"").count(),
            1,
            "exactly one inline placeholder",
        );
        assert_eq!(
            doc.html.matches("data-mv-kind=\"math_display\"").count(),
            1,
            "exactly one display placeholder",
        );
    }

    #[test]
    fn the_mermaid_wrap_fences_out_backtick_runs() {
        // The wrap's fence is one wider than the longest backtick run in the
        // source, so a diagram containing ``` can never break out of it.
        let doc = render_mermaid_document("graph TD;\n    %% ```\n    A-->B;");
        assert_eq!(
            doc.html.matches("data-mv-kind=\"mermaid\"").count(),
            1,
            "one diagram block even when the source carries a fence run",
        );
    }

    #[test]
    fn a_broken_mermaid_file_badges_at_its_block() {
        // FR-007's containment, format-wide: a broken `.mmd` badges at its
        // one block exactly like a broken fence - never a panic.
        let doc = render_mermaid_document("graph TD;\n    A-->>>");
        assert!(
            doc.html.contains("data-mv-kind=\"mermaid\""),
            "the block is present (badged), never dropped silently",
        );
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

    // ---------------------------------------------------------------
    // Design's split table — `render_document` parse behaviour
    // (GFM/footnote/math output; mermaid fence -> placeholder with the
    // source not literal; `$…$` / `$$…$$` -> math placeholders).
    // ---------------------------------------------------------------

    #[test]
    fn mermaid_fence_becomes_placeholder_carrying_its_source() {
        // FR-003 / AC-003 at the parse level: the fence body is not rendered
        // as literal code text; it rides a placeholder with its block id, and
        // the surrounding document renders normally.
        let source = fixture("mermaid.md");
        let doc = render_document(&source);
        assert!(doc.html.contains(
            "<div data-mv-block=\"0\" data-mv-kind=\"mermaid\" data-mv-source=\"flowchart TD\n"
        ));
        // `>` is attribute-escaped (`-->` below); getAttribute yields it back.
        assert!(doc
            .html
            .contains("Start[Open file] --&gt; Render[Render the payload]"));
        assert!(
            !doc.html.contains("language-mermaid") && !doc.html.contains("<pre"),
            "the mermaid fence must not render as a literal code block"
        );
        assert!(doc
            .html
            .contains("The diagram fence is above; this sentence stays ordinary text."));
        assert_eq!(
            doc.blocks,
            vec![BlockMark {
                id: 0,
                kind: BlockKind::Mermaid
            }]
        );
        assert!(doc.diagnostics.is_empty(), "healthy mermaid judges nothing");
        assert_invariants(&doc, &source);
    }

    #[test]
    fn inline_math_becomes_placeholder_with_exact_markup() {
        // FR-004 / AC-004 at the parse level: `$x^2$` becomes a placeholder
        // carrying the markup exactly as written (FR-013(iii)'s payload),
        // and the raw `$` delimiters show in no text node.
        let source = fixture("math.md");
        let doc = render_document(&source);
        assert!(doc
            .html
            .contains("<span data-mv-block=\"0\" data-mv-kind=\"math_inline\" data-mv-source=\"$x^2$\"></span>"));
        assert!(doc.html.contains("<p>Inline math "));
        assert!(doc.html.contains(" and display math:</p>"));
        assert!(doc.blocks.contains(&BlockMark {
            id: 0,
            kind: BlockKind::MathInline
        }));
        assert!(
            doc.diagnostics.is_empty(),
            "closed delimiters are not diagnostics"
        );
        assert_invariants(&doc, &source);
    }

    #[test]
    fn display_math_becomes_placeholder_with_exact_markup() {
        // FR-005 / AC-005 at the parse level: `$$\int_0^1 x\,dx$$` becomes a
        // display-math placeholder with its own markup; the `$$` delimiters
        // appear in no text node.
        let source = fixture("math.md");
        let doc = render_document(&source);
        assert!(doc
            .html
            .contains("<span data-mv-block=\"1\" data-mv-kind=\"math_display\" data-mv-source=\"$$\\int_0^1 x\\,dx$$\"></span>"));
        assert!(doc.blocks.contains(&BlockMark {
            id: 1,
            kind: BlockKind::MathDisplay
        }));
        assert!(doc.html.contains("Back to ordinary text."));
        assert_invariants(&doc, &source);
    }

    #[test]
    fn gfm_footnotes_render() {
        // Q-004's footnotes are part of the decided dialect set.
        let source = "text[^1]\n\n[^1]: the note\n";
        let doc = render_document(source);
        assert!(doc.html.contains("footnote-reference"), "{}", doc.html);
        assert!(doc.html.contains("footnote-definition"), "{}", doc.html);
        assert_invariants(&doc, source);
    }

    #[test]
    fn gfm_strikethrough_and_task_lists_render() {
        // Q-004's GFM set beyond tables (part 1 pinned tables; these two close
        // the enumeration: strikethrough + task lists).
        let source = "~~gone~~\n\n- [x] done\n- [ ] open\n";
        let doc = render_document(source);
        assert!(doc.html.contains("<del>gone</del>"), "{}", doc.html);
        assert!(doc.html.contains("type=\"checkbox\""), "{}", doc.html);
        assert_invariants(&doc, source);
    }

    #[test]
    fn math_in_code_never_becomes_a_placeholder_or_diagnostic() {
        // The parser's own boundaries decide: code spans, code blocks, escaped
        // dollars and closer-only dollars are not math attempts, so FR-007's
        // diagnostic stays absent (negative control for the detection rule).
        let source = "use `$HOME` here, keep the \\$5 discount and the 5$ price.\n\n```\ncost $5 in code\n```\n";
        let doc = render_document(source);
        assert!(doc.diagnostics.is_empty(), "{:?}", doc.diagnostics);
        assert!(doc.blocks.is_empty(), "{:?}", doc.blocks);
        assert!(doc.html.contains("<code>$HOME</code>"), "{}", doc.html);
        assert!(doc.html.contains("$5 discount"), "{}", doc.html);
        assert!(doc.html.contains("5$ price"), "{}", doc.html);
        assert!(doc.html.contains("cost $5 in code"), "{}", doc.html);
        assert_invariants(&doc, source);
    }

    // ---------------------------------------------------------------
    // Design's split table — `render_document` containment
    // (malformed fixtures yield a Diagnostic and a complete html;
    // hostile and 10 MB inputs do not panic) — FR-007 / AC-007.
    // ---------------------------------------------------------------

    #[test]
    fn malformed_fixture_yields_diagnostic_and_complete_html() {
        // The fixture carries both FR-007 detection points' inputs: one broken
        // mermaid fence (judged later, by mermaid.js) and one unterminated
        // math span (judged here). Both become placeholders; only the math
        // span becomes a Diagnostic; every other block renders.
        let source = fixture("malformed.md");
        let doc = render_document(&source);

        // Parse-time containment: exactly one UnterminatedMath, spanning the
        // bare `$` opener, attached to a real placeholder block.
        assert_eq!(
            doc.diagnostics,
            vec![Diagnostic {
                kind: DiagnosticKind::UnterminatedMath,
                span: source.find('$').unwrap()..source.find('$').unwrap() + 1,
                block: 1,
            }]
        );
        assert_eq!(
            doc.blocks,
            vec![
                BlockMark {
                    id: 0,
                    kind: BlockKind::Mermaid
                },
                BlockMark {
                    id: 1,
                    kind: BlockKind::MathInline
                },
            ]
        );

        // The delimiter is replaced in place; the paragraph's text keeps
        // rendering after it ("the rest of the document parses normally").
        assert!(
            doc.html
                .contains("Math that never closes: the cost is <span data-mv-block=\"1\" data-mv-kind=\"math_inline\" data-mv-source=\"$\"></span>5 and the paragraph keeps going normally."),
            "{}",
            doc.html
        );
        // The malformed mermaid fence is carried, not rendered as literal code
        // (`>` attribute-escaped in the source payload).
        assert!(doc
            .html
            .contains("A[unclosed bracket --&gt; this mermaid source is invalid"));
        assert!(!doc.html.contains("<pre"), "{}", doc.html);
        // The rest of the document renders — both healthy paragraphs intact.
        assert!(doc.html.contains(
            "The rest of this document must still render: a <em>healthy</em> paragraph."
        ));
        assert!(doc.html.contains("A trailing paragraph renders fine too."));
        assert_invariants(&doc, &source);
    }

    #[test]
    fn unterminated_display_delimiter_gets_one_display_diagnostic() {
        // `$$` arrives from the parser as two one-byte text runs; together
        // they are ONE unterminated display span: one placeholder, one
        // diagnostic, the span covering both dollars, text untouched.
        let source = "para\n\n$$never closes and keeps going";
        let doc = render_document(source);
        assert_eq!(doc.blocks.len(), 1, "{:?}", doc.blocks);
        assert_eq!(doc.blocks[0].kind, BlockKind::MathDisplay);
        assert_eq!(doc.diagnostics.len(), 1, "{:?}", doc.diagnostics);
        assert_eq!(
            doc.diagnostics[0].span,
            source.find("$$").unwrap()..source.find("$$").unwrap() + 2
        );
        assert_eq!(
            doc.html.matches("data-mv-block=").count(),
            1,
            "{}",
            doc.html
        );
        assert!(
            doc.html
                .contains("data-mv-source=\"$$\"></span>never closes and keeps going"),
            "{}",
            doc.html
        );
        assert_invariants(&doc, source);
    }

    #[test]
    fn pathological_input_never_panics() {
        // Architecture's mdcore "never a panic" over hostile shapes: runaway
        // nesting, unbalanced markup, dollar runs, broken fences, lone
        // delimiters at EOF, escape/entity mixtures, unicode.
        let spaced_dollars = "$ ".repeat(5000);
        let blockquote_run = "> ".repeat(2000);
        let bracket_run = "[".repeat(4000);
        let dollar_run = "$".repeat(4000);
        let math_run = "$x".repeat(4000);
        let hostile = [
            "",
            "$",
            "$$",
            "$$$",
            "\\$",
            "\\\\$x",
            spaced_dollars.as_str(),
            "<<<<<<<<<<",
            "[[[[[[",
            "```mermaid\nunterminated fence at end of input",
            "```\nunclosed code fence $x",
            blockquote_run.as_str(),
            bracket_run.as_str(),
            dollar_run.as_str(),
            math_run.as_str(),
            "ééé $ ééé\n\n$$ é",
            "<!DOCTYPE html><div>$",
            "|\t|$|\n|-|",
            "* * * $x",
            "# $x\n\n- $y\n\n1. $z",
        ];
        for input in hostile {
            let document = render_document(input);
            assert_invariants(&document, input);
        }
    }

    #[test]
    fn ten_megabyte_fixture_renders_without_panic() {
        // The split table's hostile/10 MB containment row: the full-size
        // fixture parses to a complete payload — no panic, no whole-document
        // failure, marks and diagnostics consistent.
        let source = fixture("10mb.md");
        let document = render_document(&source);
        assert!(!document.html.is_empty());
        assert_light_invariants(&document, &source);
    }

    #[test]
    fn sized_fixtures_keep_marks_and_diagnostics_consistent() {
        // The generated 1 MB fixture mixes paragraphs, tables, code, mermaid
        // and math — every block it produces gets exactly one mark, in
        // document order, and any diagnostic (the size cut can truncate a
        // delimiter pair) still names an existing block.
        let source = fixture("1mb.md");
        let document = render_document(&source);
        assert!(!document.html.is_empty());
        assert!(document.blocks.len() > 8, "{}", document.blocks.len());
        assert_light_invariants(&document, &source);
        // The occurrence invariant (exactly one placeholder element per
        // block) over the 100 KB fixture, where the per-block html scan is
        // affordable.
        let small_source = fixture("100kb.md");
        let small = render_document(&small_source);
        assert!(small.blocks.len() > 8, "{}", small.blocks.len());
        assert_invariants(&small, &small_source);
    }

    // ------------------------------------------------------------------
    // DS-015 / W13 step 2 — href marking (AC-027's mdcore-side legs;
    // design's split-table row "href marking (DS-015)": scheme-less
    // non-fragment hrefs ⇒ marker form with the raw text recoverable;
    // `http(s):`, other schemes and `#…` byte-identical; output stays
    // deterministic (A-002) and path-free (D2)).
    // ------------------------------------------------------------------

    /// AC-027 leg 1: scheme-less, non-fragment, non-protocol-relative hrefs —
    /// `other.md`, `./x`, `../x`, `docs/x`, a leading `/`, and the empty
    /// destination `[]()` — all become the shell's marker, through the
    /// classifier and end-to-end in the html the payload carries.
    #[test]
    fn scheme_less_hrefs_are_marked_for_the_shell() {
        for (raw, marker) in [
            ("other.md", "/__mv_open/?h=other.md"),
            ("./other.md", "/__mv_open/?h=.%2Fother.md"),
            ("../up/other.md", "/__mv_open/?h=..%2Fup%2Fother.md"),
            ("docs/foo.md", "/__mv_open/?h=docs%2Ffoo.md"),
            ("/root.md", "/__mv_open/?h=%2Froot.md"),
            ("", "/__mv_open/?h="),
        ] {
            assert_eq!(mark_href(raw).as_deref(), Some(marker), "raw href {raw:?}");
        }
        // End-to-end: the rendered attribute IS the marker — pulldown-cmark's
        // href escaping passes the percent-encoded form through byte-identical
        // (no `%` re-encoding — `escape_href`'s safe set carries it).
        let document = render_document("[go](other.md)");
        assert!(
            document.html.contains("href=\"/__mv_open/?h=other.md\""),
            "{}",
            document.html
        );
    }

    /// AC-027 leg 2: an absolute http/https href, another scheme (`mailto:`),
    /// an in-page anchor and a protocol-relative href are **untouched** by
    /// marking — `mark_href` declines them and the html keeps them
    /// byte-identical.
    #[test]
    fn absolute_anchor_mailto_and_protocol_relative_hrefs_pass_through() {
        for href in [
            "https://example.com/a?b=c#d",
            "http://example.com/",
            "mailto:docs@example.com",
            "#heading",
            "//example.com/mirror",
        ] {
            assert_eq!(mark_href(href), None, "href {href:?} must pass through");
            let document = render_document(&format!("[x]({href})"));
            assert!(
                document.html.contains(&format!("href=\"{href}\"")),
                "href {href:?} is not byte-identical in {}",
                document.html
            );
        }
    }

    /// AC-027 leg 3: the marker's encoding is exactly `encodeURIComponent` —
    /// spaces and UTF-8 bytes percent-encoded uppercase, the component-safe
    /// set (`A–Z a–z 0–9 - _ . ! ~ * ' ( )`) passed raw — so the shell's
    /// strict percent-decode recovers the author's href byte-for-byte
    /// (W13 step 3).
    #[test]
    fn the_marker_percent_encodes_exactly_like_encode_uri_component() {
        assert_eq!(
            mark_href("a b.md").as_deref(),
            Some("/__mv_open/?h=a%20b.md")
        );
        assert_eq!(
            mark_href("caf\u{e9}.md").as_deref(),
            Some("/__mv_open/?h=caf%C3%A9.md")
        );
        assert_eq!(
            mark_href("it's (fine)!*.md").as_deref(),
            Some("/__mv_open/?h=it's%20(fine)!*.md")
        );
    }

    /// AC-027/AC1's purity pin (architecture D2, design's reason (1)): the
    /// library source above the first `#[cfg(test)]` — everything
    /// `render_document` can ever run — carries no filesystem, no path types
    /// and no framework references. mdcore is `&str`-pure, so it *cannot*
    /// join a source directory and the marker stays origin-agnostic; the
    /// test module below may read fixtures, which is test-only I/O over the
    /// *input* handed to the pure function.
    #[test]
    fn the_render_path_stays_pure_and_path_free() {
        let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"))
            .expect("mdcore/src/lib.rs must be readable");
        let code = &source[..source
            .find("#[cfg(test)]")
            .expect("mdcore/src/lib.rs: expected a #[cfg(test)] module")];
        for forbidden in ["std::fs", "std::path", "PathBuf", "Path"] {
            assert!(
                !code.contains(forbidden),
                "D2: the render path must not reference {forbidden}"
            );
        }
    }
}
