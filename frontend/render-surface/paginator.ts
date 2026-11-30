// paginator — DS-025's custom in-page splitter: the post-present, A4-only
// pagination pass over the moved DOM (C5-internal; the module beside this
// one drives it). FR-019's rewrite demands TRUE pagination — a page's
// rendered content ENDS at the sheet's bottom edge and resumes at the top of
// the next sheet — and FR-020's print-match clause makes the SAME page model
// feed screen and print: the `.mv-page` boxes drawn on screen are the boxes
// that print (the mode-scoped `@page` rule below preselects A4 on paper).
//
// The shape, exactly as design states it (DS-025):
//   * PLACEMENT — scheduled by render-surface AFTER present()'s swap and its
//     blocks-after phase, and after the first painted frame (paint-first:
//     the first frame never waits on the pass), A4-only: with no
//     `data-layout` attribute nothing is scheduled — no pass, no container
//     and no width exist in infinite (the anti-creep edge, literally).
//   * MOVE-ONLY — a pass RELOCATES nodes (`appendChild` / `insertBefore`)
//     and never copies them: exactly ONE copy of the content exists before,
//     during and after any pass (FR-019's one-DOM-copy invariant, made
//     checkable by the source pin that greps this file).
//   * ONE CONTAINER LAYER — `.mv-page` boxes are direct children of
//     `#mv-document`, never nested; a page exists only if it holds at least
//     one block (the empty-tail rule by construction); `state.pages` order
//     equals the original children order, so the flatten (`unpaginate`)
//     restores the continuous column node-for-node.
//   * MEASURE / BIN / MOVE — lift culling (`mv-measuring`), force ONE
//     layout, read every top-level block's rect in READ-ONLY slices that
//     yield to the event loop between batches (one forced reflow per slice,
//     never reflow-per-block — the MEM-001 responsiveness profile), walk the
//     measured records in document order into the current sheet's content
//     box, then move the blocks into freshly materialized pages. The
//     oversized rules live in the bin: an atomic block taller than a whole
//     sheet is uniformly scaled to fit (never clipped, never crossing); a
//     text-bearing one is split at the line boundary and its tail is MOVED
//     to the next page (a text node is split, never copied — the one
//     reference-destroying event, which drops find's index exactly as
//     `present()` does).
//   * COALESCED — `invalidate(reason)` collapses any burst (settle, mode,
//     zoom, present) into one trailing pass per burst; an interrupted pass
//     is cancelled by the generation flag and degrades to a re-run — the
//     container's children are the source of truth, so a re-run can only
//     rebuild, never corrupt.
//
// This file carries NO imports (DOM only): the constants it shares with its
// neighbour are literals this module exports, and the mode vocabulary below
// is the A4 subset of render-surface's `LayoutMode` (narrowing at the call
// site keeps the two spellings compile-time-equal — one vocabulary, no
// mapping table to drift).

/** The document container's id (index.html's markup contract). render-surface
 *  declares the same literal for its own lookups; both are kept in step by
 *  the source-pin unit in state.rs (one pin, no drift). */
const ROOT_ID = "mv-document";

/** The page container's class — the runtime sheet box (never in the markup:
 *  AC-024's static leg keeps finding no wrapper, because these elements are
 *  created by the pass, only inside an A4 mode). */
export const PAGE_CLASS = "mv-page";

/** The transient culling lift — on for the measurement phase only, removed
 *  in the same pass (steady state = culling on at page granularity). */
const MEASURING_CLASS = "mv-measuring";

/** The injected, mode-scoped print rule's element id (install/remove below). */
const PRINT_RULE_ID = "mv-print-page-rule";

/** Blocks read per slice before yielding to the event loop — a batching
 *  constant of the MEM-001 slice profile, NOT a timing envelope: no
 *  performance number is claimed anywhere in this file (requirements' own
 *  rule: the pass gets no time budget of its own). */
const MEASURE_SLICE_BLOCKS = 256;

/** The A4 mode vocabulary (the `data-layout` values that paginate; the
 *  attribute being absent — infinite — means no pass at all). */
export type PaginationMode = "a4_portrait" | "a4_landscape";

/** Why a pass was invalidated — DS-025's four reasons, verbatim. */
export type InvalidateReason = "present" | "settle" | "mode" | "zoom";

/** W15 step 4's anchor: the topmost visible block and its pixel offset,
 *  recorded in DOCUMENT space (`rect.top + window.scrollY` — both ends,
 *  record and restore) so a scroll landing during the pass (MEM-001 allows
 *  scrolling) never enters the delta — transient, live only across the
 *  re-scroll. */
export interface LayoutAnchor {
  block: Element;
  top: number;
}

/** What a completed pass reports to render-surface (the epoch/redraw and
 *  the W7 step 6 drop ride on this — the hooks are wired at module load). */
export interface PaginationResult {
  /** The sheets displayed — exactly the sheets the content needs. */
  pages: number;
  /** `PaginatorState.epoch`, bumped on every completed pass: the overlay
   *  redraws against the new rectangles on the next frame. */
  epoch: number;
  /** True when this pass split a text node (the one reference-destroying
   *  event): find's index drops exactly as `present()` does (W7 step 6). */
  textSplit: boolean;
}

/** The callbacks render-surface registers (find's epoch redraw + index
 *  drop) — this module imports nothing, so the surface pushes them in. */
export interface PaginationHooks {
  onPass: (result: PaginationResult) => void;
}

/** One measured top-level block: its rect (scaled by the active zoom) and
 *  its UNSCALED computed margin-top scaled into the same space — the bin
 *  works entirely in the zoomed geometry DS-025 measures in. */
interface Measured {
  element: HTMLElement;
  top: number;
  height: number;
  marginTop: number;
}

/** `PaginatorState` (design's shape): exists only while an A4 mode is
 *  active; holds no document text (MEM-001's single-copy rule) and nothing
 *  persisted (SW-007's family). Invariants: move-only, at most one
 *  container layer, a page exists only if it holds a block, `pages` order
 *  equals the original children order, `epoch` keeps FindState.epoch's
 *  discipline (a stale indication cannot outlive a reflow). */
const state = {
  mode: null as PaginationMode | null,
  pages: [] as HTMLElement[],
  blockPage: new Map<Element, HTMLElement>(),
  epoch: 0,
  /** Coalescing flag: one trailing pass per settle burst. */
  scheduled: false,
  /** Bumped by every invalidation and by the flatten; a pass compares its
   *  captured value at every slice boundary and aborts when it differs. */
  generation: 0,
  /** Blocks this module scaled to fit their sheet — un-scaled again before
   *  the next measurement and on the flatten to infinite, so the scale is
   *  never re-applied twice and never leaks into the default view. */
  scaled: new Set<HTMLElement>(),
};

let hooks: PaginationHooks | null = null;

/** Why the pending pass was requested (the pass logs it where it runs). */
let pendingReason: InvalidateReason | null = null;

/** A caller-recorded anchor (render-surface records BEFORE a zoom step
 *  lands), consumed by the next pass so the reader's place survives the
 *  scale change + re-split together (W15 step 4 applied to the pass). */
let pendingAnchor: LayoutAnchor | null = null;

/** render-surface pushes its find integration here at module load. */
export function setPaginationHooks(next: PaginationHooks): void {
  hooks = next;
}

// ---------------------------------------------------------------------------
// The mode-scoped `@page` print rule (DS-025's same-model route): injected
// WHEN — and only when — an A4 mode is active, so the print dialog
// preselects A4 and no user-agent margin can push a 297 mm box onto a second
// sheet. Infinite gets no injection and has no boxes: its print path is
// byte-unchanged (the anti-creep edge, literally).
// ---------------------------------------------------------------------------

export function installPrintPageRule(mode: PaginationMode): void {
  removePrintPageRule(); // never two rules: the active mode owns the sheet
  const orientation = mode === "a4_portrait" ? "portrait" : "landscape";
  const rule = document.createElement("style");
  rule.id = PRINT_RULE_ID;
  rule.textContent = `@media print { @page { size: A4 ${orientation}; margin: 0; } }`;
  document.head.appendChild(rule);
}

export function removePrintPageRule(): void {
  const rule = document.getElementById(PRINT_RULE_ID);
  if (rule !== null) rule.remove();
}

// ---------------------------------------------------------------------------
// W15 step 4, extended by DS-025: the anchor records a top-level CONTENT
// block (descending into a page container when the view is already
// paginated), and the restore walks block -> blockPage -> page into view
// FIRST (the fixed-size page box has an exact rect even while culled, and
// scrolling it in un-culls its contents), THEN applies the offset inside it.
// Flat (infinite / pre-pass) restores synchronously exactly as before.
// The stored offset is DOCUMENT space (`rect.top + window.scrollY`) on BOTH
// ends: record and restore are separated by the pass's slice yields, and
// MEM-001 promises the window can be scrolled during a big pass — a
// viewport delta would fold that scroll in and revert it (T-054 review's
// follow-up (3)). Viewport reads remain only where the question IS
// viewport-shaped and consumed in the same task: the intersection tests
// below and `scrollPageIntoView`'s bring-into-view step.
// ---------------------------------------------------------------------------

export function anchorRecord(root: HTMLElement): LayoutAnchor | null {
  for (const child of Array.from(root.children)) {
    if (child instanceof HTMLElement && child.classList.contains(PAGE_CLASS)) {
      // The page's rect is exact even when its contents are culled — only a
      // page that intersects the viewport is descended into, because that is
      // when content-visibility lays its children out for the rect read.
      const pageRect = child.getBoundingClientRect();
      if (pageRect.bottom <= 0 || pageRect.top >= window.innerHeight) continue;
      for (const block of Array.from(child.children)) {
        const rect = block.getBoundingClientRect();
        if (rect.bottom > 0) return { block, top: rect.top + window.scrollY };
      }
    } else {
      const rect = child.getBoundingClientRect();
      if (rect.bottom > 0) return { block: child, top: rect.top + window.scrollY };
    }
  }
  return null; // empty state: there is no content region to keep
}

/** Scroll a page box into view (the sticky chrome strip clears it) — used by
 *  the anchor restore and by find's page-first step. It no-ops when the page
 *  already intersects the viewport (its contents are laid out there). */
export function scrollPageIntoView(page: HTMLElement): void {
  const rect = page.getBoundingClientRect();
  if (rect.bottom > 0 && rect.top < window.innerHeight) return;
  window.scrollBy(0, rect.top - 96); // the sticky chrome + breathing room
}

export function anchorRestore(anchor: LayoutAnchor | null): void {
  if (anchor === null || !anchor.block.isConnected) return;
  const applyDelta = (): void => {
    if (!anchor.block.isConnected) return;
    // DOCUMENT space, as at the record end: the delta is the block's
    // document displacement caused by the pass — a scroll the user makes
    // DURING the pass cancels out of both reads (rect.top shifts by it,
    // window.scrollY carries it), so it is never folded in: no layout
    // shift ⇒ delta 0 ⇒ their scroll stands (MEM-001's "scrolled normally"
    // clause; T-054 review's follow-up (3)).
    const rect = anchor.block.getBoundingClientRect();
    const delta = rect.top + window.scrollY - anchor.top;
    if (delta !== 0) window.scrollBy(0, delta);
  };
  const mapped = state.blockPage.get(anchor.block);
  const page =
    mapped !== undefined && mapped.isConnected
      ? mapped
      : anchor.block.closest<HTMLElement>(`.${PAGE_CLASS}`);
  if (page !== null) {
    // Page first (exact rect even culled — the un-cull happens on the
    // scroll), then the offset inside it on the following frame, when the
    // block's own rectangle is real.
    scrollPageIntoView(page);
    requestAnimationFrame(applyDelta);
  } else {
    applyDelta(); // flat: today's synchronous restore, unchanged
  }
}

// ---------------------------------------------------------------------------
// Invalidation: the coalesced pass driver (DS-025's workflow, steps 2–7).
// ---------------------------------------------------------------------------

/** Schedule a pass — double frame, so the pass starts AFTER the frame that
 *  is about to paint (paint-first, literally: frame N's rAF callback runs
 *  before frame N paints, frame N+1's runs after it). The scheduled flag is
 *  the coalescing rule: any number of invalidations while it stands produce
 *  ONE pass. */
function schedulePass(): void {
  if (state.scheduled) return;
  state.scheduled = true;
  requestAnimationFrame(() => {
    requestAnimationFrame(() => {
      void runPass();
    });
  });
}

/** Reason ∈ {present, settle, mode, zoom}: coalesced — one trailing pass
 *  per burst. With no `data-layout` nothing is scheduled (infinite gets no
 *  pass, no container, no width — anti-creep edge (b), literally). The
 *  optional anchor is a caller-recorded position (the zoom arm records
 *  BEFORE its scale lands) the next pass restores through. */
export function invalidate(reason: InvalidateReason, anchor?: LayoutAnchor | null): void {
  const root = document.getElementById(ROOT_ID);
  if (root === null || root.dataset.layout === undefined) return;
  pendingReason = reason;
  if (anchor !== undefined) pendingAnchor = anchor;
  state.generation += 1;
  schedulePass();
}

/** Flatten pages back in document order (A4 -> infinite): the container's
 *  children become the blocks again, node-for-node — nothing lost,
 *  nothing duplicated (FR-019's round-trip sentence). Any in-flight pass
 *  aborts at its next slice boundary. */
export function unpaginate(root: HTMLElement): void {
  state.generation += 1;
  // The flatten ENDS the A4 session whose anchor was recorded: clear the
  // pending record too, so a pass scheduled across the flip (the double-rAF
  // window) can never restore through a pre-flip anchor — the stale-anchor
  // race T-054's review recorded as follow-up (2). applyLayout keeps its own
  // local anchor for the synchronous restore it does right after this call.
  pendingAnchor = null;
  for (const child of Array.from(root.children)) {
    if (child instanceof HTMLElement && child.classList.contains(PAGE_CLASS)) {
      while (child.firstChild !== null) root.insertBefore(child.firstChild, child);
      child.remove();
    }
  }
  clearScaled();
  state.mode = null;
  state.pages = [];
  state.blockPage.clear();
}

/** Run the pending pass. `null` = interrupted (the generation moved): the
 *  trailing pass rebuilds from the container's children. */
async function runPass(): Promise<PaginationResult | null> {
  const generation = state.generation;
  const reason = pendingReason ?? "present";
  const root = document.getElementById(ROOT_ID);
  if (root === null || root.dataset.layout === undefined) {
    // Guard path: nothing below reaches `paginate`, where the pending anchor
    // would be consumed — clear it here, or a LATER A4 pass would restore
    // through this stale-but-connected record (one wrong scroll jump;
    // T-054 review's follow-up (2)). This is the mode-flip-inside-the-
    // double-rAF-window race: invalidate("mode") carries no anchor argument,
    // so nothing else ever overwrites it.
    pendingAnchor = null;
    finishPass(generation);
    return null;
  }
  const layout = root.dataset.layout;
  const mode: PaginationMode | null =
    layout === "a4_portrait"
      ? "a4_portrait"
      : layout === "a4_landscape"
        ? "a4_landscape"
        : null;
  if (mode === null) {
    // Guard path 2, same disposition: a `data-layout` value outside the A4
    // vocabulary never paginates, so `paginate` never consumes the pending
    // anchor — clear it rather than strand it for a later pass.
    pendingAnchor = null;
    finishPass(generation); // not an A4 value: nothing paginates
    return null;
  }
  console.log(`render-surface: pagination pass (${reason})`);
  let result: PaginationResult | null = null;
  try {
    result = await paginate(root, mode, generation);
  } catch (error) {
    // Logged where it happens; the container's children are the source of
    // truth, so the next invalidation simply re-runs (never corruption).
    console.error("render-surface: pagination pass failed:", error);
  } finally {
    root.classList.remove(MEASURING_CLASS);
    finishPass(generation);
  }
  if (result !== null) hooks?.onPass(result);
  return result;
}

/** Clear the coalescing flag and schedule the burst's trailing pass when
 *  the generation moved while this pass ran (one trailing pass per burst). */
function finishPass(generation: number): void {
  state.scheduled = false;
  if (state.generation !== generation) schedulePass();
}

// ---------------------------------------------------------------------------
// The pass itself: MEASURE (read-only slices) -> BIN (pure arithmetic, with
// the two oversized rules as the only writes) -> MOVE (writes only).
// ---------------------------------------------------------------------------

async function paginate(
  container: HTMLElement,
  mode: PaginationMode,
  generation: number,
): Promise<PaginationResult | null> {
  // A caller's pre-zoom record wins (it saw the position before the scale
  // landed); it is consumed here whatever follows — this read-and-clear is
  // the ONLY consumption point, and every path that never reaches it clears
  // the record instead (unpaginate + runPass's two guard paths), so a stale
  // record can no longer outlive its window and shadow a fresh one.
  const callerAnchor = pendingAnchor;
  pendingAnchor = null;

  // The empty state shows its placeholder, not a sheet: no container is
  // created (DS-025's empty-document rule) and the pass no-ops.
  if (container.classList.contains("mv-empty")) {
    return { pages: 0, epoch: state.epoch, textSplit: false };
  }

  // Blocks scaled on an earlier pass go back to their natural size FIRST,
  // so this measurement re-derives the fit instead of stacking scales.
  clearScaled();
  const anchor = callerAnchor ?? anchorRecord(container);

  // ---- Gather the source of truth: the container's children, one layer
  // deep (page containers decompose into the blocks they hold).
  const blocks: HTMLElement[] = [];
  const oldPages: HTMLElement[] = [];
  for (const child of Array.from(container.children)) {
    if (child instanceof HTMLElement && child.classList.contains(PAGE_CLASS)) {
      oldPages.push(child);
      for (const block of Array.from(child.children)) {
        if (block instanceof HTMLElement) blocks.push(block);
      }
    } else if (child instanceof HTMLElement) {
      blocks.push(child);
    }
  }
  if (blocks.length === 0) {
    for (const page of oldPages) page.remove();
    return { pages: 0, epoch: state.epoch, textSplit: false };
  }

  // ---- Stage: ONE container with the final sheet geometry receives the
  // whole sequence. Measuring inside it means the measured widths ARE the
  // paged widths, so every height stays valid when the blocks later move to
  // their own sheets (no reflow-per-block anywhere in the ordinary path).
  const staging = createPage();
  container.appendChild(staging);
  for (const block of blocks) staging.appendChild(block); // MOVE — one copy
  for (const page of oldPages) page.remove(); // now empty (children moved)

  // ---- MEASURE: lift culling for the pass, force ONE layout, then read
  // the rects in read-only slices (yielding between batches: MEM-001's
  // responsiveness profile — during a big pass the window can be scrolled
  // and closed normally).
  container.classList.add(MEASURING_CLASS);
  const probe = document.createElement("div");
  probe.style.height = "100%"; // the page's CONTENT box height, in the
  // active zoom's scaled geometry — sheet size, padding and zoom in one read
  staging.appendChild(probe);
  staging.getBoundingClientRect(); // the single forced layout of this phase
  const available = probe.getBoundingClientRect().height;
  probe.remove();
  if (!(available > 0)) {
    console.error("render-surface: pagination measured no sheet content height");
    return null;
  }
  const zoom = zoomFactor(container);

  const measured: Measured[] = [];
  for (let start = 0; start < blocks.length; start += MEASURE_SLICE_BLOCKS) {
    if (state.generation !== generation) {
      // Interrupted: put the view back where this pass found it (the
      // trailing pass records its anchor from there) and let it re-run.
      anchorRestore(anchor);
      return null;
    }
    const end = Math.min(start + MEASURE_SLICE_BLOCKS, blocks.length);
    for (let at = start; at < end; at += 1) measured.push(measure(blocks[at], zoom));
    if (end < blocks.length) await yieldToEventLoop();
  }
  if (state.generation !== generation) {
    anchorRestore(anchor);
    return null; // interrupted: re-run
  }

  // ---- BIN: walk the records in document order into the current sheet's
  // content box. Pure arithmetic over the measured geometry; the oversized
  // rules are the only writes, each followed by ONE local re-measure (a
  // write invalidates the rects beneath it — rare by construction: only a
  // sheet-taller block reaches them).
  const targets: number[] = [];
  const splitDone = new Set<HTMLElement>();
  const records = measured;
  let textSplit = false;
  let pageIndex = 0;
  let used = 0;
  let fresh = true;
  let index = 0;
  while (index < records.length) {
    const record = records[index];
    // The space THIS block consumes on its sheet: its own margin when it
    // starts a page (no sibling to collapse with — the page's padding stops
    // the collapse), the measured staging gap when it continues one (the
    // same siblings stay adjacent, so the collapsed gap is the same gap).
    const consumed =
      (fresh ? record.marginTop : record.top - (records[index - 1].top + records[index - 1].height)) +
      record.height;
    if (!fresh && used + consumed <= available) {
      targets[index] = pageIndex;
      used += consumed;
      index += 1;
      continue;
    }
    if (fresh) {
      if (consumed <= available) {
        targets[index] = pageIndex;
        used = consumed;
        fresh = false;
        index += 1;
        continue;
      }
      // Doesn't fit on an EMPTY sheet: the oversized rules (DS-025). A
      // text-bearing block splits at the line boundary (the tail MOVES to a
      // continuation); an atomic one — or a split that cannot find a safe
      // boundary — is uniformly scaled to fit: never clipped, never
      // crossing (both alternatives would break a stated floor). The
      // boundary is read against the block's LIVE rect — same task, same
      // viewport space as the range/element reads the split performs — and
      // it is relative to the block's OWN box (its lines do not move when
      // the sheet it will sit on moves), which is what makes it
      // staging-position independent.
      const liveTop = record.element.getBoundingClientRect().top;
      const limit = liveTop + (available - record.marginTop);
      const splittable =
        isSplittable(record.element) && !splitDone.has(record.element) && !atomicsStraddle(record.element, limit);
      const continuation = splittable ? splitAtLineBoundary(record.element, limit) : null;
      if (continuation === null) {
        record.element.style.zoom = String(available / consumed);
        state.scaled.add(record.element);
        remeasureFrom(records, index, zoom);
        targets[index] = pageIndex;
        used = available; // the scale fills this sheet exactly
        fresh = false;
        index += 1;
        continue;
      }
      textSplit = true;
      splitDone.add(record.element);
      records.splice(index + 1, 0, measure(continuation, zoom));
      remeasureFrom(records, index, zoom);
      continue; // part 1 is smaller now — re-evaluate it above
    }
    // Doesn't fit + the sheet has content: the next sheet.
    pageIndex += 1;
    fresh = true;
  }

  // Measurement is over — steady state culls again (page granularity).
  container.classList.remove(MEASURING_CLASS);

  // ---- MOVE: pages materialize just-in-time, one per first assignment
  // (writes only — no layout read happens in this phase, so the whole move
  // costs the single reflow that follows it). Every append is a relocation:
  // the blocks leave the staging container in document order and land on
  // their sheets in document order — container order preserved, one copy.
  const pages: HTMLElement[] = [staging];
  for (let at = 0; at < records.length; at += 1) {
    const target = targets[at];
    while (pages.length <= target) {
      const next = createPage();
      container.appendChild(next);
      pages.push(next);
    }
    const holder = pages[target];
    const element = records[at].element;
    if (element.parentElement !== holder) holder.appendChild(element);
    state.blockPage.set(element, holder);
  }

  state.mode = mode;
  state.pages = pages;
  state.epoch += 1;

  // Restore: page into view first, then the offset inside it (the same
  // nodes, moved — nothing lost, nothing duplicated).
  anchorRestore(anchor);

  return { pages: pages.length, epoch: state.epoch, textSplit };
}

// ---------------------------------------------------------------------------
// The oversized rules in detail (DS-025's edge behaviour, at contract level).
// ---------------------------------------------------------------------------

function createPage(): HTMLElement {
  const page = document.createElement("div");
  page.className = PAGE_CLASS;
  return page;
}

function zoomFactor(root: HTMLElement): number {
  // The surface sets the CSS `zoom` inline on the container (DS-017); rects
  // come back scaled by it, computed margins do not — one owned value is the
  // conversion between the two.
  const zoom = Number.parseFloat(root.style.zoom);
  return Number.isFinite(zoom) && zoom > 0 ? zoom : 1;
}

function measure(element: HTMLElement, zoom: number): Measured {
  const rect = element.getBoundingClientRect();
  const raw = Number.parseFloat(window.getComputedStyle(element).marginTop) * zoom;
  // DOCUMENT coordinates, not viewport ones: the pass slices yield to the
  // event loop and MEM-001's clause promises the window can be scrolled
  // during a big pass — viewport rects would shift under the pass while
  // document positions stay put (sheet width and height are fixed mm, so
  // resize is a non-factor too: the window is a non-factor in A4).
  return {
    element,
    top: rect.top + window.scrollY,
    height: rect.height,
    marginTop: Number.isFinite(raw) ? raw : 0,
  };
}

/** Re-read every record from `from` on: a split or a scale-to-fit write
 *  shifted everything below it, so only those rects are stale (one forced
 *  reflow for the write, then a read-only loop — never per-block reflow). */
function remeasureFrom(records: Measured[], from: number, zoom: number): void {
  for (let at = from; at < records.length; at += 1) {
    records[at] = measure(records[at].element, zoom);
  }
}

function yieldToEventLoop(): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, 0);
  });
}

/** Is this block the splitting kind? Text-bearing splits (a paragraph, a
 *  list, a code block); the atomic set — a huge SVG, a tall table, a
 *  display formula, mdcore's placeholders — scales (DS-025 names exactly
 *  these as the scale-to-fit cases). */
function isSplittable(block: HTMLElement): boolean {
  if (block.matches("table, img, svg, [data-mv-kind]")) return false;
  return hasSearchableText(block);
}

/** Any non-whitespace text outside mdcore's atomic placeholders — the same
 *  eligibility rule the find index walks with (skipping `[data-mv-kind]`
 *  subtrees), so the split boundary and the index speak one truth. */
function hasSearchableText(node: Node): boolean {
  for (const child of Array.from(node.childNodes)) {
    if (child instanceof Text) {
      if (child.data.trim() !== "") return true;
    } else if (child instanceof Element && !child.hasAttribute("data-mv-kind")) {
      if (hasSearchableText(child)) return true;
    }
  }
  return false;
}

/** The text nodes a split may cut through, in document order. */
function collectSearchableText(node: Node, out: Text[]): void {
  for (const child of Array.from(node.childNodes)) {
    if (child instanceof Text) {
      out.push(child);
    } else if (child instanceof Element && !child.hasAttribute("data-mv-kind")) {
      collectSearchableText(child, out);
    }
  }
}

/** Could an atomic child straddle the split boundary? Then the eligible-text
 *  offset would leave it behind and part 1 would still cross — such a block
 *  takes the scale-to-fit rule instead (never clipped, never crossing). */
function atomicsStraddle(block: HTMLElement, limit: number): boolean {
  const candidates = Array.from(block.querySelectorAll("table, img, svg, [data-mv-kind]"));
  return candidates.some((element) => {
    const rect = element.getBoundingClientRect();
    return rect.top < limit && rect.bottom > limit;
  });
}

/** The offset of the first character whose line box reaches past `limit` —
 *  a binary search over the eligible text (each probe a one-character range
 *  rect, all reads: no write between them, so one layout serves them all).
 *  Chars on a shared line share the line's bottom, so the found offset is
 *  the START of the first crossing line — the tail moves there. `null` when
 *  nothing crosses (the overflow is padding or margin, not text). */
function splitPointAt(block: HTMLElement, limit: number): { node: Text; offset: number } | null {
  const nodes: Text[] = [];
  collectSearchableText(block, nodes);
  const starts: number[] = [];
  let total = 0;
  for (const node of nodes) {
    starts.push(total);
    total += node.length;
  }
  if (total < 2) return null;

  const locate = (at: number): { node: Text; offset: number } | null => {
    for (let i = 0; i < nodes.length; i += 1) {
      if (at < starts[i] + nodes[i].length) return { node: nodes[i], offset: at - starts[i] };
    }
    return null;
  };

  const range = document.createRange();
  const crosses = (at: number): boolean => {
    const here = locate(at);
    if (here === null) return false;
    range.setStart(here.node, here.offset);
    range.setEnd(here.node, here.offset + 1);
    const rect = range.getBoundingClientRect();
    return rect.height > 0 && rect.bottom > limit;
  };

  let low = 0;
  let high = total;
  while (low < high) {
    const middle = (low + high) >> 1;
    if (crosses(middle)) high = middle;
    else low = middle + 1;
  }
  if (low >= total) return null;
  return locate(low);
}

/** Split the sheet-taller text block: the text node at the boundary is
 *  SPLIT (the tail is relocated, never copied), then a continuation element
 *  is raised level by level — the deepest element first, each parent
 *  continuation taking the deep piece plus its own trailing siblings — up to
 *  the block itself, whose continuation is inserted right after it. One copy
 *  of every character, before and after: the movement is the split. */
function splitAtLineBoundary(block: HTMLElement, limit: number): HTMLElement | null {
  const boundary = splitPointAt(block, limit);
  if (boundary === null) return null;
  const tail = boundary.node.splitText(boundary.offset);
  const owner = tail.parentElement;
  if (owner === null) return null;

  const deep = document.createElement(owner.tagName);
  copyAttributes(owner, deep);
  let moving: ChildNode | null = tail;
  while (moving !== null) {
    const next: ChildNode | null = moving.nextSibling;
    deep.appendChild(moving);
    moving = next;
  }

  let piece: HTMLElement = deep;
  let chain: Element = owner;
  while (chain !== block) {
    const level = chain.parentElement;
    // By construction the chain reaches the block (the boundary node is
    // inside it); if it somehow does not, the caller's scale rule takes over.
    if (level === null) return null;
    const continuation = document.createElement(level.tagName);
    copyAttributes(level, continuation);
    continuation.appendChild(piece);
    let sibling: ChildNode | null = chain.nextSibling;
    while (sibling !== null) {
      const next: ChildNode | null = sibling.nextSibling;
      continuation.appendChild(sibling);
      sibling = next;
    }
    piece = continuation;
    chain = level;
  }

  block.parentElement?.insertBefore(piece, block.nextSibling);
  return piece;
}

/** Continuation elements carry their original's tag and attributes — except
 *  `id`, which stays with the head so ids remain unique in the document. */
function copyAttributes(source: Element, target: HTMLElement): void {
  for (const attribute of Array.from(source.attributes)) {
    if (attribute.name === "id") continue;
    target.setAttribute(attribute.name, attribute.value);
  }
}

/** Un-scale every block this module scaled (its inline scale is ours alone):
 *  the next measurement re-derives the fit, and the flatten to infinite
 *  restores the default view exactly (infinite's rendering never changes). */
function clearScaled(): void {
  for (const element of state.scaled) {
    if (element.isConnected) element.style.zoom = "";
  }
  state.scaled.clear();
}
