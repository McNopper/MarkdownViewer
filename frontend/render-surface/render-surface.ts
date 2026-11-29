// render-surface — the webview's document surface (architecture component
// C5 / design C5): the single DOM copy of the document, placeholder
// resolution for the bundled offline mermaid.js and KaTeX, per-block error
// badges (FR-007), and the visible FR-006 error state — presented by
// replacement, never merged (FR-002). Since FR-023 it also runs the
// highlight post-pass over the presented fences (DS-018 — `highlight.ts`,
// beside this module).
//
// Since O8 it also hosts the reading affordances **inside this boundary**:
// the find bar (FR-012 / W7), the skin derivation (FR-014 / W9 — the control
// itself moved into the native View menu under FR-017) and the per-block copy
// controls with their canvas rasterization (FR-013 / W8). All are
// contract-free except the single copy message, which leaves as a DOM
// CustomEvent the bridge forwards. Since O13–O19 it also owns two
// presentation scalars, equally contract-free in their APPLICATION: the zoom
// scale (FR-018 / DS-017, one CSS property — the SCALE never crosses, though
// the menu route's one-shot STEP rides `view.zoom` since O23–O25 (DS-022),
// and since FR-025 the value persists in the page's own `localStorage` key
// `zoom` — DS-020's
// one value only the page ever sees, so the page is the one store for it)
// and the layout mode (FR-019 / DS-016 → DS-020: one attribute, no control
// and no store here — this surface applies whatever `view` the render
// message carries, and the shell is the single writer of the layout value).
// Since O29/O30 (DS-025) it also PLACES the pagination pass: the A4-only
// splitter lives beside this module (`paginator.ts`) and is scheduled here —
// after the swap, after the blocks-after phase, after the first painted
// frame — with the find integration (epoch redraw, page-first scroll, the
// W7 step 6 index drop) pushed into it through its hooks.
//
// Imports: the TypeScript mirror and the DOM only (D4 — no `@tauri-apps/*`,
// no bridge, no plugin JS package: the `write-clipboard` message *is* the
// only path to the clipboard, DS-009). The shell-bound emissions are DOM
// CustomEvents (`mv:block-error`, DS-007; `mv:write-clipboard`, DS-009): a
// DOM hop is not a module edge, so the bridge can forward them without this
// module ever importing Tauri APIs.
//
// The placeholder elements this module resolves are mdcore's handoff
// contract (mdcore/src/lib.rs crate docs — "C5 reads these"):
//   <div  data-mv-block="N" data-mv-kind="mermaid"      data-mv-source="…"></div>
//   <span data-mv-block="N" data-mv-kind="math_inline"  data-mv-source="$…$"></span>
//   <span data-mv-block="N" data-mv-kind="math_display" data-mv-source="$$…$$"></span>
// `data-mv-source` round-trips byte-faithfully through getAttribute, which
// is also what FR-013(iii)'s exact-markup copy reads (W8 step 3).

import type {
  BlockError,
  BlockId,
  BlockKind,
  ClipboardWrite,
  DiagnosticKind,
  LayoutMode,
  ReadErrorKind,
  RenderView,
  ZoomCommand,
} from "../contract/messages";
import { highlightCodeBlocks } from "./highlight";
import {
  anchorRecord,
  anchorRestore,
  installPrintPageRule,
  invalidate,
  PAGE_CLASS,
  removePrintPageRule,
  scrollPageIntoView,
  setPaginationHooks,
  unpaginate,
} from "./paginator";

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

/** W8's copy labels — static text, `textContent` only (same rule as above). */
const COPY_LABEL = "Copy";
const COPY_ARIA: Record<"diagram" | "math", string> = {
  diagram: "Copy diagram as image",
  math: "Copy formula markup",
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
 *  (the design's epoch pattern — the O8 `FindState.epoch` / `FindIndex.epoch`
 *  invariant applied to block resolution). */
let epoch = 0;

/** Unique mermaid render ids per attempt (a retry after a failed render must
 *  never collide with the previous attempt's id). */
let diagramAttempts = 0;

/**
 * Present one `RenderView` (design C5's whole contract, widened by DS-020):
 * **apply `view` first, then present** — `view.layout` lands whether or not a
 * document rides along (in `Empty` the flip is invisible but still applied, so
 * the surface can never drift from the shell's record), with W15 step 4's
 * anchor record when the DOM is kept; then, only when `payload` is `Some`,
 * the rest runs exactly as it always did: synchronously replace the document
 * DOM — one operation, one copy — badge parse-time diagnostics without
 * attempting resolution (W6b step 2), then resolve each remaining placeholder
 * independently: KaTeX over the math source, mermaid.run's `render` over the
 * diagram source, a failure contained at its own block (FR-007: badge in
 * place, `mv:block-error` dispatched, nothing throws past the block); and —
 * since FR-023 — run the highlight post-pass over the presented fences
 * (DS-018: known tag → token spans over the same text, unknown tag → plain
 * block, no badge). `payload: None` is the view-only update: attribute flip +
 * re-scroll, **no swap, no epoch bump, no find invalidation, no block
 * resolution, no highlight pass** — and, since O23–O25, it may carry DS-022's
 * one-shot `view.zoom` step beside the unchanged `layout`, applied through
 * the very step functions the chords run (so the menu route lands FR-025's
 * single persisted zoom value for free).
 */
export function present(view: RenderView): void {
  const { payload, view: settings } = view;
  const root = document.getElementById(ROOT_ID);
  if (!root) {
    // Not success — logged where it happens; the markup is ours, so this
    // means index.html and app.js were shipped mismatched.
    console.error(`render-surface: #${ROOT_ID} missing from the document`);
    return;
  }

  // C5's "applies `view` first, then presents": the layout lands BEFORE any
  // payload work, so a menu click and a document render can never disagree
  // about the mode — and DS-022's one-shot `zoom` step, when a message
  // carries one, runs through the same functions the chords run (the menu
  // route and the chord route are one implementation).
  applyLayout(root, settings.layout, payload === null);
  applyViewZoom(settings.zoom);
  if (payload === null) return; // the view-only update: nothing else runs

  epoch += 1;
  // W7 step 6: every presentation invalidates the find state and drops the
  // index — O(1), before the swap, so no find work lands inside PERF-002's
  // 300 ms window (system.md's mandate 2).
  invalidateFind();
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

  // DS-018 (FR-023): the highlight post-pass joins the blocks-after phase —
  // the swap has replaced the DOM, and the tagged fences below are tokenized
  // in place: spans over the SAME text (copy and find keep working — the find
  // index is built lazily afterwards and its carry rule already spans
  // adjacent text nodes), unknown tags left plain, no badge. It touches only
  // `pre > code`, which no placeholder owns, so the resolution loop above is
  // untouched; the whole pass is presentation, so nothing crosses (no
  // message, no capability, no BlockKind growth).
  highlightCodeBlocks(root);

  // DS-025's placement of the pagination pass — POST-present (after the
  // swap) and POST-blocks-after (this line, the phase's last statement), and
  // — paint-first, literally — two frames out: frame N's rAF callback runs
  // BEFORE frame N paints the new content, frame N+1's runs AFTER it, so
  // the first frame never waits on the pass (PERF-001's structural support).
  // A4-only inside `invalidate`: with no `data-layout` nothing is scheduled
  // (infinite: no pass, no container, no width), and any settle/mode/zoom
  // landing before the frames fire coalesces into this ONE pass.
  requestAnimationFrame(() => {
    requestAnimationFrame(() => invalidate("present"));
  });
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
      // W8 step 2: the diagram's copy affordance, on the resolved figure
      // (the payload is the SVG now in this block — the source attribute is
      // never touched, so no mermaid source can reach the clipboard).
      attachCopyControl(slot, kind);
      // DS-025 step 7: an async settle re-frames an A4 document's sheets —
      // coalesced (a burst of settles causes ONE trailing pass, never one
      // per block); in infinite mode `invalidate` schedules nothing.
      invalidate("settle");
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
    // W8 step 2: the formula's copy affordance. The placeholder keeps
    // `data-mv-source` (its children were replaced, its attributes were
    // not), so the payload is one getAttribute away — no lookup outside
    // `present`'s output (design C5).
    attachCopyControl(slot, kind);
    invalidate("settle"); // DS-025 step 7: the settled height re-frames sheets
  } catch (error) {
    if (currentEpoch !== epoch) {
      return; // stale failure: no badge, no signal for a replaced document
    }
    // FR-007/W6b step 3: contained at this block; the rest keeps rendering.
    console.warn(`render-surface: block ${block} failed to resolve:`, error);
    replaceWithBadge(slot, badgeCopy);
    dispatchBlockError({ kind, position: block });
    invalidate("settle"); // the badge's height re-frames sheets too (coalesced)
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

// ===========================================================================
// O8 — the three reading affordances, all C5-internal. Nothing below crosses
// the boundary except `mv:write-clipboard` (W8 step 4), which the bridge
// forwards as the contract's fourth message (DS-009).
// ===========================================================================

// ---------------------------------------------------------------------------
// W9 — skins (FR-014, since FR-017 / DS-012 amended by DS-014): the *choice*
// lives shell-side — the native View menu's mark plus its `set_theme` pin
// (W12) — so what remains here is the derivation only: `data-skin` carries
// the EFFECTIVE skin (`dark` | `bright` — the DOM carries the derived
// effective skin; `system` resolves through `prefers-color-scheme` before it
// ever reaches the attribute). One listener, one attribute, no control, no
// session state, no storage: since FR-025 the CHOICE persists in the shell's
// record (DS-020) and the shell pins it via `set_theme` BEFORE the page's
// first evaluation (W17 step 2), so this surface's launch derivation simply
// reads the media query *with the pin already in it*; with no record nothing
// is pinned and `tauri.conf.json` still carries no `theme` key [measured], so
// launch reads system. The surface itself still reads no storage for the skin
// (W9 step 1: "the record is read shell-side").
// ---------------------------------------------------------------------------

/** The effective skin the attribute holds — the derived result, never the
 *  three-value requirement vocabulary (that lives menu-side: DS-014). */
type EffectiveSkin = "dark" | "bright";

/** W9's one `prefers-color-scheme` query: the launch derivation and the live
 *  change listener (O8's shipped listener) both ride this single object —
 *  the media query is the only thing this module reads for the skin. */
const darkScheme = window.matchMedia("(prefers-color-scheme: dark)");

/** W9 step 1: derive the effective skin from the current OS preference —
 *  `system` resolves here, which is why nothing frontend-side ever has to
 *  hold it as a value of its own. */
function deriveSkin(): EffectiveSkin {
  return darkScheme.matches ? "dark" : "bright";
}

/** Apply the derived skin: the root attribute and nothing else — no control
 *  state (the header row is gone, FR-017), no `present`, no re-read, no
 *  reload: a variable swap is a style recalc (W9 step 3). */
function applySkin(skin: EffectiveSkin): void {
  document.documentElement.dataset.skin = skin;
}

/** W9 step 2 (DS-012 amended): the one listener, always on and now
 *  UNCONDITIONAL — the old `skin == System` gate retired with the
 *  frontend-held choice. An explicit shell selection arrives *as* a pinned
 *  media query (W12's theme chain), so re-deriving from the query applies it
 *  too; while the window is unpinned, the same re-derivation follows a live
 *  OS flip. Explicit-wins and system-follows both hold without this surface
 *  ever holding a choice of its own. */
function onSystemColorSchemeChange(): void {
  applySkin(deriveSkin());
}

// ---------------------------------------------------------------------------
// W7 — in-document search (FR-012): `FindState` + a lazily built, single-copy
// `FindIndex` + an overlay that never touches the presented DOM (DS-011).
// ---------------------------------------------------------------------------

/** A live text node plus the offset its segment starts at (design's
 *  `TextSegment`): a reference, never a copy of the text (mandate 3). */
interface TextSegment {
  node: Text;
  start: number;
}

/** One end of a match: a live node and a node-relative offset. */
interface NodeOffset {
  node: Text;
  offset: number;
}

interface MatchRange {
  start: NodeOffset;
  end: NodeOffset;
}

/** The index: built once per presentation, on the first find invocation
 *  only, and dropped by `present` (design's `FindIndex`). */
interface FindIndex {
  segments: TextSegment[];
  epoch: number;
}

interface FindState {
  open: boolean;
  query: string;
  matches: MatchRange[];
  current: number | null;
  epoch: number;
}

/** Where a character sits in the index, before it becomes a `NodeOffset`. */
interface SegmentPos {
  segment: number;
  offset: number;
}

/** The chrome strip's elements, once mounted (index.html's static markup). */
interface FindChrome {
  bar: HTMLElement;
  query: HTMLInputElement;
  count: HTMLElement;
  overlay: HTMLElement;
}

const findState: FindState = {
  open: false,
  query: "",
  matches: [],
  current: null,
  epoch: 0,
};

/** Mandate 1/2/3 in one variable: `null` until the first find invocation,
 *  `null` again at every `present`, and never a text copy while it exists. */
let findIndex: FindIndex | null = null;
let findChrome: FindChrome | null = null;
let overlayRedrawScheduled = false;

/** W7 step 6 (system.md's mandate 2): any presentation clears the find state
 *  and **drops** the index — O(1), no synchronous re-walk of the 1 MB text
 *  inside PERF-002's 300 ms window. The next Ctrl+F rebuilds lazily from the
 *  swapped DOM (mandate 1). */
function invalidateFind(): void {
  findIndex = null;
  findState.open = false;
  findState.query = "";
  findState.matches = [];
  findState.current = null;
  findState.epoch = epoch;

  const chrome = findChrome;
  if (chrome !== null) {
    chrome.bar.hidden = true;
    chrome.query.value = "";
    chrome.count.textContent = "";
    chrome.count.classList.remove("mv-no-match");
    chrome.overlay.replaceChildren();
  }
}

/** Mandate 1: the index is built **here** — the first find invocation — and
 *  nowhere else; `present` only drops it. Mandate 3: every entry is a live
 *  node reference plus an offset, so the document text exists once, in the
 *  DOM (MEM-001's single-DOM rule). */
function currentFindIndex(): FindIndex {
  const existing = findIndex;
  if (existing !== null && existing.epoch === epoch) return existing;

  const segments: TextSegment[] = [];
  const root = document.getElementById(ROOT_ID);
  if (root !== null) collectTextSegments(root, segments);
  const built: FindIndex = { segments, epoch };
  findIndex = built;
  return built;
}

/** The ordered text segments of the presented document, in document order.
 *
 *  `[data-mv-kind]` subtrees are skipped on purpose: a rendered diagram is
 *  an image and contributes no searchable text (FR-012's own reading), and
 *  KaTeX's hidden MathML carries the formula's original markup — which
 *  FR-004/FR-005 keep out of view. Neither is "the text as displayed", so
 *  neither is indexed; every other text node is taken whole (`start` is its
 *  offset inside the node), and no text is copied anywhere.
 */
function collectTextSegments(node: Node, segments: TextSegment[]): void {
  for (const child of node.childNodes) {
    if (child instanceof Text) {
      segments.push({ node: child, start: 0 });
    } else if (child instanceof Element && !child.hasAttribute("data-mv-kind")) {
      collectTextSegments(child, segments);
    }
  }
}

/** Plain, case-insensitive literal matching with the query-length tail
 *  carried across adjacent segments (W7 step 3): a phrase split across two
 *  text nodes still matches, and the carry costs O(query), never
 *  O(document). No regex, no wildcards, no case toggle, no replace —
 *  FR-012's floor and C-003's line. */
function findMatches(index: FindIndex, query: string): MatchRange[] {
  const needle = query.toLowerCase();
  const length = needle.length;
  if (length === 0) return [];

  const matches: MatchRange[] = [];
  const carryLength = length - 1;
  let carry = "";
  let carryStart: SegmentPos = { segment: 0, offset: 0 };

  for (let segment = 0; segment < index.segments.length; segment += 1) {
    const entry = index.segments[segment];
    // The tail of everything seen so far, prepended: this is the carry that
    // lets a phrase spanning two text nodes match.
    const scanned = carry + entry.node.data.toLowerCase();

    for (let at = scanned.indexOf(needle); at !== -1; at = scanned.indexOf(needle, at + length)) {
      const end = at + length;
      // A match ending inside the carry was already recorded when that
      // segment was the current one — only a match reaching into this
      // segment is new (that is what keeps the carry from double-counting).
      if (end > carry.length) {
        const start = positionAt(carry, carryStart, segment, at, index.segments);
        const stop = positionAt(carry, carryStart, segment, end, index.segments);
        matches.push({
          start: materialize(start, index.segments),
          end: materialize(stop, index.segments),
        });
      }
    }

    if (carryLength === 0 || scanned.length === 0) {
      carry = "";
      carryStart = { segment, offset: entry.start };
      continue;
    }
    const keep = Math.min(carryLength, scanned.length);
    const from = scanned.length - keep;
    const origin = positionAt(carry, carryStart, segment, from, index.segments);
    carry = scanned.slice(from);
    carryStart = origin;
  }

  return matches;
}

/** Map an index inside `previousCarry + currentSegmentText` back to a
 *  position in the index. Inside the carry the walk is bounded by the carry
 *  itself — O(query length), never O(document); inside the current segment
 *  it is a direct index (W7 step 3's carry rule). */
function positionAt(
  previousCarry: string,
  previousStart: SegmentPos,
  segment: number,
  at: number,
  segments: TextSegment[],
): SegmentPos {
  if (at < previousCarry.length) return advance(previousStart, at, segments);
  return { segment, offset: segments[segment].start + (at - previousCarry.length) };
}

/** Walk `characters` forward from a position, crossing segment boundaries —
 *  bounded by the caller's carry, so never a document-length walk. */
function advance(from: SegmentPos, characters: number, segments: TextSegment[]): SegmentPos {
  let { segment, offset } = from;
  let remaining = characters;
  while (remaining > 0 && segment < segments.length) {
    const available = segments[segment].node.length - offset;
    if (remaining < available) {
      offset += remaining;
      remaining = 0;
    } else {
      remaining -= available;
      segment += 1;
      offset = 0;
    }
  }
  return { segment, offset };
}

/** Turn an index position into the (node, offset) pair a `Range` speaks —
 *  still a reference to the live node, never a copy of its text. */
function materialize(position: SegmentPos, segments: TextSegment[]): NodeOffset {
  const entry = segments[position.segment];
  return { node: entry.node, offset: position.offset };
}

/** The index pair behind one match (design's `MatchRange`). */
function rangeOf(match: MatchRange): Range {
  const range = document.createRange();
  range.setStart(match.start.node, match.start.offset);
  range.setEnd(match.end.node, match.end.offset);
  return range;
}

/** W7 step 4: draw the indication — one rectangle per client rect of each
 *  match range, in an overlay that **never mutates the presented DOM**
 *  (replace-never-merge and the single-DOM copy stay literal; KaTeX and
 *  mermaid subtrees are untouched). The active match takes the stronger
 *  class, which is FR-012's "navigated to distinguishable from the others".
 */
function drawOverlay(): void {
  const chrome = findChrome;
  if (chrome === null) return;
  // `FindState.epoch` ties the indication to the presentation that produced
  // it: a state from a superseded document draws nothing (design's field).
  if (!findState.open || findState.epoch !== epoch || findState.matches.length === 0) {
    chrome.overlay.replaceChildren();
    return;
  }

  const range = document.createRange();
  const fragment = document.createDocumentFragment();
  for (let position = 0; position < findState.matches.length; position += 1) {
    const match = findState.matches[position];
    range.setStart(match.start.node, match.start.offset);
    range.setEnd(match.end.node, match.end.offset);
    const rects = range.getClientRects();
    for (let index = 0; index < rects.length; index += 1) {
      const rect = rects[index];
      const hit = document.createElement("div");
      hit.className = position === findState.current ? "mv-hit mv-hit-active" : "mv-hit";
      // Document coordinates: the overlay is absolutely positioned at the
      // document origin, so the rectangles scroll with the text they mark.
      hit.style.left = `${rect.left + window.scrollX}px`;
      hit.style.top = `${rect.top + window.scrollY}px`;
      hit.style.width = `${rect.width}px`;
      hit.style.height = `${rect.height}px`;
      fragment.appendChild(hit);
    }
  }
  chrome.overlay.replaceChildren(fragment);
}

/** W7 step 4's count: `current+1 / matches.len()`, or the no-match
 *  indication at zero — FR-012's third element. An empty query reports
 *  nothing: there is nothing to count yet. */
function updateCount(): void {
  const chrome = findChrome;
  if (chrome === null) return;
  if (findState.query === "") {
    chrome.count.textContent = "";
    chrome.count.classList.remove("mv-no-match");
    return;
  }
  if (findState.matches.length === 0) {
    chrome.count.textContent = "no matches";
    chrome.count.classList.add("mv-no-match");
    return;
  }
  chrome.count.classList.remove("mv-no-match");
  chrome.count.textContent = `${(findState.current ?? 0) + 1} / ${findState.matches.length}`;
}

/** Recompute the matches for the current query (W7 step 3 → step 4). */
function recomputeMatches(): void {
  findState.matches = findMatches(currentFindIndex(), findState.query);
  findState.current = findState.matches.length > 0 ? 0 : null;
  findState.epoch = epoch;
  drawOverlay();
  updateCount();
}

/** W7 step 5: move through the matches with wrap in **both** directions,
 *  then bring the active one into view and redraw (its rects may only exist
 *  now that it is on screen — `content-visibility` lays out on demand). */
function moveCurrent(delta: number): void {
  const total = findState.matches.length;
  if (total === 0 || findState.epoch !== epoch) return;
  const from = findState.current ?? 0;
  findState.current = (((from + delta) % total) + total) % total;
  scrollCurrentIntoView();
  drawOverlay();
  updateCount();
}

/** Scroll the active match's rect into view, clear of the sticky chrome
 *  strip (W7 step 5: "scrolling the active rect into view"). Since O29/O30
 *  it runs PAGE-FIRST (DS-025's invariant 3 (iii)): in a paginated mode the
 *  match's top-level frame is the `.mv-page` box, whose rect is exact even
 *  while its contents are culled (fixed size) — scrolling THAT into view
 *  first un-culls the match's subtree, the range rectangle below is read
 *  after it, and when the rect has no geometry yet (the in-between frame)
 *  FR-019's quoted flow-position fallback covers the moment and the
 *  following frame reads and lands on the real rectangle. In infinite mode
 *  the frame is the block itself and every step is today's, unchanged. */
function scrollCurrentIntoView(): void {
  const position = findState.current;
  if (position === null) return;
  const match = findState.matches[position];
  const frame = match.start.node.parentElement?.closest<HTMLElement>(`#${ROOT_ID} > *`);
  const paginated = frame instanceof HTMLElement && frame.classList.contains(PAGE_CLASS);
  if (paginated) scrollPageIntoView(frame);

  const rect = rangeOf(match).getClientRects().item(0);
  if (rect === null) {
    // The match's frame has not laid out its contents yet (an off-screen
    // `content-visibility` subtree): fall back to the frame's flow position
    // — laid out by construction (the page box has an exact rect) — and
    // land on the match itself on the frame below.
    if (frame instanceof HTMLElement) scrollByMargin(frame.getBoundingClientRect());
    scheduleOverlayRedraw();
    if (paginated) scrollCurrentNextFrame();
    return;
  }
  scrollByMargin(rect);
}

/** The following frame's pass over the same match: the page scrolled in
 *  above has laid out its contents by now, so the real rectangle exists and
 *  the landing on the match completes (FR-012: next/previous still lands ON
 *  the match with the indication on it, in any mode). One frame only — a
 *  still-missing rectangle falls back to the overlay redraw, never loops. */
function scrollCurrentNextFrame(): void {
  requestAnimationFrame(() => {
    const position = findState.current;
    if (position === null || !findState.open) return;
    const match = findState.matches[position];
    const rect = rangeOf(match).getClientRects().item(0);
    if (rect === null) {
      scheduleOverlayRedraw();
      return;
    }
    scrollByMargin(rect);
    drawOverlay();
  });
}

function scrollByMargin(rect: DOMRect): void {
  const margin = 96; // the sticky chrome strip plus breathing room
  let offset = 0;
  if (rect.top < margin) offset = rect.top - margin;
  else if (rect.bottom > window.innerHeight - margin) {
    offset = rect.bottom - (window.innerHeight - margin);
  }
  if (offset !== 0) window.scrollBy(0, offset);
}

/** W7 step 1: the find bar opens on the platform-standard chord and the
 *  query input takes focus. This document-level handler owns the view-local
 *  chords — find (W7), zoom (W14, on the same handler by C5's mounting rule),
 *  print (W16) — and consumes ONLY those: Ctrl/Cmd+C and the context-menu
 *  Copy stay the engine's native selection copy (FR-013(i) / W8 step 1:
 *  never intercepted), and the bridge's chords (F5/Ctrl+R, F11) live on
 *  their own window listener. */
function onDocumentKeyDown(event: KeyboardEvent): void {
  // W14 step 1 — the browser-typical zoom chords (O18), on the SAME handler
  // find rides (design C5's mounting rule): Ctrl/Cmd + `+` (the shifted key)
  // or `=` (the unshifted one — browsers accept both), Ctrl/Cmd + `-`,
  // Ctrl/Cmd + `0`. Matched as "ctrl-or-meta with `key` in the set", so no
  // keydown can satisfy both this arm and find's below (find demands `f`),
  // and none collides with the bridge's F11 (both modifiers on macOS) or its
  // F5/Ctrl+R (no modifier). No menu accelerator is involved anywhere in
  // this route (T-023: accelerators do not dispatch under page focus — so
  // the chord stays the keyboard route beside DS-022's View-menu zoom
  // entries, whose labels carry this chord as text).
  if ((event.ctrlKey || event.metaKey) && ZOOM_KEYS.has(event.key)) {
    event.preventDefault();
    if (event.key === "0") resetZoom();
    else if (event.key === "-") stepZoom(-1);
    else stepZoom(1);
    return;
  }

  // W16 step 1 — the print chord (FR-020's zero-crossing route, the option
  // O18's chord directive makes required): Ctrl/Cmd + P ⇒ preventDefault() ⇒
  // the page's own `window.print()` — no crossing, no capability, no message
  // (File→Print is its shell-side sibling, W16 step 2). Exactly ONE modifier
  // held, like find's below: the zoom set carries no `p`, so this arm can
  // never match it or either bridge chord (F5 / Ctrl+R).
  //
  // Outcome logging, the same convention bridge's fullscreen arm follows
  // (success `console.log`, failure `console.error`): T-030 added this arm
  // with a bare `window.print()`, so a throwing or missing print entry
  // escaped the listener unlogged and a fired chord left no trace — the
  // chord then looked identical to one that never matched, which is how
  // T-033's owner report came in. The log states the ARM FIRING (it is
  // written before the call, which can block until the dialog closes); the
  // dialog itself stays the owner-run observable (W16's owner-run leg).
  const printChord =
    (event.ctrlKey !== event.metaKey) &&
    !event.shiftKey &&
    !event.altKey &&
    event.key.toLowerCase() === "p";
  if (printChord) {
    event.preventDefault();
    console.log("render-surface: print chord matched - invoking window.print()");
    try {
      window.print();
    } catch (error) {
      console.error("render-surface: window.print() threw:", error);
    }
    return;
  }

  // W7 step 1's exclusivity, BOTH ways: exactly ONE modifier held —
  // (ctrlKey XOR metaKey) and no shift/alt — so this handler never opens the
  // bar on W10's fullscreen chord (Ctrl+Cmd+F holds both modifiers), just as
  // the bridge's chord never matches this one (W10: F11 = none, macOS = both).
  const findChord =
    (event.ctrlKey !== event.metaKey) &&
    !event.shiftKey &&
    !event.altKey &&
    event.key.toLowerCase() === "f";
  if (!findChord) return;
  event.preventDefault();
  openFind();
}

function openFind(): void {
  const chrome = findChrome;
  if (chrome === null) return;
  findState.open = true;
  chrome.bar.hidden = false;
  currentFindIndex(); // mandate 1: the first invocation pays the walk
  recomputeMatches();
  chrome.query.focus();
}

function closeFind(): void {
  const chrome = findChrome;
  if (chrome === null) return;
  findState.open = false;
  chrome.bar.hidden = true;
  chrome.overlay.replaceChildren();
}

/** The query box: every keystroke re-derives the matches (W7 step 3). */
function onQueryInput(): void {
  const chrome = findChrome;
  if (chrome === null) return;
  findState.query = chrome.query.value;
  recomputeMatches();
}

/** Enter → next, Shift+Enter → previous, Esc → close (W7 step 5's four
 *  elements on their standard bindings). */
function onQueryKeyDown(event: KeyboardEvent): void {
  if (event.key === "Enter") {
    event.preventDefault();
    moveCurrent(event.shiftKey ? -1 : 1);
    return;
  }
  if (event.key === "Escape") {
    event.preventDefault();
    closeFind();
  }
}

/** Redraw the overlay once per frame (the dedupe flag makes every trigger —
 *  scroll, a pagination pass, find's in-between frame — share ONE draw). */
function scheduleOverlayRedraw(): void {
  if (overlayRedrawScheduled) return;
  overlayRedrawScheduled = true;
  window.requestAnimationFrame(() => {
    overlayRedrawScheduled = false;
    drawOverlay();
  });
}

/** Scrolling can reveal matches whose rectangles did not exist at the last
 *  draw (`content-visibility` lays out on demand) — redraw once per frame,
 *  and only while there is an indication to keep correct. */
function onScrollRedraw(): void {
  if (!findState.open || findState.matches.length === 0) return;
  scheduleOverlayRedraw();
}

// ---------------------------------------------------------------------------
// W8 — copy (FR-013): the per-block affordances, payload assembly and the
// single `mv:write-clipboard` emission. Selection copy (i) runs nowhere in
// this file — the engine owns it.
// ---------------------------------------------------------------------------

/** W8 step 2: one control per resolved block — a corner button on the
 *  diagram figure and on a display-math block, an adjacent chip on an inline
 *  `$…$` run (DS-010's placement). Hover-revealed, focus-persistent and
 *  keyboard-operable by construction: it is a plain `button`. */
function attachCopyControl(slot: HTMLElement, kind: BlockKind): void {
  const control = document.createElement("button");
  control.type = "button";
  control.className = kind === "math_inline" ? "mv-copy mv-copy-chip" : "mv-copy mv-copy-corner";
  control.dataset.mvCopy = kind === "mermaid" ? "diagram" : "math";
  control.textContent = COPY_LABEL;
  control.setAttribute("aria-label", COPY_ARIA[kind === "mermaid" ? "diagram" : "math"]);
  slot.appendChild(control);
}

/** W8 step 3 → step 4: assemble the payload from the presented DOM and
 *  dispatch it. The bridge forwards it unchanged as
 *  `WebviewToShell.WriteClipboard` — this module imports nothing but the
 *  mirror (D4), and the plugin's JS package is never imported anywhere
 *  (D4/D5, DS-009). */
async function copyFrom(control: HTMLElement): Promise<void> {
  const slot = control.closest<HTMLElement>("[data-mv-source]");
  if (slot === null) return; // its block is gone: no payload, no message

  if (slot.dataset.mvKind === "mermaid") {
    // FR-013(ii): the *rendered* diagram as image data. The source attribute
    // is never read here, so mermaid source cannot reach the clipboard.
    const svg = slot.querySelector("svg");
    if (svg === null) return;
    const bytes = await rasterize(svg);
    if (bytes === null) return; // no event, no message, no crash (W8's null leg)
    dispatchWriteClipboard({ image_png: Array.from(bytes) });
    return;
  }

  // FR-013(iii): the formula's markup exactly as written, `$…$` / `$$…$$`
  // delimiters included — one getAttribute, no rendering round-trip.
  const markup = slot.getAttribute("data-mv-source");
  if (markup === null) return;
  dispatchWriteClipboard({ text: markup });
}

/** W8 step 3, diagram half: the block's resolved mermaid SVG → PNG bytes,
 *  engine built-ins only (no npm dependency enters either tree — C-005's JS
 *  side gains nothing). `null` on any failure, contained at the control. */
async function rasterize(svg: SVGSVGElement): Promise<Uint8Array | null> {
  try {
    const size = naturalSize(svg);
    if (size === null) return null;

    // The clone states the natural size explicitly: an SVG sized in
    // percentages has no intrinsic pixel size for `Image` to decode at.
    const clone = svg.cloneNode(true) as SVGSVGElement;
    clone.setAttribute("width", String(size.width));
    clone.setAttribute("height", String(size.height));

    const image = new Image();
    image.src =
      "data:image/svg+xml;charset=utf-8," +
      encodeURIComponent(new XMLSerializer().serializeToString(clone));
    await image.decode();

    const canvas = document.createElement("canvas");
    canvas.width = size.width;
    canvas.height = size.height;
    const context = canvas.getContext("2d");
    if (context === null) return null;
    context.drawImage(image, 0, 0, size.width, size.height);

    const blob = await new Promise<Blob | null>((resolve) => {
      canvas.toBlob(resolve, "image/png");
    });
    if (blob === null) return null;
    return new Uint8Array(await blob.arrayBuffer());
  } catch {
    return null;
  }
}

/** The diagram's natural pixel size: its own viewBox when it has one,
 *  otherwise the rendered box — never an upscale (C4's payload-size stance,
 *  DS-009's `toBlob('image/png')` at natural size). */
function naturalSize(svg: SVGSVGElement): { width: number; height: number } | null {
  const viewBox = svg.viewBox.baseVal;
  if (viewBox.width > 0 && viewBox.height > 0) {
    return { width: Math.round(viewBox.width), height: Math.round(viewBox.height) };
  }
  const rect = svg.getBoundingClientRect();
  const width = Math.round(rect.width);
  const height = Math.round(rect.height);
  return width > 0 && height > 0 ? { width, height } : null;
}

/** The DS-007 pattern a second time: a DOM hop is not a module edge, so the
 *  bridge can forward `mv:write-clipboard` while this module stays free of
 *  every Tauri import (D4). */
function dispatchWriteClipboard(detail: ClipboardWrite): void {
  document.dispatchEvent(new CustomEvent<ClipboardWrite>("mv:write-clipboard", { detail }));
}

// ---------------------------------------------------------------------------
// W14 — zoom (FR-018 / DS-017): the CSS `zoom` property on `#mv-document`
// only, so the content scales while the chrome (`#mv-chrome`, the find bar)
// and the native menu keep their own size (FR-018's scope sentence).
// Chosen over the two rejected candidates for the reasons design records:
// `transform: scale` — layout does not reflow, so scroll extents and the
// find overlay's document coordinates desynchronize from the scaled paint
// and print paginates the unscaled layout; root font-size scaling — mermaid
// SVGs carry fixed pixel geometry, so diagrams would not scale. `zoom` is
// layout-affecting (scroll extent, find rects and print stay consistent) and
// scales replaced SVG content with the box — W8's copy control rides along,
// no re-run (DS-017's zoom × mermaid compose).
// ---------------------------------------------------------------------------

/** W14 step 3's figures (FR-018 delegates them to design): 50 %–300 % in
 *  10 % steps, held at both bounds, reset exactly to 100 %. Integer percents
 *  keep every step exact — `zoomPercent / 100` yields the clean decimal the
 *  property takes, and at reset it is literally `zoom: 1`, not a value that
 *  merely rounds to it. */
const ZOOM_MIN_PERCENT = 50;
const ZOOM_MAX_PERCENT = 300;
const ZOOM_STEP_PERCENT = 10;
const ZOOM_RESET_PERCENT = 100;

/** W14 step 1's key set (O18's browser-typical class): the shifted `+` and
 *  the unshifted `=` both zoom in, `-` zooms out, `0` resets. */
const ZOOM_KEYS = new Set(["+", "=", "-", "0"]);

/** W14 step 4 / DS-020's ownership row: the ONE key this page stores — the
 *  webview's own `localStorage` key `zoom`. The scale itself never leaves the
 *  page: the View menu's entries (since O25) reach here through DS-022's
 *  one-shot STEP in `view.zoom`, and a shell-side copy of the SCALE would
 *  still cost a webview→shell report beyond the closed set "for no reader"
 *  (DS-020's zoom row) — so restore and write both live here, and nothing
 *  else about zoom is kept anywhere (FR-025's three-value fence: this key,
 *  plus the shell record's two keys, and nothing persists beyond them). */
const ZOOM_STORAGE_KEY = "zoom";

/** The current zoom — one frontend module number over one style property.
 *  W14 step 4 (the O21 owner word; the step's original "session-only …
 *  every launch starts at 100 %" is superseded): the value is RESTORED from
 *  `localStorage` at module load, before any content can exist (DS-020
 *  startup step 5: "content can only ever arrive via a `render`, so every
 *  observable paint carries the stored zoom"), and written back on every
 *  applied step. Empty/absent ⇒ 100 % (FR-025's default); the restore
 *  function below decides what counts as malformed. */
let zoomPercent = ZOOM_RESET_PERCENT;

/** W14 step 3: one step toward the bound. A step PAST the bound holds the
 *  current scale — no error, no wrap, no growth (FR-018's clamp floor). An
 *  applied step writes the key in the same motion (W14 step 4). */
function stepZoom(direction: number): void {
  const next = Math.min(
    ZOOM_MAX_PERCENT,
    Math.max(ZOOM_MIN_PERCENT, zoomPercent + direction * ZOOM_STEP_PERCENT),
  );
  if (next === zoomPercent) return; // already at the bound: the scale holds
  zoomPercent = next;
  applyZoom();
  persistZoom();
}

/** W14 step 3: Ctrl/Cmd+0 restores `zoom: 1` exactly — the same computed
 *  scale and layout as before the first step (the property at its default
 *  is not "close to" default, it *is* default). The reset is an applied step
 *  too, so it persists like any other (W14 step 4). */
function resetZoom(): void {
  zoomPercent = ZOOM_RESET_PERCENT;
  applyZoom();
  persistZoom();
}

/** DS-022's one-shot `view.zoom` step — the menu zoom entry's relay into
 *  exactly the functions the chords run: `in` ⇒ `stepZoom(+1)`, `out` ⇒
 *  `stepZoom(-1)`, `reset` ⇒ `resetZoom()`, so FR-018's oracle ("the same
 *  measured step the chord produces", "the clamp holds on the menu route
 *  too") holds by construction — one implementation, two triggers. The step
 *  persists inside those functions (one zoom value whatever sets it,
 *  FR-025), and `absent` — every state delivery and every document render,
 *  the field's `skip_serializing_if` — is a no-op: a stale step can never be
 *  replayed by a re-render (DS-022's invariant (i)). */
function applyViewZoom(step: ZoomCommand | undefined): void {
  if (step === undefined) return;
  if (step === "reset") resetZoom();
  else stepZoom(step === "in" ? 1 : -1);
}

/** W14 step 2: the property goes on the content root only — one inline style
 *  over module state; no capability (the shell pushes the menu's STEP in
 *  `view.zoom` — DS-022 — but still never learns the scale itself: the page
 *  owns it in `localStorage`). Persistence is [`persistZoom`]'s key write, not
 *  this line (W14 step 4). */
function applyZoom(): void {
  const root = document.getElementById(ROOT_ID);
  if (root === null) {
    console.error(`render-surface: #${ROOT_ID} missing from the document`);
    return;
  }
  // DS-025: a zoom step invalidates the pass WITH W15 step 4's anchor
  // applied — recorded here, BEFORE the scale lands, so the pass restores
  // the reader's place across the scale change and the re-split together
  // (infinite keeps no pass: the anchor is simply not consumed).
  const anchor = anchorRecord(root);
  root.style.zoom = String(zoomPercent / 100);
  // DS-017's zoom × find compose: the overlay's rects are drawn from live
  // nodes this same property just rescaled — redraw so the highlight boxes
  // keep sharing the scaled visual space. No index rebuild: the index holds
  // node references, which zoom cannot invalidate (DS-011's invariant).
  if (findState.open) drawOverlay();
  // DS-017 × DS-025 (zoom × pagination): the split is MEASURED in the
  // active zoom's geometry, so every zoom step re-derives the breaks at the
  // scaled geometry — content never crosses a page end at any zoom.
  invalidate("zoom", anchor);
}

/** W14 step 4, restore half — called once at module load (DS-020 startup
 *  step 5): the stored scale becomes the module's value BEFORE any content
 *  exists, so the first paint that shows content shows it at the stored
 *  zoom. Design's rows decide every outcome: a launch with "an empty or
 *  absent key starts at 100 %" (FR-025's default); "`localStorage`
 *  unavailable ⇒ default scale + log" (DS-020's Failures row). A key holding
 *  anything this app did not write (off the vocabulary — non-numeric,
 *  outside 50–300 %, off the 10 % step grid) is the analogue of design's
 *  "malformed record ⇒ launch defaults with one log line" (W17 step 1): the
 *  default with one log line, never a partial or clamped guess, so
 *  `zoomPercent`'s step invariant cannot be broken from outside. */
function restoreZoom(): number {
  let stored: string | null;
  try {
    stored = window.localStorage.getItem(ZOOM_STORAGE_KEY);
  } catch (error) {
    console.log("render-surface: zoom not restored (localStorage unavailable):", error);
    return ZOOM_RESET_PERCENT;
  }
  if (stored === null) return ZOOM_RESET_PERCENT; // absent: FR-025's default
  const percent = Number(stored);
  const writtenByUs =
    Number.isInteger(percent) &&
    percent >= ZOOM_MIN_PERCENT &&
    percent <= ZOOM_MAX_PERCENT &&
    percent % ZOOM_STEP_PERCENT === 0;
  if (!writtenByUs) {
    console.log(
      `render-surface: stored zoom ${JSON.stringify(stored)} is not a value this app wrote - using the default scale`,
    );
    return ZOOM_RESET_PERCENT;
  }
  return percent;
}

/** W14 step 4, write half — the key takes the applied scale in the SAME
 *  frontend step that applies it (W17 step 4: "every clamped step writes
 *  `localStorage`'s `zoom` key"). A failed write is fail-soft per design's
 *  failure row: the scale still applied this session, the log line records
 *  it, and the next launch falls back to whatever was last written. */
function persistZoom(): void {
  try {
    window.localStorage.setItem(ZOOM_STORAGE_KEY, String(zoomPercent));
  } catch (error) {
    console.log("render-surface: zoom not stored (localStorage unavailable):", error);
  }
}

// ---------------------------------------------------------------------------
// W15 — layout modes (FR-019 / DS-016, as O29/O30 re-frames them — DS-025):
// `data-layout` on the document container plus the A4 CSS in index.html. The
// presented DOM is still the SAME single copy in every mode; what O29
// releases for the A4 modes is the wrapper prohibition and DOM mutation —
// the pagination pass beside this module moves the blocks into runtime
// `.mv-page` sheet boxes (A4 only; infinite gets no pass, no container and
// no width), and the one-DOM-copy guarantee it does NOT release stands:
// the pass moves, never copies. Since FR-024 / DS-020 the mode VALUE arrives
// with every message (`view.layout`, stamped by the shell on document
// renders and on the View menu's view-only click alike): this surface keeps
// no layout store and no layout control (the native View menu is the
// selector of record — W12 step 3b; the header's `#mv-layout` button retired
// with it, AC-029's markup pin).
// ---------------------------------------------------------------------------

/**
 * W15 step 2/4 + C5's "applies `view` first": set `data-layout` to the mode's
 * WIRE STRING verbatim (`a4_portrait` / `a4_landscape`) or clear the
 * attribute (infinite ⇒ the attribute ABSENT = the default) — DS-023 (a)'s
 * one vocabulary end to end, so no mapping table exists to drift; keeping the
 * reader's place **when the DOM is kept** — that is the view-only form
 * (`payload: None`: one record, one flip, one re-scroll); a document render
 * swaps the DOM right after, so nothing is restored there. The zoom property
 * is never touched, and the mode is never read by `applyZoom`: DS-017's zoom
 * × mode compose is orthogonal state (mode frames, zoom scales — neither
 * resets the other). The mode the surface already SHOWS is compared, not
 * re-applied: no attribute write, no anchor re-scroll (the invariant that
 * keeps DS-022's zoom delivery from moving anything but the scale).
 *
 * Since O29/O30 (DS-025's step 7), a flip also crosses the page model: the
 * A4 arm installs the mode-scoped `@page` print rule and schedules the
 * re-split (the pass re-records its anchor and restores through
 * block → page), while the infinite arm removes the rule and FLATTENS the
 * sheets first — `unpaginate`, then the very same anchor restore, so the
 * round trip lands on the same content node-for-node.
 *
 * T-063's body mirror rides this same flip: `data-mv-a4` on <body> marks
 * "an A4 mode is active" for index.html's desk-backdrop rule — set and
 * deleted in the SAME motion as `data-layout` (same record, same flip, no
 * new message, no shell change; an attribute selector holds at every Q-001
 * webview floor where `:has()` does not — see the rule's comment).
 */
function applyLayout(root: HTMLElement, mode: LayoutMode, keepDom: boolean): void {
  const next = mode === "infinite" ? undefined : mode;
  if (root.dataset.layout === next) return; // unchanged: nothing to flip
  const anchor = keepDom ? anchorRecord(root) : null;
  if (next === undefined) {
    delete root.dataset.layout;
    delete document.body.dataset.mvA4; // T-063: infinite carries no desk
  } else {
    root.dataset.layout = next;
    document.body.dataset.mvA4 = next; // T-063: the A4 desk backdrop state
  }
  if (next === undefined) {
    // Infinite: no injection and no boxes — its print path and its rendered
    // output are byte-unchanged (the anti-creep edge, literally).
    removePrintPageRule();
    unpaginate(root);
  } else {
    installPrintPageRule(next); // A4 only — the dialog preselects A4 (AC-034)
    invalidate("mode"); // coalesced, post-frame: the pass re-splits sheets
  }
  if (keepDom) anchorRestore(anchor);
}

// ---------------------------------------------------------------------------
// Mounting (design C5): the module registers its handlers at load — the
// entry script's import of `present` is what loads this module, so the
// chrome and the launch-default skin derivation exist before any document
// does (W1 step 4), and `present` stays this module's only export (D5's edge).
// ---------------------------------------------------------------------------

function mountFindChrome(): void {
  const bar = document.getElementById("mv-find");
  const query = document.getElementById("mv-find-query");
  const count = document.getElementById("mv-find-count");
  const overlay = document.getElementById("mv-find-overlay");
  if (
    !(bar instanceof HTMLElement) ||
    !(query instanceof HTMLInputElement) ||
    !(count instanceof HTMLElement) ||
    !(overlay instanceof HTMLElement)
  ) {
    // Shipped-mismatched markup: logged where it happens, find stays unwired
    // and every other affordance keeps working.
    console.error("render-surface: find chrome missing from index.html — find unwired");
    return;
  }
  findChrome = { bar, query, count, overlay };
  query.addEventListener("input", onQueryInput);
  query.addEventListener("keydown", onQueryKeyDown);
}

/** One delegated click handler for every control (design C5's mounting rule):
 *  the find bar's buttons and the per-block copy controls — the last are
 *  dynamic, so delegation is the only shape that sees them. The skin and the
 *  layout have no control here since FR-017 / FR-024: both selections live in
 *  the native View menu (W12), and this surface only derives `data-skin` from
 *  the media query (W9) and applies the incoming `view` — its `layout`
 *  (W15/DS-020) and, since O23–O25, its one-shot `zoom` step (DS-022). */
function onDocumentClick(event: MouseEvent): void {
  const target = event.target;
  if (!(target instanceof Element)) return;

  const findControl = target.closest<HTMLElement>("[data-mv-find]");
  if (findControl !== null) {
    if (findControl.dataset.mvFind === "prev") moveCurrent(-1);
    else if (findControl.dataset.mvFind === "next") moveCurrent(1);
    else if (findControl.dataset.mvFind === "close") closeFind();
    return;
  }

  const copyControl = target.closest<HTMLElement>("[data-mv-copy]");
  if (copyControl !== null) void copyFrom(copyControl);
}

mountFindChrome();
// DS-025's find integration, pushed into the paginator (it imports nothing,
// so this module wires its half here): every COMPLETED pass either drops the
// find state — the text-split case, W7 step 6 exactly as `present()` does it
// (O(1), the next invocation rebuilds) — or, ordinary, redraws the overlay
// against the moved content's NEW rectangles on the next frame
// (`PaginatorState.epoch`'s discipline: a stale indication cannot outlive a
// reflow).
setPaginationHooks({
  onPass: (result) => {
    if (result.textSplit) {
      invalidateFind();
      return;
    }
    if (findState.open) scheduleOverlayRedraw();
  },
});
// W14 step 4 (FR-025): the stored zoom restores at module load — content can
// only arrive via a `render`, so every observable paint carries the stored
// scale (DS-020 startup step 5); empty/absent ⇒ 100 % (FR-025's default),
// and restoreZoom logs its own defaulting outcomes (the design failure row:
// `localStorage` unavailable ⇒ default scale + log).
zoomPercent = restoreZoom();
applyZoom();
document.addEventListener("keydown", onDocumentKeyDown);
document.addEventListener("click", onDocumentClick);
window.addEventListener("scroll", onScrollRedraw, { passive: true });
// W9 step 2's ordering rule — **ATTACH, THEN DERIVE**: the invariant
// DS-020's first-paint proof turns on, quoted: "the ordering rule DS-020's
// first-paint proof turns on requires attach, then derive (a pin landing
// before the attach is read by the derivation; a pin landing after it fires
// the listener — no interleaving leaves an unpinned paint)". BEFORE this
// ticket the module derived FIRST — `applySkin(deriveSkin())` sat above the
// three listeners with this attach seven lines below — and the derive now
// runs LAST, immediately after the attach. The listener itself is unchanged
// (O8's shipped `prefers-color-scheme` listener, re-deriving `data-skin`
// unconditionally since DS-012's amendment: the explicit shell pin arrives
// as this same query, W12 step 4, and an unpinned window follows the OS live).
darkScheme.addEventListener("change", onSystemColorSchemeChange);
// W9 step 1 (FR-025 rewrite): the shell has already applied the stored skin
// pin via `set_theme` (W17 step 2 — before any frame could paint; it is a
// property, not a replayed event, so this FIRST evaluation reads it), and
// with an empty/absent record nothing is pinned and `tauri.conf.json` still
// carries no `theme` key [measured], so launch reads the OS preference —
// restored when remembered, system when not. The surface itself reads and
// writes no storage for the skin (its input stays the media query alone).
applySkin(deriveSkin());

// The launch default: an explicit, rendering-only mermaid initialization —
// no auto-run of any document class (our placeholders are data-attribute
// driven), defaults otherwise (W1 step 4: chrome and defaults exist before
// any document does).
window.mermaid?.initialize({ startOnLoad: false });
