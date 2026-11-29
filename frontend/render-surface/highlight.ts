// highlight — DS-018's frontend post-pass (FR-023 / O19): token spans over the
// `language-*` classes pulldown-cmark already emits (`<pre><code
// class="language-…">`, html.rs — the surface's own selector, `pre >
// code[class^="language-"]`). For each fenced block whose tag
// `hljs.getLanguage` knows, the engine wraps the SAME text in token spans; an
// unknown or absent tag leaves the block plain — **unknown language = plain
// pre, no badge** (FR-023's rule: an unrecognized tag is not a rendering
// failure, so FR-007's visible indication stays reserved), and
// auto-detection stays off so "unknown" never silently colors.
//
// Crossing audit (design's stated consequence): this is presentation only -
// no `BlockKind` growth (`Mermaid | MathInline | MathDisplay` untouched), no
// message, no capability, no eval; the seven-message set (seven since AR-3's
// grant, T-079) and the two-entry
// capability floor stand, because the pass speaks only to the DOM the swap
// just produced (D4: the module imports nothing - not even the contract).
//
// The engine is a bundled offline global-script asset (`window.hljs`, loaded
// by index.html before the module entry runs — the mermaid/katex precedent's
// load-order guarantee, SW-003/Q-003: never fetched, CDN never an option; the
// build assembles it from the locked package, see build-frontend.mjs step 3).
//
// Copy stays correct by construction (FR-013(i)): `hljs.highlight` escapes
// the source text first and wraps it in spans, so decoding the written value
// yields the original text byte-for-byte — selection copy puts exactly the
// code text on the clipboard (the engine-level round trip is pinned in the
// trial's probe evidence; token spans are styling, not payload). The engine
// boundary is contained the way the block resolvers are: a failure leaves the
// block plain and is logged where it happens.

/** The bundled engine's shape, resolved off `window` exactly like the
 *  mermaid/katex globals (index.html's pre-module script tags — no import,
 *  D4). */
declare global {
  interface Window {
    hljs?: {
      getLanguage(name: string): unknown;
      highlight(
        text: string,
        options: { language: string; ignoreIllegals: boolean },
      ): { value: string };
    };
  }
}

/** pulldown's class prefix — the literal `language-` the selector matches. */
const LANGUAGE_CLASS = "language-";

/**
 * Highlight every known-language fence below `root`; plain blocks stay plain.
 * Called from `present`'s blocks-after phase (DS-018) — one presentation, one
 * pass, re-run on every `present` because the swap invalidated the old DOM.
 */
export function highlightCodeBlocks(root: ParentNode): void {
  const hljs = window.hljs;
  if (!hljs) {
    // Shipped-mismatched bundle: logged where it happens; every block stays
    // plain — an unhighlighted block is not a rendering failure (FR-023's
    // rule applies to this leg too, no badge).
    console.error("highlight: highlight.js asset missing from the bundle");
    return;
  }

  const codes = root.querySelectorAll('pre > code[class^="language-"]');
  for (const code of codes) {
    const tag = languageTag(code);
    if (tag === null || !hljs.getLanguage(tag)) continue; // unknown tag = plain pre

    const source = code.textContent ?? "";
    try {
      code.innerHTML = hljs.highlight(source, { language: tag, ignoreIllegals: true }).value;
    } catch (error) {
      // Contained at this block: the source text already on screen stays, the
      // rest of the document keeps highlighting, nothing throws past it.
      console.warn(`highlight: could not highlight language-${tag}:`, error);
    }
  }
}

/** The fence tag carried by the element's class list, or `null` when the
 *  selector matched but no `language-` token is actually present (empty tag
 *  never reaches the engine — auto-detection stays off). */
function languageTag(code: Element): string | null {
  for (const name of code.classList) {
    if (name.startsWith(LANGUAGE_CLASS)) {
      const tag = name.slice(LANGUAGE_CLASS.length);
      return tag.length > 0 ? tag : null;
    }
  }
  return null;
}
