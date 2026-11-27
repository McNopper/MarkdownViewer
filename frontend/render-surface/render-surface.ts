// render-surface — the webview's document surface (architecture component
// C5 / design C5): the single DOM copy of the document, placeholder
// resolution for the bundled offline mermaid.js and KaTeX, per-block error
// badges (FR-007), and the visible FR-006 error state — presented by
// replacement, never merged (FR-002).
//
// Imports: the TypeScript mirror and the DOM only (D4 — no `@tauri-apps/*`,
// no bridge). The one shell-bound emission is a DOM CustomEvent
// (`mv:block-error`, DS-007): a DOM hop is not a module edge, so the bridge
// can forward it without this module ever importing Tauri APIs.
//
// The placeholder elements this module resolves are mdcore's handoff
// contract (mdcore/src/lib.rs crate docs — "C5 reads these"):
//   <div  data-mv-block="N" data-mv-kind="mermaid"      data-mv-source="…"></div>
//   <span data-mv-block="N" data-mv-kind="math_inline"  data-mv-source="$…$"></span>
//   <span data-mv-block="N" data-mv-kind="math_display" data-mv-source="$$…$$"></span>
// `data-mv-source` round-trips byte-faithfully through getAttribute, which
// is also what FR-013(iii)'s exact-makeup copy will read later (O8).

import type {
  BlockError,
  BlockId,
  BlockKind,
  DiagnosticKind,
  ReadErrorKind,
  RenderPayload,
} from "../contract/messages";

/** The element that holds the one DOM copy (index.html's initial empty state). */
const ROOT_ID = "mv-document";

/**
 * Presentation copy, keyed by kind — deliberately owned here: "the badge and
 * error strings live in render-surface, keyed by kind, because presentation
 * is the webview's job" (design, AD-004; the micro-decision design hands to
 * implementation). Every string below is static text set via textContent —
 * nothing from a payload or a parser ever becomes markup.
 */
const READ_ERROR_COPY: Record<ReadErrorKind, string> = {
  missing: "The file could not be found.",
  permission_denied: "The file could not be read — access denied.",
  not_text_file: "The file is not a text file.",
  io: "The file could not be read due to an I/O error.",
};

const DIAGNOSTIC_COPY: Record<DiagnosticKind, string> = {
  unterminated_math: "Unterminated math expression — check the $ delimiters.",
};

const BLOCK_BADGE_COPY: Record<BlockKind, string> = {
  mermaid: "This diagram could not be rendered.",
  math_inline: "This formula could not be rendered.",
  math_display: "This formula could not be rendered.",
};

/** Why the bundled renderers are globals, not imports (D4: the mirror and
 *  the bundled static assets only). The scripts in index.html load the UMD
 *  builds before the module entry runs. */
declare global {
  interface Window {
    mermaid?: {
      render(id: string, text: string): Promise<string | { svg: string }>;
      initialize(config?: Record<string, unknown>): void;
    };
    katex?: {
      render(
        tex: string,
        element: Element,
        options?: { throwOnError?: boolean; displayMode?: boolean },
      ): void;
    };
  }
}

/** Presentation epoch: `present` bumps it, so an in-flight resolution from a
 *  superseded payload stops before touching the DOM or signalling the shell
 *  (the design's epoch pattern — the O8 `FindState.epoch` invariant applied
 *  to block resolution). */
let epoch = 0;

/** Unique mermaid render ids per attempt (a retry after a failed render must
 *  never collide with the previous attempt's id). */
let diagramAttempts = 0;

/**
 * Present one payload (design C5's whole contract): synchronously replace
 * the document DOM — one operation, one copy — badge parse-time diagnostics
 * without attempting resolution (W6b step 2), then resolve each remaining
 * placeholder independently: KaTeX over the math source, mermaid.run's
 * `render` over the diagram source, a failure contained at its own block
 * (FR-007: badge in place, `mv:block-error` dispatched, nothing throws past
 * the block).
 */
export function present(payload: RenderPayload): void {
  const root = document.getElementById(ROOT_ID);
  if (!root) {
    // Not success — logged where it happens; the markup is ours, so this
    // means index.html and app.js were shipped mismatched.
    console.error(`render-surface: #${ROOT_ID} missing from the document`);
    return;
  }

  epoch += 1;
  root.classList.remove("mv-empty");

  if (payload.state === "unreadable") {
    // FR-006 / W6(a) step 3: a visible message keyed by kind, window
    // untouched and responsive — File→Open recovers (no modal, no exit).
    const message = document.createElement("p");
    message.className = "mv-read-error";
    message.textContent = READ_ERROR_COPY[payload.kind];
    root.replaceChildren(message);
    return;
  }

  const currentEpoch = epoch;
  // The single, whole-document swap (NFR-MEM-001's one DOM copy; FR-002's
  // replace-never-merge: the new document *is* the view).
  root.innerHTML = payload.html;

  const diagnostics = new Map<BlockId, DiagnosticKind>(
    payload.diagnostics.map((diagnostic) => [diagnostic.block, diagnostic.kind]),
  );
  const slots = Array.from(
    root.querySelectorAll<HTMLElement>("[data-mv-kind][data-mv-block]"),
  );

  for (const slot of slots) {
    const block = Number(slot.dataset.mvBlock);
    const kind = slot.dataset.mvKind as BlockKind | undefined;
    if (!Number.isInteger(block) || kind === undefined) {
      // mdcore's invariant says every slot carries both — a mismatch is a
      // contract break, not a user-visible error: logged, slot left as is.
      console.warn("render-surface: placeholder without data-mv-block/kind", slot);
      continue;
    }

    const diagnostic = diagnostics.get(block);
    if (diagnostic !== undefined) {
      // W6b step 2: parse-time diagnostics badge immediately — the block
      // never reaches a resolution attempt.
      replaceWithBadge(slot, DIAGNOSTIC_COPY[diagnostic]);
      continue;
    }

    const source = slot.getAttribute("data-mv-source") ?? "";
    const badgeCopy = kind in BLOCK_BADGE_COPY ? BLOCK_BADGE_COPY[kind] : undefined;
    if (badgeCopy === undefined) {
      console.warn(`render-surface: unknown placeholder kind ${JSON.stringify(kind)}`);
      continue;
    }
    // Each block resolves independently: a rejection inside resolveBlock is
    // already contained (FR-007), so the list below cannot reject.
    void resolveBlock(slot, kind, source, block, badgeCopy, currentEpoch);
  }
}

/** Resolve one placeholder; every failure ends in that block's badge. */
async function resolveBlock(
  slot: HTMLElement,
  kind: BlockKind,
  source: string,
  block: BlockId,
  badgeCopy: string,
  currentEpoch: number,
): Promise<void> {
  try {
    if (kind === "mermaid") {
      const svg = await renderDiagram(source, block);
      if (currentEpoch !== epoch) return; // a newer document owns this block
      slot.innerHTML = svg;
      return;
    }

    const katex = window.katex;
    if (!katex) {
      throw new Error("KaTeX asset missing from the bundle");
    }
    if (currentEpoch !== epoch) return;
    // display math is a <span> (mdcore cannot emit a <div> in an inline
    // context) — displayMode plus the surface's CSS makes it block-level.
    katex.render(source, slot, {
      throwOnError: true,
      displayMode: kind === "math_display",
    });
  } catch (error) {
    if (currentEpoch !== epoch) {
      return; // stale failure: no badge, no signal for a replaced document
    }
    // FR-007/W6b step 3: contained at this block; the rest keeps rendering.
    console.warn(`render-surface: block ${block} failed to resolve:`, error);
    replaceWithBadge(slot, badgeCopy);
    dispatchBlockError({ kind, position: block });
  }
}

/** Render one mermaid diagram to its SVG string (mermaid's own judgement —
 *  mdcore cannot parse mermaid syntax, design C1: "only mermaid.js in the
 *  webview can judge it"). */
async function renderDiagram(source: string, block: BlockId): Promise<string> {
  const mermaid = window.mermaid;
  if (!mermaid) {
    throw new Error("mermaid asset missing from the bundle");
  }
  diagramAttempts += 1;
  const result = await mermaid.render(`mv-diagram-${block}-${diagramAttempts}`, source);
  return typeof result === "string" ? result : result.svg;
}

/** Replace a slot in place with its badge (FR-007: the indication sits where
 *  the block was; nothing else in the document moves). */
function replaceWithBadge(slot: Element, text: string): void {
  const badge = document.createElement("span");
  badge.className = "mv-badge";
  badge.textContent = text;
  slot.replaceWith(badge);
}

/** The reverse path (design DS-007): a CustomEvent is not a module edge, so
 *  this module still imports nothing but the mirror (D4) — the bridge
 *  listens and forwards the detail unchanged as `WebviewToShell.BlockError`. */
function dispatchBlockError(detail: BlockError): void {
  document.dispatchEvent(new CustomEvent<BlockError>("mv:block-error", { detail }));
}

// The launch default: an explicit, rendering-only mermaid initialization —
// no auto-run of any document class (our placeholders are data-attribute
// driven), defaults otherwise (W1 step 4: chrome and defaults exist before
// any document does).
window.mermaid?.initialize({ startOnLoad: false });
