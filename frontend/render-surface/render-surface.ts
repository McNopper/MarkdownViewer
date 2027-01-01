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
// Since O36 (DS-027 / DS-029 / DS-030) it also hosts the round's PAGE-side
// surfaces, every one of them crossing nothing new: the three one-shot
// `view` consumers (`applyViewAction` / `applyFitWidth` / `applyDrag`, each
// beside `applyViewZoom` in the view-first step), the `state: "empty"`
// close-to-empty re-present (item 23), the input seams (Esc priority's
// seams 1+2, F3/Ctrl+G, the per-mode nav keys — DS-030 (1)–(3) — plus the
// `{passive: false}` `wheel` listener, DS-030 (4)) and the selection
// prefill inside `openFind` (DS-030 (5)), the chrome layer DS-029 defines
// (the TOC pane + go-to, the A4 n/m control, the zoom readout, the drag
// banner), the heading ids + `#` copy-link controls and the mermaid
// source-copy button (items 14/26), and the content-hash position store
// (`localStorage["positions"]` — the page's second and LAST key beside
// `zoom`, FR-025's five kinds, page half). Accounting is the rows': zero
// messages (the copy controls ride `mv:write-clipboard` and the Esc reflex
// rides `mv:escape` — DS-007's third use), zero capabilities, no
// dependency, no new number; `present` stays this module's one export (D5).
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
  DragCommand,
  FitCommand,
  LayoutMode,
  ReadErrorKind,
  RenderView,
  TabAction,
  TabInfo,
  ViewAction,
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

/** O36 item 26's second diagram control (FR-013(ii)'s flipped truth): the
 *  label `Source` and its aria (row 26), beside the image copy — both ride
 *  the ONE `mv:write-clipboard` pipe, so no message and no capability is
 *  added. */
const SOURCE_LABEL = "Source";
const SOURCE_ARIA = "Copy mermaid source";

/** Row 26's fence line: the tag IS the block kind — a CONSTANT, never a
 *  lookup outside `present`'s output (DS-010's own rule, quoted), and the
 *  fence line included is exactly what FR-013(ii)'s flip requires ("with
 *  the fence line included — the payload a diagram author wants back"). */
const MERMAID_FENCE_TAG = "mermaid";
const FENCE_LINE = "```";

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
 *
 * Since O36 the view-first step widens the same way (DS-027): beside
 * `applyViewZoom` it consumes the three optional one-shot fields
 * (`action`, `fit_width`, `drag`) — each absent ⇒ no-op, so nothing replays
 * — and the payload side grows the **third arm**: `{"state":"empty"}` (item
 * 23) re-clones the module-load snapshot of the initial children, re-adds
 * `mv-empty` and leaves zoom/layout/fit-width exactly as they are. The
 * document arm's post-swap phase joins the O36 surfaces (heading ids +
 * copy-link controls, the TOC derivation, the page-position refresh, the
 * content-hash position read), and the double-rAF tail is also where the
 * pending position restore lands at infinite's final geometry (the A4
 * geometry finalizes in the pagination pass's `onPass` — one restore, one
 * flag, whichever point runs first).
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
  // DS-027's three one-shot consumers, in the SAME view-first step (the
  // design's literal wording: "`present()` consumes them in its
  // `payload === null` arm, beside `applyViewZoom` — one `view`-first step,
  // same entry"). Each field is absent from every state delivery and every
  // document render (`skip_serializing_if`), so — exactly like `zoom` —
  // only the emission that asked for it ever acts, and `drag` works in
  // `Empty` because view-only updates land in every state (DS-020's rule).
  applyViewAction(settings.action);
  applyFitWidth(settings.fit_width);
  applyDrag(settings.drag);
  // O41 / FR-038 (DS-031(b)): the TAB STRIP joins the view-first step —
  // `view.tabs` is state (present on every delivery) and absent on the
  // one-shot emissions, exactly like the fields above. It runs BEFORE any
  // payload branch, so the outgoing tab's scroll is saved while the OLD
  // content is still on screen and the strip follows every delivery,
  // including the empty and unreadable views.
  applyTabs(view.tabs);
  if (payload === null) return; // the view-only update: nothing else runs

  epoch += 1;
  // W7 step 6: every presentation invalidates the find state and drops the
  // index — O(1), before the swap, so no find work lands inside PERF-002's
  // 300 ms window (system.md's mandate 2).
  invalidateFind();
  // DS-029 (5): the position store's last write lands PRE-swap — before any
  // payload branch can replace the DOM (a swapped-out view clamps the scroll
  // to its own short content, and the record must keep the reader's REAL
  // position: "a normal quit, a switch, a close and a mode flip all fire
  // scroll/anchor events that land the write"). One motion: write, then stop
  // targeting this document — the new document's read below re-arms it, and
  // the empty/error views' own clamped scrolls can never overwrite the
  // record (no document ⇒ no target ⇒ no write).
  flushDocumentPosition();

  if (payload.state === "empty") {
    // O36 item 23's page half (row 23 — DS-027's `empty` arm, the close
    // transition's own presentation): the find bar closes (`invalidateFind`
    // above + `closeFind`: the bar operates on a displayed document, and
    // this design invents no empty-view find state), and the view is
    // restored from the MODULE-LOAD SNAPSHOT of index.html's initial
    // children — re-cloned, so no markup literal ever duplicates the launch
    // state. Zoom, layout and fit-width are left exactly as they are: a
    // zoom reset here would *write* `localStorage` and destroy the
    // remembered scale FR-025's oracle restores on relaunch. The TOC
    // re-derives to an empty pane and the n/m control hides (no document).
    closeFind();
    root.replaceChildren(
      ...emptyStateSnapshot.map((node) => node.cloneNode(true)),
    );
    root.classList.add("mv-empty");
    deriveToc(root);
    refreshPagePosition();
    return;
  }

  root.classList.remove("mv-empty");

  if (payload.state === "unreadable") {
    // FR-006 / W6(a) step 3: a visible message keyed by kind, window
    // untouched and responsive — File→Open recovers (no modal, no exit).
    const message = document.createElement("p");
    message.className = "mv-read-error";
    message.textContent = READ_ERROR_COPY[payload.kind];
    root.replaceChildren(message);
    // No document behind the error either (the position store stopped above)
    // and the TOC derives an empty pane from the message-only DOM.
    deriveToc(root);
    refreshPagePosition();
    return;
  }

  const currentEpoch = epoch;
  // AR-7 (AC-053): the payload's optional anchor, captured before the async
  // tail (the document arm is narrowed here).
  const payloadAnchor = payload.anchor;
  // The single, whole-document swap (NFR-MEM-001's one DOM copy; FR-002's
  // replace-never-merge: the new document *is* the view).
  root.innerHTML = payload.html;
  // DS-029 (5) (item 15): the content-hash READ runs once, immediately
  // after the swap — a hit sets the one-shot pending restore (applied at
  // the final-geometry point below), a miss opens at the TOP (a stale
  // position from an older version of a file can never misplace the
  // reader).
  beginDocumentPosition(payload.html);
  // O41 / FR-038: a TAB SWITCH's session scroll (saved by `applyTabs` while
  // the outgoing content was still on screen) wins over the content-hash
  // restore — the reader was HERE in this tab, this session; a first open of
  // the tab keeps the hash restore `beginDocumentPosition` just armed. Same
  // one-shot, same final-geometry points (DS-029's rule kept): whichever
  // point runs first clears it.
  if (pendingTabRestore !== null) {
    pendingRestore = { offset: pendingTabRestore, max: 0, layout: currentLayout(root) };
    pendingTabRestore = null;
  }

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

  // O44 / FR-041 + FR-042 (DS-034 (a)/(b)): the image policy pass — local
  // images route through the shell's mv-asset protocol (resolved against
  // the open document, the location never crosses); remote images follow
  // the security setting: while it BLOCKS (the delivery default), the src
  // is removed BEFORE the browser could fetch (the strip is the
  // enforcement - secure by default), allowed only when the user disabled
  // it (the OS webview's own network stack fetches - images are data, no
  // script can ever run).
  applyImagePolicy(root, settings.block_remote_images !== false);
  // AR-7/O48 (FR-043): the link presentation pass - the target AS WRITTEN
  // on every anchor without an author title, the external tone on external
  // links; display only, nothing fetched.
  applyLinkPresentation(root);

  // O36's post-swap phase (rows 14 / 10 / 15 / 9): the heading ids + their
  // `#` copy-link controls attach over the presented DOM beside the
  // highlight pass, the TOC derives its ELEMENT list from the same
  // presentation (node references survive DS-025's move-only passes), and
  // the page-position control refreshes — in A4 the pagination pass below
  // refreshes it again with the real sheet count.
  attachHeadingIds(root);
  attachHeadingControls(root);
  deriveToc(root);
  refreshPagePosition();

  // DS-025's placement of the pagination pass — POST-present (after the
  // swap) and POST-blocks-after (the phase above ends with the O36
  // attachments), and — paint-first, literally — two frames out: frame N's
  // rAF callback runs BEFORE frame N paints the new content, frame N+1's
  // runs AFTER it, so the first frame never waits on the pass (PERF-001's
  // structural support).
  // A4-only inside `invalidate`: with no `data-layout` nothing is scheduled
  // (infinite: no pass, no container, no width), and any settle/mode/zoom
  // landing before the frames fire coalesces into this ONE pass.
  requestAnimationFrame(() => {
    requestAnimationFrame(() => {
      // DS-029 (5)'s final-geometry point: in INFINITE the flat document IS
      // the geometry, so the pending position restore lands right here; in
      // A4 the split finalizes in the pass's `onPass` hook — the stored
      // offset was measured in that split geometry — so the restore waits
      // there. Both points call the same one-shot: whichever runs first
      // clears the flag, so a re-split can never race it (and in A4 the
      // pass then records its anchor from the restored position).
      if (root.dataset.layout === undefined) applyPendingRestore();
      invalidate("present");
      // AR-7 (AC-053): the anchor jump is this delivery's LAST scroll
      // writer - the explicit link ask wins over the position restore.
      requestAnimationFrame(() => jumpToPayloadAnchor(payloadAnchor));
    });
  });
}

// ---------------------------------------------------------------------------
// O41 / FR-038 — the TAB STRIP (DS-031(b), page side). The shell's `view.tabs`
// is the SINGLE TRUTH: this module renders the list it receives and never
// invents, moves or removes a tab on its own (no optimistic removal — the
// reduced list arrives with the next delivery). The strip's clicks leave as
// the `mv:tab-action` CustomEvent (DS-007's pattern; the detail IS the
// contract's `TabAction` — an ordinal, never a path, AR-4's bound), which the
// bridge forwards as the eighth crossing message. Per-tab scroll is session
// state kept here (FR-038(b): the tab set never persists, so neither does
// this map beyond the session): the outgoing tab's offset is saved while its
// content is still on screen, and a switch restores it through the same
// one-shot `pendingRestore` mechanism the content-hash store uses.
// ---------------------------------------------------------------------------

let lastActiveTab: number | null = null;
let pendingTabRestore: number | null = null;
const tabScrollOffsets = new Map<number, number>();
/** P1's browser-parity keys: the shell's tab list as last delivered - the
 *  ordinals and strip order the Ctrl+Tab cycle walks (display data only,
 *  the same `TabInfo[]` the strip renders from; AR-4's bound: never a
 *  path). Empty until the first state delivery. */
let lastTabs: readonly TabInfo[] = [];

/** Pure per-tab scroll bookkeeping across one strip delivery (DS-031 (b):
 *  saved on swap-out, restored on swap-in, session-only - FR-038(b)).
 *  Ordinals are Vec indices, so removing tab X shifts every later tab's
 *  ordinal: the offset map is RE-KEYED to each surviving tab's NEW ordinal
 *  before anything is saved or restored. Tabs are aligned between the two
 *  already-held `TabInfo` lists by comparing `path` inline (`===`) - never
 *  assigned to a variable, never a key, never an object field, never
 *  persisted (DS-032 (b)'s never-store rule holds literally); the optional
 *  field absent falls back to `label` only among `path`-less rows. Every
 *  key and returned value is a number or null - zero path storage. */
function nextTabScrollState(
  previousTabs: readonly TabInfo[],
  nextTabs: readonly TabInfo[],
  previousOffsets: ReadonlyMap<number, number>,
  previousActive: number | null,
  currentScrollY: number,
): { offsets: Map<number, number>; lastActiveTab: number | null; pendingTabRestore: number | null } {
  const oldToNew = new Map<number, number>();
  const usedNew = new Set<number>();
  for (const oldTab of previousTabs) {
    if (oldTab.path === undefined) continue;
    const found = nextTabs.find(
      (nextTab) => nextTab.path === oldTab.path && !usedNew.has(nextTab.tab),
    );
    if (found !== undefined) {
      oldToNew.set(oldTab.tab, found.tab);
      usedNew.add(found.tab);
    }
  }
  for (const oldTab of previousTabs) {
    if (oldTab.path !== undefined || oldToNew.has(oldTab.tab)) continue;
    const found = nextTabs.find(
      (nextTab) =>
        nextTab.path === undefined &&
        nextTab.label === oldTab.label &&
        !usedNew.has(nextTab.tab),
    );
    if (found !== undefined) {
      oldToNew.set(oldTab.tab, found.tab);
      usedNew.add(found.tab);
    }
  }
  const offsets = new Map<number, number>();
  for (const [oldOrdinal, offset] of previousOffsets) {
    const newOrdinal = oldToNew.get(oldOrdinal);
    if (newOrdinal !== undefined) offsets.set(newOrdinal, offset);
  }
  const active = nextTabs.find((tab) => tab.active)?.tab ?? null;
  if (nextTabs.length === 0 || active === null) {
    return { offsets: new Map(), lastActiveTab: null, pendingTabRestore: null };
  }
  // Where the previously active tab is NOW (undefined = it closed).
  const previousActiveNow =
    previousActive === null ? undefined : oldToNew.get(previousActive);
  if (previousActiveNow !== undefined) {
    // Save the OUTGOING surviving tab's position while its content is still
    // on screen, under its NEW ordinal. A CLOSED tab's position is never
    // written: the closed document's scroll must never land on the survivor.
    offsets.set(previousActiveNow, currentScrollY);
  }
  // Only a genuine switch to a DIFFERENT tab restores a remembered offset.
  // The same tab staying active across a close (ordinal shifted) keeps its
  // live scroll; a closed active tab hands over to the survivor's OWN
  // remembered offset (or `null` -> content-hash restore when it has none),
  // never the closed tab's.
  const switched =
    previousActiveNow === undefined
      ? previousActive !== null
      : active !== previousActiveNow;
  const pendingTabRestore = switched ? (offsets.get(active) ?? null) : null;
  return { offsets, lastActiveTab: active, pendingTabRestore };
}

/** Render the shell's tab list into `#mv-tabs` and wire the strip's clicks. */
function applyTabs(tabs: readonly TabInfo[] | undefined): void {
  if (tabs === undefined) return; // a one-shot view-only emission: no state
  const strip = document.getElementById("mv-tabs");
  if (!strip) {
    // The markup is ours: this means index.html and app.js shipped
    // mismatched - logged where it happens, never invented.
    console.error("render-surface: #mv-tabs missing from the document");
    return;
  }
  // O47 (FR-045/AR-8): the navigation BUTTONS follow the ACTIVE tab's own
  // history depths - always present, disabled at zero (the owner's
  // "more present" decree; the depths are TabInfo fields, never paths).
  const activeTab = tabs.find((tab) => tab.active);
  const navBack = document.getElementById("mv-nav-back");
  const navForward = document.getElementById("mv-nav-forward");
  if (navBack instanceof HTMLButtonElement) {
    navBack.disabled = activeTab === undefined || activeTab.back === 0;
  }
  if (navForward instanceof HTMLButtonElement) {
    navForward.disabled = activeTab === undefined || activeTab.forward === 0;
  }
  const scroll = nextTabScrollState(
    lastTabs, // previous delivery's list (updated right below)
    tabs,
    tabScrollOffsets,
    lastActiveTab,
    window.scrollY, // outgoing position while its content is on screen
  );
  lastTabs = tabs;
  tabScrollOffsets.clear();
  for (const [ordinal, offset] of scroll.offsets) {
    tabScrollOffsets.set(ordinal, offset);
  }
  lastActiveTab = scroll.lastActiveTab;
  pendingTabRestore = scroll.pendingTabRestore;

  strip.replaceChildren();
  strip.hidden = tabs.length === 0;
  for (const tab of tabs) {
    const wrap = document.createElement("div");
    wrap.className = tab.active ? "mv-tab mv-tab-active" : "mv-tab";
    if (tab.active) wrap.setAttribute("aria-current", "true");

    const body = document.createElement("button");
    body.type = "button";
    body.className = "mv-tab-body";
    body.dataset.mvTab = String(tab.tab);
    body.textContent = tab.label;
    // O42 / FR-039 (DS-032 (b)): the FULL path as the native hover popup -
    // the attribute write is the string's ONLY home in the page (the
    // never-store rule: no variable, no key, no object field). Absent or
    // empty -> no title attribute, so a tooltip can never show "" .
    if (tab.path !== undefined && tab.path !== "") {
      body.title = tab.path;
    } else {
      body.removeAttribute("title");
    }

    const close = document.createElement("button");
    close.type = "button";
    close.className = "mv-tab-close";
    close.dataset.mvTabClose = String(tab.tab);
    close.textContent = "\u00d7";
    close.setAttribute("aria-label", `Close ${tab.label}`);

    wrap.append(body, close);
    strip.append(wrap);
  }

  strip.onclick = (event) => {
    const target = event.target instanceof Element ? event.target : null;
    if (target === null) return;
    const close = target.closest<HTMLElement>("[data-mv-tab-close]");
    if (close !== null) {
      const tab = Number(close.dataset.mvTabClose);
      if (Number.isInteger(tab)) dispatchTabAction("close", tab);
      return;
    }
    const body = target.closest<HTMLElement>("[data-mv-tab]");
    if (body !== null) {
      const tab = Number(body.dataset.mvTab);
      if (Number.isInteger(tab)) dispatchTabAction("activate", tab);
    }
  };
}

/** The reverse path (DS-007's pattern, AR-4's eighth message): the detail
 *  already IS the contract's `TabAction`, so the bridge forwards it
 *  unchanged — this module still imports nothing but the mirror (D4). */
function dispatchTabAction(action: TabAction["action"], tab: number): void {
  document.dispatchEvent(new CustomEvent<TabAction>("mv:tab-action", { detail: { action, tab } }));
}

/** P1's browser-parity keys: Ctrl+Tab / Ctrl+Shift+Tab cycle the open
 *  documents exactly as browsers cycle tabs - next / previous in strip
 *  order, wrapping, through the SAME `mv:tab-action` path the strip's
 *  clicks take (the crossing stays `tab_action`, AR-4's bound intact: the
 *  target is a display ordinal, never a path). Fewer than two tabs: no-op
 *  (browsers do nothing either). Separate listener from
 *  `onDocumentKeyDown` (which consumes ONLY find/zoom/print) - one chord
 *  family per arm, no keydown matching two handlers: `Tab` is claimed by
 *  no other arm (the find box's Tab is plain Tab - no Ctrl - and never
 *  arrives here). */
function onTabCycleKeydown(event: KeyboardEvent): void {
  const cycleChord =
    (event.ctrlKey !== event.metaKey) &&
    !event.altKey &&
    event.key === "Tab";
  if (!cycleChord) return;
  if (lastTabs.length < 2) return;
  event.preventDefault();
  const step = event.shiftKey ? -1 : 1;
  const activeIndex = lastTabs.findIndex((tab) => tab.active);
  const from = activeIndex === -1 ? 0 : activeIndex;
  const target = lastTabs[(from + step + lastTabs.length) % lastTabs.length];
  if (target === undefined) return;
  dispatchTabAction("activate", target.tab);
}

/** P1's browser-parity keys: middle-click or Ctrl/Cmd+click a document
 *  link opens it in a NEW TAB - the exact marker swap the context row's
 *  "Open in New Tab" runs (`/__mv_open/?h=` -> `/__mv_open_tab/?h=`, the
 *  encoded target rides unchanged; AR-7's channel). Document links only
 *  (the marker family): fragment links keep the in-page jump and external
 *  links keep their gate route (FR-022's one-handoff rule), and an
 *  already-open target ACTIVATES its tab by FR-002's dedupe - the tab
 *  contract's invariant bounds browser parity here, recorded as such. */
function swapMarkedLinkToNewTab(link: HTMLAnchorElement): boolean {
  const href = link.getAttribute("href");
  if (href === null || !href.startsWith("/__mv_open/?h=")) return false;
  window.location.href =
    `/__mv_open_tab/?h=${href.slice("/__mv_open/?h=".length)}`;
  return true;
}

/** The Ctrl/Cmd+click half of the gesture family - its own listener beside
 *  the delegated click handler, owning ONLY the marked-link swap (design
 *  C5's mounting rule: one behavior per arm). Everything else falls
 *  through: fragment links keep `onDocumentClick`'s in-page jump even
 *  when modified (recorded bound - the tab contract's FR-002 dedupe
 *  forbids a second tab of the SAME document, so the browser's "new tab
 *  at this anchor" has no tab to open), external links keep the plain
 *  click route through the link-safety gate (FR-022's one handoff). */
function onLinkGestureClick(event: MouseEvent): void {
  if (!event.ctrlKey && !event.metaKey) return;
  const target = event.target;
  if (!(target instanceof Element)) return;
  const link = target.closest<HTMLAnchorElement>("a[href]");
  if (link === null) return;
  if (swapMarkedLinkToNewTab(link)) {
    event.preventDefault();
  }
}

/** The middle-click half - `auxclick` is the modern event for non-primary
 *  buttons and does not collide with `click` (which fires for the primary
 *  button only). Same swap as the Ctrl+click half; preventDefault keeps
 *  the webview's own middle-click behavior (autoscroll / new window)
 *  out of it entirely. */
function onDocumentAuxClick(event: MouseEvent): void {
  if (event.button !== 1) return;
  const target = event.target;
  if (!(target instanceof Element)) return;
  const link = target.closest<HTMLAnchorElement>("a[href]");
  if (link === null) return;
  event.preventDefault();
  if (swapMarkedLinkToNewTab(link)) return;
  // Non-marked links: the same bound as the click half - fragments stay
  // in-page (their jump is the click handler's, on the primary button),
  // external links keep the click route.
}

// ---------------------------------------------------------------------------
// O44 / FR-041 + FR-042 — the image policy pass (DS-034 (a)/(b), page side).
// LOCAL images route through the shell's mv-asset protocol: the page
// requests by NAME and the shell resolves against the open document's
// directory — the document's location never crosses (AR-6/AR-5's bound).
// REMOTE images follow the security setting: while it BLOCKS (the delivery
// default), the src is removed before the browser could fetch — the strip
// is the enforcement, secure by default; allowed only when the user
// disabled it (the OS webview's own network stack fetches — images are
// data, no script can ever run). The page never stores a path and never
// performs network I/O itself (the never-store rule).
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------

/** The policy pass over one presented document: local images route through
 *  the asset protocol, remote images are stripped while the security
 *  setting blocks them (alt text stays — FR-041's "never silent"). */
function applyImagePolicy(root: HTMLElement, blockRemote: boolean): void {
  const routeBase = assetRouteBase();
  for (const img of Array.from(root.querySelectorAll<HTMLImageElement>("img"))) {
    const src = img.getAttribute("src");
    if (src === null || src === "" || src.startsWith("mv-asset")) continue;
    if (isRemoteSrc(src)) {
      if (blockRemote) {
        img.removeAttribute("src");
        img.dataset.mvBlocked = "true";
        img.alt = img.alt || "remote image blocked by the security setting";
      }
      continue;
    }
    // LOCAL: the relative reference becomes the route URL (by name).
    if (!src.includes("://") && !src.startsWith("/")) {
      img.src = `${routeBase}${encodeURI(src)}`;
    }
  }
}

/** AR-7/O48 (FR-043 + its visual half): the link presentation pass. EVERY
 *  `a[href]` is classified at present - a marked href is LOCAL (the shell's
 *  navigation marker), any href carrying a SCHEME (https:, mailto:, …) is
 *  EXTERNAL and wears the skin's external tone; fragment-only links stay
 *  default. Every anchor without an author `title` gets the target AS
 *  WRITTEN as its tooltip: a marked href's raw target is the DECODED `h`
 *  value (the exact inverse of mdcore's `encodeURIComponent` marking -
 *  DS-015's contract's second sanctioned reader), any other href shows
 *  itself. Never an absolute path (the no-path bound), never an overwrite
 *  of an author title, never a fetch (C-003). */
function applyLinkPresentation(root: HTMLElement): void {
  for (const a of Array.from(root.querySelectorAll<HTMLAnchorElement>("a[href]"))) {
    const href = a.getAttribute("href");
    if (href === null || href === "") continue;
    const marked = href.startsWith("/__mv_open/?h=");
    const external = !marked && (href.includes("://") || href.startsWith("mailto:"));
    a.classList.toggle("mv-link-external", external);
    if (a.hasAttribute("title")) continue;
    if (marked) {
      try {
        a.title = decodeURIComponent(href.slice("/__mv_open/?h=".length));
      } catch {
        a.title = href; // a malformed marker shows verbatim, never half-decoded
      }
      continue;
    }
    a.title = href;
  }
}

/** The fragment jump's slug-TOLERANT fallback (the owner's pixellab
 *  cheatsheet finding: real-world docs - often generated - carry near-miss
 *  anchors, classically punctuation-run drift: `-` vs `--` vs `---` where
 *  the doc's slug convention and the real one disagree). The EXACT id wins
 *  first (the getElementById fast path); this normalizes hyphen runs on
 *  both sides and matches in document order - deterministic, and a wrong
 *  heading can never beat an exact match. */
function findSlugTolerantAnchor(id: string): HTMLElement | null {
  const normalize = (value: string): string =>
    value.toLowerCase().replace(/-+/g, "-").replace(/^-+|-+$/g, "");
  const want = normalize(id);
  if (want === "") return null;
  for (const element of Array.from(document.querySelectorAll<HTMLElement>("[id]"))) {
    if (normalize(element.id) === want) return element;
  }
  return null;
}

/** AR-7 (AC-053): the payload's optional anchor - the fragment half of a
 *  `page.md#section` link. One one-shot jump per delivery, AFTER the
 *  position restore (the explicit link ask is the last scroll writer); a
 *  missing id is one log line, never an error. The jump rides the TOC's
 *  paginator-aware scroll (DS-025's page-first rule included). */
function jumpToPayloadAnchor(anchor: string | undefined): void {
  if (anchor === undefined || anchor === "") return;
  const target = document.getElementById(anchor);
  if (target === null) {
    console.log(
      `render-surface: payload anchor - no element for id ${JSON.stringify(anchor)}`,
    );
    return;
  }
  scrollToHeading(target);
}

/** The custom protocol's per-platform URL (tauri-2.12.7 app.rs: "macOS, iOS
 *  and Linux: <scheme>://localhost/<path>; Windows and Android:
 *  http://<scheme>.localhost/<path>"). */
function assetRouteBase(): string {
  return navigator.platform.toUpperCase().startsWith("WIN")
    ? "http://mv-asset.localhost/"
    : "mv-asset:///";
}

function isRemoteSrc(src: string): boolean {
  return src.startsWith("http://") || src.startsWith("https://");
}

/** FR-041's broken affordance: a failed image keeps its alt text visible
 *  with a marker class (never silent, never a crash). */
document.addEventListener(
  "error",
  (event) => {
    const target = event.target;
    if (target instanceof HTMLImageElement) target.classList.add("mv-image-broken");
  },
  true,
);

/** Fill one mermaid slot with a fresh render - the ONE fill path (P1 item
 *  2): the initial resolution and the dark-retheme pass share it, so the
 *  copy corners return identically (attachCopyControl is the same call)
 *  and the settle re-frames sheets either way. */
async function fillMermaid(
  slot: HTMLElement,
  source: string,
  block: BlockId,
  currentEpoch: number,
): Promise<void> {
  const svg = await renderDiagram(source, block);
  if (currentEpoch !== epoch) return; // a newer document owns this block
  slot.innerHTML = svg;
  // W8 step 2: the diagram's copy affordance, on the resolved figure
  // (the payload is the SVG now in this block - the source attribute is
  // never touched, so no mermaid source can reach the clipboard).
  attachCopyControl(slot, "mermaid");
  // DS-025 step 7: an async settle re-frames an A4 document's sheets -
  // coalesced (a burst of settles causes ONE trailing pass, never one
  // per block); in infinite mode `invalidate` schedules nothing.
  invalidate("settle");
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
      await fillMermaid(slot, source, block, currentEpoch);
      return;
    }

    // Lazy KaTeX JS (same single-flight pattern as mermaid below): a
    // math-free document never parses the 267 KB KaTeX script at launch;
    // a load failure lands in this block's contained catch (badge +
    // block-error dispatch, FR-007).
    const katex = await ensureKatex();
    if (currentEpoch !== epoch) return;
    // display math is a <span> (mdcore cannot emit a <div> in an inline
    // context) - displayMode plus the surface's CSS makes it block-level.
    // FR-013(iii)'s contract: `data-mv-source` is the ORIGINAL markup -
    // delimiters INCLUDED (the copy affordance copies it verbatim). The
    // RENDER takes the INNER expression: one wrapper pair (`$..$` /
    // `$$..$$`) stripped here, because KaTeX (every version) rejects `$`
    // inside math mode. The BACKSLASH forms (`\(..\)`, `\[..\]`) never
    // reach here: mdcore normalizes them to the canonical form before
    // parse (the established practice - see normalize_backslash_math).
    const formula =
      kind === "math_display"
        ? source.replace(/^\$\$([\s\S]*)\$\$$/, "$1")
        : source.replace(/^\$([\s\S]*)\$$/, "$1");
    katex.render(formula, slot, {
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

/** P0 / lazy mermaid (the established solution: dynamic injection on first
 *  use - C-009's research step). The 2.6 MB engine is parsed ONLY by
 *  documents that actually contain diagrams; a text or math document never
 *  pays for it. The promise is the single-flight: many blocks, one
 *  injection; a load failure rejects and the caller's per-block badge
 *  containment (FR-007) handles it exactly like a render failure. */
let mermaidLoading: Promise<NonNullable<typeof window.mermaid>> | null = null;
function ensureMermaid(): Promise<NonNullable<typeof window.mermaid>> {
  if (window.mermaid !== undefined) {
    return Promise.resolve(window.mermaid);
  }
  mermaidLoading ??= new Promise((resolve, reject) => {
    const script = document.createElement("script");
    script.src = "./assets/mermaid.min.js";
    script.onload = () => {
      const mermaid = window.mermaid;
      if (!mermaid) {
        reject(new Error("mermaid asset loaded but no global"));
        return;
      }
      // The explicit, rendering-only initialization (W1 step 4's rule,
      // moved from launch to first use - the engine does not exist before
      // a diagram asks for it).
      mermaid.initialize({ startOnLoad: false });
      resolve(mermaid);
    };
    script.onerror = () => reject(new Error("mermaid asset failed to load"));
    document.head.append(script);
  });
  return mermaidLoading;
}

/** Lazy KaTeX JS (the same single-flight dynamic-script pattern as
 *  mermaid): KaTeX's `katex.min.css` stays a static stylesheet link so math
 *  styles and fonts are in place before the first formula renders, while
 *  `katex.min.js` is parsed and executed only by a document that actually
 *  contains a math placeholder. Many math blocks, one injection. */
let katexLoading: Promise<NonNullable<typeof window.katex>> | null = null;
function ensureKatex(): Promise<NonNullable<typeof window.katex>> {
  if (window.katex !== undefined) {
    return Promise.resolve(window.katex);
  }
  katexLoading ??= new Promise((resolve, reject) => {
    const script = document.createElement("script");
    script.src = "./assets/katex.min.js";
    script.onload = () => {
      const katex = window.katex;
      if (!katex) {
        reject(new Error("KaTeX asset loaded but no global"));
        return;
      }
      resolve(katex);
    };
    script.onerror = () => reject(new Error("KaTeX asset failed to load"));
    document.head.append(script);
  });
  return katexLoading;
}

/** The render queue (the established pattern - mermaid.render is NOT
 *  reentrant: its temp-element machinery collides across concurrent calls
 *  and the diagrams corrupt each other). Lazy loading made the collision
 *  certain (every block resumes in one batch after the engine arrives);
 *  serializing fixes the class - a failed render never blocks the queue. */
let mermaidQueue: Promise<unknown> = Promise.resolve();

/** P1 item 2's dark diagrams - mermaid's OWN dark theme (the established
 *  solution: the engine ships `theme: "dark"`, C-009's research step), the
 *  one per-render config call below reads the effective skin at RENDER
 *  time, so a skin flip mid-batch still lands every diagram right. */
function diagramTheme(): "dark" | "default" {
  return document.documentElement.dataset.skin === "dark" ? "dark" : "default";
}

/** Render one mermaid diagram to its SVG string (mermaid's own judgement -
 *  mdcore cannot parse mermaid syntax, design C1: "only mermaid.js in the
 *  webview can judge it"). */
function renderDiagram(source: string, block: BlockId): Promise<string> {
  const queued = mermaidQueue.then(async () => {
    const mermaid = await ensureMermaid();
    // The theme is re-asserted per render (mermaid's documented theming
    // mechanism: initialize-then-render) - default under every other skin
    // (FR-014's figure-pixels rule kept for the light skins).
    mermaid.initialize({ startOnLoad: false, theme: diagramTheme() });
    diagramAttempts += 1;
    const result = await mermaid.render(`mv-diagram-${block}-${diagramAttempts}`, source);
    return typeof result === "string" ? result : result.svg;
  });
  mermaidQueue = queued.catch(() => undefined);
  return queued;
}

/** P1 item 2: a skin flip re-renders every FILLED diagram through the same
 *  queue and the same fill path - dark skin gets mermaid's dark theme,
 *  bright skins get the default back. Badged blocks are no longer in the
 *  DOM (replaceWithBadge swapped the slot) and re-render nothing; a block
 *  still queued re-renders with the theme its eventual render reads. */
function rethemeDiagrams(): void {
  const root = document.getElementById(ROOT_ID);
  if (root === null) return;
  for (const slot of root.querySelectorAll<HTMLElement>(
    `div[data-mv-kind="mermaid"][data-mv-source]`,
  )) {
    const source = slot.getAttribute("data-mv-source");
    const block = Number(slot.dataset.mvBlock);
    if (source === null || !Number.isInteger(block)) continue;
    if (slot.querySelector("svg") === null) continue; // never filled: nothing to re-theme
    void fillMermaid(slot, source, block, epoch);
  }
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
  // P1 item 2 (2026-12-20): the skin flip re-themes the diagrams (mermaid's
  // own dark theme under dark - the established solution) and closes the
  // diagram viewer: its clone carries the old theme's pixels, and a modal
  // is not something a skin flip should outlive.
  rethemeDiagrams();
  closeDiagramViewer();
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
  // The sticky top bar's REAL height, measured at scroll time - never a
  // constant: the chrome grows (nav buttons, tab rows, find) and a stale
  // constant lands the target UNDER the bars (the owner's report: jumping
  // somewhere leaves it "at the top", wrong). The bottom margin stays the
  // find bar's own breathing room.
  const topBar = document.getElementById("mv-top");
  const top = (topBar instanceof HTMLElement ? topBar.offsetHeight : 0) + 8;
  const bottom = 96;
  let offset = 0;
  if (rect.top < top) offset = rect.top - top;
  else if (rect.bottom > window.innerHeight - bottom) {
    offset = rect.bottom - (window.innerHeight - bottom);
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

  // DS-030 (1) SEAM 2 (O36 item 2, row 2 pin (b)): Esc priority — the find
  // bar closes FIRST and only an UNCONSUMED press reaches the bridge as the
  // `mv:escape` reflex (seam 3, the bridge's listener, where `isFullscreen()`
  // gates the exit). Seam 1's `stopPropagation` above is what keeps this arm
  // from reading a just-closed bar as "closed" on that first press: with the
  // bar open, the FIRST Esc closes it (window STAYS fullscreen), the NEXT
  // one exits — windowed Esc closes the find bar and nothing else. No window
  // state lives in the page: it does not know and need not know.
  if (event.key === "Escape") {
    if (findState.open) {
      closeFind();
      event.preventDefault();
    } else {
      document.dispatchEvent(new CustomEvent("mv:escape"));
    }
    return;
  }

  // DS-030 (2) (O36 item 3, row 3 pin (a)): F3 (no modifier) or exactly one
  // of Ctrl/Cmd + `g` ⇒ repeat the search through the bar's OWN functions —
  // empty query ⇒ `openFind()` ("the reflex reaches the feature rather than
  // dying silently"), else ⇒ `moveCurrent(1)`, the same function the Next
  // button and Enter call, so the match set, count, document order and
  // wrap-around are true by construction rather than by re-implementation.
  // Document level: the arms fire with the query box focused too
  // (bubbling), and `F3`/`g` are claimed by no other keydown handler (the
  // bridge's own rule — row 3 pin (b)).
  const findRepeat =
    event.key === "F3"
      ? !event.ctrlKey && !event.metaKey && !event.altKey && !event.shiftKey
      : (event.ctrlKey !== event.metaKey) &&
        !event.shiftKey &&
        !event.altKey &&
        event.key.toLowerCase() === "g";
  if (findRepeat) {
    event.preventDefault();
    if (findState.query === "") openFind();
    else moveCurrent(1);
    return;
  }

  // DS-030 (3) (O36 item 8): the navigation keys, judged per mode — one arm
  // set, one guard, one rule against the double scroll: every handled key
  // is `preventDefault()`ed, so a key this design handles never ALSO runs
  // its native default and the view moves exactly once. No Shift/Alt combo
  // is claimed (Shift+PageUp / Shift+Home stay native selection-extension
  // territory).
  const navKey =
    event.key === "Home" ||
    event.key === "End" ||
    event.key === "PageUp" ||
    event.key === "PageDown";
  if (navKey && !event.shiftKey && !event.altKey) {
    // The input-focus guard (row 8 pin (b)): the find query, the TOC filter
    // and the n/m input own their caret and selection semantics — the arm
    // returns untouched and native editing runs.
    if (isInputTarget(event.target)) return;
    const navRoot = document.getElementById(ROOT_ID);
    // FR-028 binds WHILE a document is displayed: the empty view claims
    // nothing (native does nothing visible there either).
    if (navRoot === null || navRoot.classList.contains("mv-empty")) return;
    event.preventDefault();
    // PROBE RECORD (row 8 pin (c) — owner-run at the last stage, recorded
    // there, never assumed here): all four keys are claimed by THIS handler
    // on both modes (the A4 sheet arm ships unconditionally — native cannot
    // deliver "one sheet"), so unless the probe records a platform where
    // another path delivered them, the delivering path on the reference
    // machine is this one; requirements' "where native delivers the ruled
    // outcome, nothing is built" is judged against that recording.
    if (event.key === "Home") {
      window.scrollTo(0, 0);
      return;
    }
    if (event.key === "End") {
      window.scrollTo(0, document.documentElement.scrollHeight);
      return;
    }
    if (document.body.dataset.mvA4 !== undefined) {
      // A4: ONE SHEET — the next/previous `.mv-page` after the sheet at the
      // viewport's leading edge (the same page model item 9 derives `n`
      // from — DS-025's one page list), clamped at the edges. The clamp
      // still consumes the key, so no native screenful runs behind it.
      const sheets = pageSheets(navRoot);
      const current = currentSheet(sheets);
      const at = current === null ? -1 : sheets.indexOf(current);
      const target = Math.min(
        sheets.length - 1,
        Math.max(0, at + (event.key === "PageDown" ? 1 : -1)),
      );
      if (sheets.length > 0) sheets[target].scrollIntoView({ block: "start" });
      return;
    }
    // Infinite: ONE SCREENFUL — FR-028's browser habit (row 8's split; the
    // probe records whether native fall-through already delivered it).
    window.scrollBy(0, event.key === "PageDown" ? window.innerHeight : -window.innerHeight);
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
  // DS-030 (5) (O36 item 20): selection prefill — a NON-EMPTY selection
  // becomes the query (set on the input and the state, then the existing
  // `recomputeMatches()` — "as if it had been typed", every FR-012 rule
  // unchanged); an empty or absent selection leaves the reader's query
  // untouched ("prefill never clears a query the reader chose"). Read
  // BEFORE `focus()` below — focusing an input can collapse the document's
  // selection. Both triggers (Ctrl+F here, Edit → Find through
  // `applyViewAction`) enter through this ONE function, so the convenience
  // route behaves identically from either — one implementation, triggers.
  const selection = window.getSelection();
  const selected = selection === null ? "" : selection.toString();
  if (selected !== "") {
    chrome.query.value = selected;
    findState.query = selected;
  }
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
    // DS-030 (1) SEAM 1 (O36 item 2, row 2 pin (a)): the press is consumed
    // WHERE THE FOCUS IS — `stopPropagation()` keeps it from reaching the
    // document-level seam 2, which is the ordering guarantee itself:
    // without it, seam 2 would read `findState.open === false` *after*
    // seam 1 closed the bar and would exit fullscreen on the FIRST press —
    // the priority rule's exact failure (find bar first, fullscreen
    // second).
    event.preventDefault();
    event.stopPropagation();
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
    if (findState.open) drawOverlay();
    // DS-029 (3) (item 9): the SAME frame runs the page-position
    // derivation — the scroll trigger of row 9's three triggers, sharing
    // find's rAF dedupe flag exactly as the design prescribes, so the readout
    // follows the position instead of lagging and never derives per event.
    refreshPagePosition();
  });
}

/** Scrolling can reveal matches whose rectangles did not exist at the last
 *  draw (`content-visibility` lays out on demand) — redraw once per frame,
 *  and only while there is an indication to keep correct. Both scroll jobs
 *  share ONE coalescing flag: the find redraw above and the n/m derivation
 *  (scheduled while an A4 mode shows the control on a presented document),
 *  plus the position write, which coalesces on its own dirty flag. */
function onScrollRedraw(): void {
  if ((findState.open && findState.matches.length > 0) || pagePositionActive()) {
    scheduleOverlayRedraw();
  }
  // DS-029 (5): the position store's write rides the same scroll events,
  // coalesced to at most ONE `localStorage` write per animation frame (the
  // dirty-flag pattern this overlay already uses — no timer, no interval).
  markPositionDirty();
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
  if (kind === "mermaid") {
    // O36 item 26 (row 26's seam): the SECOND corner control on the diagram
    // figure, DS-010's placement family exactly (hover-revealed,
    // focus-persistent, plain `button`) — its payload is the fence line
    // reconstructed below, while the image copy above keeps its own payload
    // untouched (FR-013(ii): the "SHALL NOT" is superseded for the source
    // affordance and KEPT for the image control). Both ride `.mv-copy-corner`
    // into the print hide-list with the one existing selector.
    const source = document.createElement("button");
    source.type = "button";
    source.className = "mv-copy mv-copy-corner";
    source.dataset.mvCopy = "source";
    source.textContent = SOURCE_LABEL;
    source.setAttribute("aria-label", SOURCE_ARIA);
    slot.appendChild(source);
  }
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

/** O36 item 26's arm (row 26's seam, beside `copyFrom`): the diagram's
 *  mermaid SOURCE with the fence line reconstructed from `data-mv-source`
 *  (present's output — the placeholder attribute round-trips byte-faithfully)
 *  plus the kind CONSTANT above — through the ONE pipe the image copy
 *  already uses (FR-013(ii): "the clipboard route is the one copy already
 *  uses, so this adds no message and no capability"). */
function copyMermaidSource(control: HTMLElement): void {
  const slot = control.closest<HTMLElement>("[data-mv-source]");
  if (slot === null) return;
  const source = slot.getAttribute("data-mv-source");
  if (source === null) return;
  dispatchWriteClipboard({
    text: `${FENCE_LINE}${MERMAID_FENCE_TAG}\n${source}\n${FENCE_LINE}`,
  });
}

/** O36 item 14 (row 14's seam): copy-heading-link — the payload is the
 *  ANCHOR REFERENCE itself, `"#" + heading.id` (FR-036: "not a `file://`
 *  URL, not a fabricated http URL"), through `mv:write-clipboard` — the
 *  clipboard message that already exists (no new message, no capability). */
function copyHeadingLink(control: HTMLElement): void {
  const heading = control.closest<HTMLElement>(HEADING_SELECTOR);
  if (heading === null) return; // not inside a heading: no payload, no message
  if (heading.id === "") {
    // Post-FR-036 every heading carries an id (the pass above guarantees it
    // here); an absent one is a content edge, never an invented error.
    console.log("render-surface: copy heading link - the heading carries no id");
    return;
  }
  dispatchWriteClipboard({ text: `#${heading.id}` });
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
  // DS-029 (4) (O36 item 19): the zoom READOUT is written HERE — the one
  // function every zoom change passes (chords, wheel, menu relay, launch
  // restore) — so it updates with every change and reads exactly `100 %`
  // after Reset by construction. Page-side ONLY: the scale never crosses
  // out of the page, so the standing no-scale-crosses ruling (DS-022) is
  // honored, not reopened — no shell copy, no menu figure, no timer/fade
  // (a timeout would be a new number — DS-021's ruling applied).
  const readout = document.getElementById("mv-zoom");
  if (readout !== null) readout.textContent = `${zoomPercent} %`;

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
// O36 — DS-027's view consumers, DS-030's remaining input seams and the
// DS-029 page chrome layer. Nothing below crosses anything new: the copy
// helpers emit through the existing `mv:write-clipboard` pipe, the Esc reflex
// is DS-007's DOM hop (the bridge listens), and every state read is this
// page's own DOM — zero messages, zero capabilities, no dependency, no new
// number (each row's own accounting).
// ---------------------------------------------------------------------------

/** DS-027's `view.action` consumers — THE ACTION-CONSUMPTION PIN, at the
 *  type level: the Record is keyed by the MIRROR's `ViewAction` union
 *  (`frontend/contract/messages.ts`), so a value added to the wire without a
 *  consumer here fails `npx tsc --noEmit` (missing key), and a key the wire
 *  does not declare fails it too (excess property): EVERY action value the
 *  wire declares has exactly one consumer, and none is invented. The keys
 *  are bare identifiers — no quoted wire string is constructed in this file.
 *  Rows: `open_find` ⇒ row 5 (the bar, through `openFind` with item 20's
 *  prefill); `select_all` / `copy` ⇒ row 22 (the copy half RETURNS through
 *  the clipboard message that already exists). */
const VIEW_ACTION_CONSUMERS: Record<ViewAction, () => void> = {
  open_find: openFind,
  select_all: selectAllInDocument,
  copy: copySelectionFromAction,
};

/** DS-027's `view.fit_width` vocabulary — explicit `on`/`off`, NEVER a
 *  toggle (row 18: "explicit on/off, not toggle" is what makes the menu
 *  command idempotent); same Record pin shape, both wire values, no third. */
const FIT_WIDTH_STATE: Record<FitCommand, boolean> = {
  on: true,
  off: false,
};

/** DS-027's `view.drag` vocabulary (row 24 branch A) — `enter`/`leave`,
 *  where the shell's `Drop` arm emits `leave`; `Over` is deliberately NEVER
 *  forwarded (a mouse-move-rate emission would re-arm the envelope
 *  continuously for no observable gain — the guarantee is enter/leave, not
 *  hover tracking). Same Record pin shape. */
const DRAG_BODY_STATE: Record<DragCommand, boolean> = {
  enter: true,
  leave: false,
};

/** The page's session fit-width flag (DS-027: "the page keeps a session
 *  module flag (`fitWidth`) it applies to `#mv-document[data-fit]`") —
 *  starts OFF at every launch, never persisted (FR-035 (d): no store key
 *  exists for it — the session-only pin), and read back for the idempotence
 *  check below so an explicit repeat command changes nothing. */
let fitWidth = false;

function applyViewAction(action: ViewAction | undefined): void {
  if (action === undefined) return; // one-shot: absent on every other message
  VIEW_ACTION_CONSUMERS[action]();
}

function applyFitWidth(command: FitCommand | undefined): void {
  if (command === undefined) return;
  const next = FIT_WIDTH_STATE[command];
  if (next === fitWidth) return; // idempotent explicit on/off (DS-027's note)
  fitWidth = next;
  const root = document.getElementById(ROOT_ID);
  if (root === null) {
    console.error(`render-surface: #${ROOT_ID} missing from the document`);
    return;
  }
  // The attribute IS the applied state (row 18: `#mv-document[data-fit]`);
  // index.html's rule is scoped `:not([data-layout])`, so the A4 modes keep
  // FR-019's sheet geometry byte-for-byte and O26's window-width default
  // (the flag off) is what every launch shows.
  if (fitWidth) root.dataset.fit = "";
  else delete root.dataset.fit;
}

function applyDrag(command: DragCommand | undefined): void {
  if (command === undefined) return;
  const over = DRAG_BODY_STATE[command];
  // Either value applies IDEMPOTENTLY (row 24's note: the shell's change
  // guard is an emission optimisation, not a correctness requirement).
  if (over) document.body.dataset.mvDrag = "";
  else delete document.body.dataset.mvDrag;
  // Row 24 branch A's frontend contract: the acknowledgment rides
  // `body[data-mv-drag]` (the ring on the view) plus a banner that lives in
  // `#mv-chrome` — print-hidden with the chrome for free — and it works in
  // `Empty` too, because view-only updates land in every state (DS-020's
  // rule; the banner exists before any document does).
  const banner = document.getElementById("mv-drag-banner");
  if (banner !== null) banner.hidden = !over;
}

/** Row 22's Select All page half: `removeAllRanges` +
 *  `selectAllChildren(#mv-document)` — the ONLY shell→selection route (row
 *  22 (d): both menu actions run through `applyViewAction`, no second path
 *  exists). The empty view is a NO-OP with a log line (there is no document
 *  text to select), never an invented error. Branch B's menu button shares
 *  this ONE implementation; Ctrl+A stays native and unintercepted (A7's
 *  never-intercepted rule untouched). */
function selectAllInDocument(): void {
  const root = document.getElementById(ROOT_ID);
  const selection = window.getSelection();
  if (selection === null) return;
  if (root === null || root.classList.contains("mv-empty")) {
    console.log("render-surface: select all - no document is displayed");
    return;
  }
  selection.removeAllRanges();
  selection.selectAllChildren(root);
}

/** Row 22's Copy page half: a non-empty selection rides the clipboard
 *  message that already exists (`dispatchWriteClipboard` ⇒ the bridge's
 *  `WriteClipboard` — envelope-out / message-back with the count untouched);
 *  an EMPTY selection is a no-op with a log line (nothing to copy; never an
 *  invented error). Ctrl+C stays native and unintercepted — this is the
 *  MENU route only (row 22). */
function copySelectionFromAction(): void {
  const selection = window.getSelection();
  const text = selection === null ? "" : selection.toString();
  if (text === "") {
    console.log("render-surface: copy - the selection is empty");
    return;
  }
  dispatchWriteClipboard({ text });
}

/** DS-030 (3)'s guard (row 8 pin (b)): the find query, the TOC filter and
 *  the n/m input own their caret and selection semantics — the nav arms
 *  return untouched when the event's target is one of them. */
function isInputTarget(target: EventTarget | null): boolean {
  if (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement) return true;
  return target instanceof HTMLElement && target.isContentEditable;
}

// ---------------------------------------------------------------------------
// O36 items 14 + 25 — heading ids and their two affordances (FR-036, the
// Scope-fence lift): copy-heading-link speaks `"#" + id`, go-to-heading
// resolves the id; both die without ids, so every heading carries one.
// ---------------------------------------------------------------------------

/** The heading set the O36 rows speak about (row 14's slugger scope, row
 *  10's derivation scope, row 8's edge keys — ONE selector, one
 *  vocabulary). */
const HEADING_SELECTOR = "h1, h2, h3, h4, h5, h6";

/** Row 14 (a)'s slug rule, verbatim: every run of characters that is NOT a
 *  Unicode letter, mark, digit, `-` or `_` becomes one `-`; leading and
 *  trailing `-` trimmed; empty ⇒ `heading`. */
const SLUG_STRIP = /[^\p{L}\p{M}\p{N}_-]+/gu;
const SLUG_FALLBACK = "heading";

function slugifyHeading(text: string): string {
  const slug = text
    .toLowerCase()
    .replace(SLUG_STRIP, "-")
    .replace(/^-+|-+$/g, "");
  return slug === "" ? SLUG_FALLBACK : slug;
}

/**
 * O36 item 14's id pass, run PAGE-SIDE in present's post-swap phase. SEAM
 * NOTE, stated so nothing drifts silently: row 14 (a) places the slugger in
 * **mdcore** (`mdcore/src/lib.rs` — "the ids travel inside the document it
 * already produces"), while THIS ticket's fence is
 * `frontend/render-surface/*` + `frontend/index.html` ONLY and its dispatch
 * assigns "heading ids + slugger per the design's row" to the page lane —
 * so the algorithm lands here, over the payload's own html, with row 14
 * (a)'s words as the spec: lowercase; non [L,M,N,-,_] runs → one `-`; trim
 * `-`; empty ⇒ `heading`; duplicates `-1`, `-2`, … in document order
 * (deterministic — A-002's rule). The pass is IDEMPOTENT: an id the
 * renderer already emitted (the design's mdcore seam, once a later lane
 * lands it) is kept untouched and still counts as used, so the two sites
 * coexist without a second model.
 */
function attachHeadingIds(root: HTMLElement): void {
  const headings = root.querySelectorAll<HTMLElement>(HEADING_SELECTOR);
  const used = new Set<string>();
  for (const heading of headings) {
    if (heading.id !== "") used.add(heading.id);
  }
  const counters = new Map<string, number>();
  for (const heading of headings) {
    if (heading.id !== "") continue; // the renderer's id wins (row 14 (a)'s seam)
    const base = slugifyHeading(heading.textContent ?? "");
    let count = counters.get(base) ?? 0;
    let id = base;
    while (used.has(id)) {
      count += 1;
      id = `${base}-${count}`;
    }
    counters.set(base, count);
    heading.id = id;
    used.add(id);
  }
}

/** Row 14 (b): the `#` corner control per heading — DS-010's placement
 *  family (hover-revealed, focus-persistent, plain `button`) but with EMPTY
 *  text content and a CSS `::before` glyph, so `Selection.toString()` never
 *  picks up a label (the reason this control departs from `.mv-copy`'s text
 *  labels). Attached post-swap beside `highlightCodeBlocks`; it moves with
 *  its heading through DS-025's move-only passes. */
function attachHeadingControls(root: HTMLElement): void {
  for (const heading of root.querySelectorAll<HTMLElement>(HEADING_SELECTOR)) {
    if (heading.id === "") continue; // no id ⇒ no anchor (post-FR-036: every heading has one)
    const control = document.createElement("button");
    control.type = "button";
    control.className = "mv-copy mv-copy-corner mv-copy-heading";
    control.dataset.mvCopy = "heading";
    control.setAttribute("aria-label", "Copy heading link");
    // Deliberately NO textContent — the glyph lives in the `::before`
    // (row 14 (b)'s selection-cleanliness pin).
    heading.appendChild(control);
  }
}

// ---------------------------------------------------------------------------
// O36 items 10 + 25 — the TOC pane (DS-029 (1)/(2)): a fixed left drawer,
// closed by default, one body attribute; element-view selection (FR-029's
// fixed variant — the Scope fence stays exactly shut for this consumer) and
// the id-based jump behind item 25's filter.
// ---------------------------------------------------------------------------

interface TocEntry {
  text: string;
  level: number;
  element: HTMLElement;
}

interface TocChrome {
  toggle: HTMLElement;
  filter: HTMLInputElement;
  list: HTMLElement;
}

let tocChrome: TocChrome | null = null;

/** The derived list — ELEMENT references, never ids: node references
 *  survive DS-025's move-only passes, so pagination never invalidates the
 *  pane. */
let tocEntries: TocEntry[] = [];

/** Row 10's derivation, run at present's post-swap phase: `h1..h6` →
 *  `{text, level, element}` in DOCUMENT order. This function reads no id
 *  and no slugger (row 10 pin (a): the ids that arrive for items 14/25 are
 *  deliberately not a dependency here). An empty list renders an EMPTY
 *  pane — never an error (FR-029) — and the empty view derives one too
 *  (row 23: "the TOC re-derives to an empty pane"). */
function deriveToc(root: HTMLElement): void {
  const chrome = tocChrome;
  if (chrome === null) return;
  const entries: TocEntry[] = [];
  if (!root.classList.contains("mv-empty")) {
    for (const element of root.querySelectorAll<HTMLElement>(HEADING_SELECTOR)) {
      entries.push({
        text: element.textContent ?? "",
        level: Number(element.tagName.slice(1)),
        element,
      });
    }
  }
  tocEntries = entries;
  renderTocList(chrome.filter.value);
}

/** Render the (filtered) list: one plain `button` per match, levels
 *  distinguishable by indent (FR-029's floor), case-insensitive substring
 *  filtering over the derived text (item 25's filter). The filter never
 *  mutates `tocEntries` — it re-renders, so the index a button carries is
 *  always the entry's document-order position. */
function renderTocList(query: string): void {
  const chrome = tocChrome;
  if (chrome === null) return;
  const needle = query.toLowerCase();
  const fragment = document.createDocumentFragment();
  for (let index = 0; index < tocEntries.length; index += 1) {
    const entry = tocEntries[index];
    if (needle !== "" && !entry.text.toLowerCase().includes(needle)) continue;
    const button = document.createElement("button");
    button.type = "button";
    button.className = "mv-toc-entry";
    button.dataset.mvTocIndex = String(index);
    button.style.paddingLeft = `${0.25 + (entry.level - 1) * 0.75}rem`;
    button.textContent = entry.text;
    fragment.appendChild(button);
  }
  chrome.list.replaceChildren(fragment);
}

/** The toggle (row 10): ONE body attribute drives BOTH the drawer's
 *  translate-in and `#mv-document`'s push (T-063's attribute-selector
 *  precedent — never `:has()` at Q-001's floors), closed by default so the
 *  default render and AC-024's static leg do not move. No menu entry exists
 *  for it (FR-017's enumeration stays complete). */
function toggleToc(): void {
  const chrome = tocChrome;
  if (chrome === null) return;
  const open = !document.body.hasAttribute("data-mv-toc");
  if (open) document.body.setAttribute("data-mv-toc", "");
  else document.body.removeAttribute("data-mv-toc");
  chrome.toggle.setAttribute("aria-expanded", String(open));
}

/** The drawer's close primitive (idempotent): Esc lands here, and a close
 *  of an already-closed panel is a no-op. The OWNER's ruling (2026-12-20):
 *  the panel sits below the menu bar, so the Contents toggle - the button
 *  that opens it - is always reachable and IS the close route; no close
 *  button rides the panel itself. */
function closeToc(): void {
  const chrome = tocChrome;
  if (chrome === null) return;
  if (!document.body.hasAttribute("data-mv-toc")) return;
  document.body.removeAttribute("data-mv-toc");
  chrome.toggle.setAttribute("aria-expanded", "false");
}

/** The drawer's Esc - its own capture-phase listener (the diagram
 *  viewer's seam rule: "while the overlay is open the press belongs to
 *  the overlay"), registered after the viewer's so the modal wins if
 *  both are open; the find bar and the fullscreen reflex never see this
 *  press. */
function onTocKeydown(event: KeyboardEvent): void {
  if (!document.body.hasAttribute("data-mv-toc")) return;
  if (event.key !== "Escape") return;
  closeToc();
  event.stopPropagation();
  event.preventDefault();
}

/** Choose a TOC entry — TWO paths to the same heading, each using the
 *  mechanism its requirement fixed (DS-029 (2)): the plain list selection
 *  stays ELEMENT-VIEW (FR-029's variant — never ids), while a choice made
 *  through item 25's filter jumps BY ID. */
function chooseTocEntry(button: HTMLElement, viaFilter: boolean): void {
  const index = Number(button.dataset.mvTocIndex);
  const entry: TocEntry | undefined = tocEntries[index];
  if (entry === undefined) return; // a stale index (the list re-derives): no jump
  if (viaFilter) {
    jumpToHeadingById(entry);
    return;
  }
  scrollToHeading(entry.element);
}

/** Row 25's jump: the id IS the mechanism (FR-036's consumer statement —
 *  the id-consumption half of the fence lift is used, not decorative; row
 *  25 pin (a)). A missing id (never, post-FR-036) falls back to the element
 *  scroll with ONE log line — no invented UI (Q-006). */
function jumpToHeadingById(entry: TocEntry): void {
  const id = entry.element.id;
  const target = id === "" ? null : document.getElementById(id);
  if (target === null) {
    console.log(
      `render-surface: go-to-heading - no element for id ${JSON.stringify(id)}, scrolling by element`,
    );
    scrollToHeading(entry.element);
    return;
  }
  scrollToHeading(target);
}

/** Element-view scrolling (FR-029's fixed variant) through find's own
 *  sticky-clearance helper (row 10's seam: "reusing find's
 *  `scrollByMargin(rect)` helper"), with DS-025's page-first rule riding
 *  along: in A4 the frame's rect is exact even while culled, so the frame
 *  scrolls in first (un-culling the heading's subtree) and — if the
 *  heading's own rect still has no geometry — the next frame lands on the
 *  real rectangle (find's in-between fallback, one frame, never a loop). */
function scrollToHeading(element: HTMLElement): void {
  const frame = element.closest<HTMLElement>(`#${ROOT_ID} > *`);
  if (frame instanceof HTMLElement && frame.classList.contains(PAGE_CLASS)) {
    scrollPageIntoView(frame);
  }
  const rect = element.getBoundingClientRect();
  if (rect.height > 0) {
    scrollToTopMargin(rect);
    return;
  }
  requestAnimationFrame(() => {
    const next = element.getBoundingClientRect();
    if (next.height > 0) scrollToTopMargin(next);
  });
}

/** The jump's landing rule (the owner: "when pressing e.g. characters, the
 *  characters is at the top!"): like a browser's fragment navigation, the
 *  target heading lands AT THE TOP of the reading area - just below the
 *  sticky top bar, measured at scroll time (never a constant). This is a
 *  different question from find's minimal-scroll helper: find steps
 *  through matches in place; a JUMP always presents its target from the
 *  top. */
function scrollToTopMargin(rect: DOMRect): void {
  const topBar = document.getElementById("mv-top");
  const top = (topBar instanceof HTMLElement ? topBar.offsetHeight : 0) + 8;
  window.scrollBy(0, rect.top - top);
}

// ---------------------------------------------------------------------------
// O36 item 9 — the A4 page-position control (DS-029 (3)): one
// `sheetAtLeadingEdge()` derivation from rects at three triggers (scroll,
// the paginator's pass, go-to), so the readout, the page keys and the
// scroll are coherent BY CONSTRUCTION (FR-019's flagged interplay with
// FR-028). Frontend-only: "the paginator already computes the sheets" —
// zero messages, zero capabilities.
// ---------------------------------------------------------------------------

interface PagePositionChrome {
  control: HTMLElement;
  input: HTMLInputElement;
  total: HTMLElement;
}

let pagePositionChrome: PagePositionChrome | null = null;

/** The `.mv-page` list the paginator built — direct children of the
 *  container, one layer (DS-025's page model; the sheets are runtime, so
 *  this reads the DOM and pins nothing). */
function pageSheets(root: HTMLElement): HTMLElement[] {
  const sheets: HTMLElement[] = [];
  for (const child of Array.from(root.children)) {
    if (child instanceof HTMLElement && child.classList.contains(PAGE_CLASS)) {
      sheets.push(child);
    }
  }
  return sheets;
}

/** DS-029 (3)'s ONE derivation of `n`: the sheet whose rect CONTAINS the
 *  viewport's leading edge — `top <= 0 < bottom`, correct under CSS `zoom`
 *  because rects and scroll offsets share the scaled space. `null` when the
 *  edge sits above the first sheet or inside the 10 px inter-sheet gap;
 *  `currentSheet` resolves those. */
function sheetAtLeadingEdge(sheets: HTMLElement[]): HTMLElement | null {
  for (const sheet of sheets) {
    const rect = sheet.getBoundingClientRect();
    if (rect.top <= 0 && rect.bottom > 0) return sheet;
  }
  return null;
}

/** The sheet the readout and the page keys treat as CURRENT: the
 *  leading-edge sheet, else the last sheet already passed (the gap case —
 *  the reader is still on that sheet's tail, so PageDown must advance from
 *  IT, not skip one), else the first sheet (top of document, where the
 *  sticky chrome keeps the first rect below 0). */
function currentSheet(sheets: HTMLElement[]): HTMLElement | null {
  const at = sheetAtLeadingEdge(sheets);
  if (at !== null) return at;
  let passed: HTMLElement | null = null;
  for (const sheet of sheets) {
    if (sheet.getBoundingClientRect().top <= 0) passed = sheet;
  }
  if (passed !== null) return passed;
  return sheets.length > 0 ? sheets[0] : null;
}

/** Row 9's visibility gate, both halves as the design spells them:
 *  `body[data-mv-a4]` ∩ NOT `mv-empty` — an A4 mode is active (the
 *  attribute `applyLayout` mirrors; the stylesheet's literal
 *  `body[data-mv-a4]` selector owns the Infinite absence in source) and a
 *  document is presented. This predicate drives the scroll scheduling; the
 *  stylesheet + `refresh`'s inline empty-gate own the actual visibility. */
function pagePositionActive(): boolean {
  const root = document.getElementById(ROOT_ID);
  return (
    document.body.dataset.mvA4 !== undefined &&
    root !== null &&
    !root.classList.contains("mv-empty")
  );
}

/** The ONE derivation function of row 9, called at row 9's three triggers:
 *  the scroll listener (rAF-coalesced through find's dedupe flag, above),
 *  the paginator's `onPass` hook, and go-to itself. `m` = the `.mv-page`
 *  count (content-derived, never pinned), `n` = `currentSheet`'s 1-based
 *  index — and while the input has FOCUS a scroll update never overwrites
 *  the user's typing (the derived value is written back on blur, the
 *  input's own listener), which is what keeps the oracle's "the readout
 *  SHALL read that number" true. The EMPTY gate lives here because CSS's
 *  attribute selector can only see `body[data-mv-a4]`, never `mv-empty` on
 *  a following sibling (`:has()` does not hold at Q-001's floors): the
 *  inline override hides the control without a document while the
 *  stylesheet owns the Infinite absence. */
function refreshPagePosition(): void {
  const chrome = pagePositionChrome;
  const root = document.getElementById(ROOT_ID);
  if (chrome === null || root === null) return;
  const empty = root.classList.contains("mv-empty");
  chrome.control.style.display = empty ? "none" : "";
  if (empty || document.body.dataset.mvA4 === undefined) return;
  const sheets = pageSheets(root);
  chrome.total.textContent = `/ ${sheets.length}`;
  if (document.activeElement === chrome.input) return; // never clobber typing
  const current = currentSheet(sheets);
  chrome.input.value = current === null ? "" : String(sheets.indexOf(current) + 1);
}

/** Go-to (row 9): Enter/change on the input CLAMPS to `1..m` — the clamp
 *  is this stage's pick over "visibly refused": one rule, no new error
 *  surface (FR-019 allows either) — then `scrollIntoView({block:"start"})`
 *  on that sheet; the scroll listener re-derives `n`, and the direct
 *  refresh beside it is row 9's third trigger, so the readout is true on
 *  the landing frame. */
function goToPage(): void {
  const chrome = pagePositionChrome;
  const root = document.getElementById(ROOT_ID);
  if (chrome === null || root === null) return;
  const sheets = pageSheets(root);
  if (sheets.length === 0) return;
  const requested = Math.round(Number(chrome.input.value));
  const page = Math.min(
    sheets.length,
    Math.max(1, Number.isFinite(requested) ? requested : 1),
  );
  sheets[page - 1].scrollIntoView({ block: "start" });
  refreshPagePosition();
}

// ---------------------------------------------------------------------------
// O36 item 15 — the content-hash position store (DS-029 (5)): the page's
// SECOND and LAST `localStorage` key (beside `zoom` — FR-025's five kinds,
// page half, and nothing else persists). The KEY is a digest of the
// presented content, never a path (requirements' correction: "CONTENT-HASH
// KEYED (not the path) or it becomes a flagged crossing"), the VALUE carries
// only `offset`/`max`/`layout`, and the whole store is zero messages, zero
// capabilities, no dependency, no new number.
// ---------------------------------------------------------------------------

const POSITIONS_STORAGE_KEY = "positions";

/** DS-029's disclosed storage BOUND (not a budget): 20 entries, evicted
 *  least-recently-written — the JSON object's string-key insertion order is
 *  the LRU order (16-char hex keys are never array indices, so order is
 *  preserved), and each write re-inserts its key at the recent end. */
const POSITION_RECORD_CAP = 20;

/** What the store holds — ONLY these three keys (row 15's store-shape pin:
 *  no path, no file name, no content — the key is a digest). */
interface StoredPosition {
  offset: number;
  max: number;
  layout: LayoutMode;
}

/** The presented document's digest — the store's READ/WRITE target; `null`
 *  while no document is presented (the empty and unreadable views write
 *  nothing: there is no reader position to remember). */
let positionHash: string | null = null;

/** The one-shot restore: set by present's read, cleared by whichever
 *  final-geometry point runs first (the post-present double-rAF in
 *  infinite, the first completed pagination pass in A4). */
let pendingRestore: StoredPosition | null = null;

let positionWriteScheduled = false;

/** FNV-1a 64-bit over the UTF-8 bytes → lowercase hex (16 chars).
 *  Hand-rolled in ~15 lines, no dependency, and deliberately NOT
 *  `crypto.subtle` (whose availability rides the origin-trust rules of the
 *  webview's custom protocol — Web Crypto is secure-context-gated); the
 *  algorithm is fixed by definition, so the key is stable across versions
 *  and machines. ONE function serves the lookup and the write — the digest
 *  "pair" row 15's pin names. */
// Limb arithmetic (four 16-bit limbs, intermediates < 2^25, exact in IEEE-754
// numbers) instead of per-byte BigInt allocation/mul/mask: bit-identical
// output to FNV-1a 64-bit (`cbf29ce484222325` basis, `0x100000001b3` =
// `2^40 + 435` prime), ~5-7x faster wall time on multi-megabyte documents
// (saves ~300 ms of main-thread CPU on a 14 MB present).
function fnv1a64(bytes: Uint8Array): string {
  let l0 = 0x2325;
  let l1 = 0x8422;
  let l2 = 0x9ce4;
  let l3 = 0xcbf2;
  for (let at = 0; at < bytes.length; at += 1) {
    const m0 = l0 ^ (bytes[at] ?? 0);
    const a0 = m0 * 435;
    const a1 = l1 * 435;
    const a2 = l2 * 435;
    const a3 = l3 * 435;
    const t1 = a1 + Math.floor(a0 / 65536);
    const t2 = a2 + Math.floor(t1 / 65536);
    // M << 40 = (M << 8) << 32: limb l0's shifted bits land in limbs 2 and 3,
    // limb l1's shifted bits land in limb 3 (l2/l3 shifts exceed 64 bits).
    const u2 = (t2 & 0xffff) + ((m0 << 8) & 0xffff);
    const u3 =
      ((a3 + Math.floor(t2 / 65536)) & 0xffff) +
      (m0 >>> 8) +
      ((l1 << 8) & 0xffff) +
      Math.floor(u2 / 65536);
    l0 = a0 & 0xffff;
    l1 = t1 & 0xffff;
    l2 = u2 & 0xffff;
    l3 = u3 & 0xffff;
  }
  const hi = l3 * 65536 + l2;
  const lo = l1 * 65536 + l0;
  return (hi >>> 0).toString(16).padStart(8, "0") + (lo >>> 0).toString(16).padStart(8, "0");
}

/** One encoder instance reused per present (UTF-8 output identical). */
const positionEncoder = new TextEncoder();

/** A record this app wrote: exactly `offset`/`max`/`layout`, finite
 *  numbers, layout on the wire vocabulary — anything else is OFF THE SHAPE
 *  and is DROPPED with one log line (the `restoreZoom` precedent: the
 *  default with one log line, never a partial or guessed repair). */
function isStoredPosition(value: unknown): value is StoredPosition {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const record = value as Record<string, unknown>;
  const keys = Object.keys(record);
  const shape =
    keys.length === 3 &&
    keys.every((key) => key === "offset" || key === "max" || key === "layout");
  return (
    shape &&
    typeof record.offset === "number" &&
    Number.isFinite(record.offset) &&
    typeof record.max === "number" &&
    Number.isFinite(record.max) &&
    (record.layout === "infinite" ||
      record.layout === "a4_portrait" ||
      record.layout === "a4_landscape")
  );
}

/** Read the store: parse the `positions` key, keep only records this app
 *  wrote (one log line per dropped record), fail-soft on an unavailable or
 *  unparseable store (the `restoreZoom` failure row). */
function readPositions(): Record<string, StoredPosition> {
  let raw: string | null;
  try {
    raw = window.localStorage.getItem(POSITIONS_STORAGE_KEY);
  } catch (error) {
    console.log("render-surface: positions not read (localStorage unavailable):", error);
    return {};
  }
  if (raw === null) return {};
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    console.log("render-surface: stored positions are not JSON - reading none");
    return {};
  }
  if (typeof parsed !== "object" || parsed === null || Array.isArray(parsed)) {
    console.log("render-surface: stored positions are off the record shape - reading none");
    return {};
  }
  const store: Record<string, StoredPosition> = {};
  for (const [key, value] of Object.entries(parsed as Record<string, unknown>)) {
    if (isStoredPosition(value)) {
      store[key] = value;
    } else {
      console.log(
        `render-surface: dropped a position record this app did not write (${JSON.stringify(key)})`,
      );
    }
  }
  return store;
}

/** The layout label the record carries — the wire vocabulary, the same
 *  end-to-end strings `applyLayout` writes (infinite = attribute absent). */
function currentLayout(root: HTMLElement): LayoutMode {
  const layout = root.dataset.layout;
  if (layout === "a4_portrait" || layout === "a4_landscape") return layout;
  return "infinite";
}

/** Present-time READ (row 15): digest the presented html → look the record
 *  up → miss ⇒ TOP ("a stale position from an older version of a file can
 *  never misplace the reader"), hit ⇒ the one-shot pending restore. */
function beginDocumentPosition(html: string): void {
  positionHash = fnv1a64(positionEncoder.encode(html));
  const stored = readPositions()[positionHash];
  if (stored === undefined) {
    pendingRestore = null;
    window.scrollTo(0, 0);
    return;
  }
  pendingRestore = stored;
}

/** The final write for the document being LEFT (close and unreadable both
 *  pass through here): it lands at the reader's REAL pre-swap position, and
 *  clearing the target right after means the empty/error view's own clamped
 *  scroll can never overwrite the record — row 15's "a normal quit, a
 *  switch, a close and a mode flip all fire scroll/anchor events that land
 *  the write", with the value the reader actually left behind. */
function flushDocumentPosition(): void {
  if (positionHash === null) return;
  writeDocumentPosition();
  positionHash = null;
  pendingRestore = null;
}

/** The scroll write, coalesced to at most ONE `localStorage` write per
 *  animation frame — the dirty-flag pattern the overlay redraw already
 *  uses (no timer, no interval, no new number). The disclosed exposure is
 *  design's own: a hard kill can lose the frame in flight. */
function markPositionDirty(): void {
  if (positionHash === null || positionWriteScheduled) return;
  positionWriteScheduled = true;
  window.requestAnimationFrame(() => {
    positionWriteScheduled = false;
    writeDocumentPosition();
  });
}

function writeDocumentPosition(): void {
  const hash = positionHash;
  if (hash === null) return;
  const root = document.getElementById(ROOT_ID);
  if (root === null || root.classList.contains("mv-empty")) return;
  const store = readPositions();
  // Re-insertion moves this document to the most-recent end, so the
  // eviction below removes the LEAST-recently-written key at the cap.
  delete store[hash];
  store[hash] = {
    offset: window.scrollY,
    max: document.documentElement.scrollHeight,
    layout: currentLayout(root),
  };
  const keys = Object.keys(store);
  while (keys.length > POSITION_RECORD_CAP) {
    const evicted = keys.shift();
    if (evicted === undefined) break;
    delete store[evicted];
  }
  try {
    window.localStorage.setItem(POSITIONS_STORAGE_KEY, JSON.stringify(store));
  } catch (error) {
    console.log("render-surface: position not stored (localStorage unavailable):", error);
  }
}

/** The one-shot restore — armed at BOTH final-geometry points (the
 *  post-present double-rAF in infinite, `onPass` in A4; whichever runs
 *  first clears the flag, so a re-split can never race it). Same layout ⇒
 *  the EXACT stored offset; a different layout ⇒ proportional
 *  (`offset / max` × the new span — the record carries the span it was
 *  measured against for exactly this reason). */
function applyPendingRestore(): void {
  const pending = pendingRestore;
  if (pending === null) return;
  pendingRestore = null;
  const root = document.getElementById(ROOT_ID);
  const layout = root === null ? "infinite" : currentLayout(root);
  const span = document.documentElement.scrollHeight;
  const target =
    layout === pending.layout
      ? pending.offset
      : pending.max > 0
        ? (pending.offset / pending.max) * span
        : 0;
  window.scrollTo(0, target);
}

// ---------------------------------------------------------------------------
// O36 item 6, BRANCH B — the frontend context menu (FR-013(i)'s guarantee:
// right-click reaches a menu from which Copy and Select All WORK, whichever
// side carries it). Branch A (the ENGINE's default menu) is the shipped
// default today and needs no code; the probe decides which ships.
// ---------------------------------------------------------------------------

/** Row 6's branch switch - SHIPPED ON by the owner's decree (2026-12-13,
 *  DS-035 (b)): the engine's default menu items ("save link as", "more
 *  tools", "open link in new window") are inert or wrong for a viewer, so
 *  branch B - the viewer's own page-side menu - replaces the engine's menu
 *  over the rendered document. The probe's original question ("which menu
 *  carries the guarantee") is superseded by the owner's word; the constant
 *  stays the ONE switch, so the branch mechanics are unchanged. */
const VIEWER_CONTEXT_MENU: boolean = true;

let contextMenuElement: HTMLElement | null = null;
/** AR-7 (FR-044): the marked link the menu was opened over - its href
 *  bytes, remembered between the context-menu event and the row's click
 *  (the swap navigates the tab-marker form with the encoded target
 *  unchanged). Null = the menu opened over non-link text: no link row. */
let contextLinkHref: string | null = null;

function onDocumentContextMenu(event: MouseEvent): void {
  if (!VIEWER_CONTEXT_MENU) return; // branch A: the engine's own menu shows
  const target = event.target;
  if (!(target instanceof Element)) return;
  if (target.closest(`#${ROOT_ID}`) === null) return; // over the document only
  // AR-7 (FR-044): the link row joins the menu ONLY over a marked link -
  // the tab swap needs the marker href; non-marked anchors get no row.
  const link = target.closest<HTMLAnchorElement>("a[href]");
  const href = link === null ? null : link.getAttribute("href");
  contextLinkHref =
    href !== null && href.startsWith("/__mv_open/?h=") ? href : null;
  const linkRow = document.querySelector<HTMLButtonElement>(
    '#mv-context button[data-mv-context="open-link-tab"]',
  );
  if (linkRow !== null) linkRow.hidden = contextLinkHref === null;
  // How every engine suppresses its own menu (DOM `contextmenu`
  // cancelation), plus the page-side menu: a positioned `<div>` with plain
  // `button`s Copy and Select All, closed by click-away and Escape, both
  // actions page-side, no crossing (row 6 branch B).
  event.preventDefault();
  openContextMenu(event.clientX, event.clientY);
}

function openContextMenu(x: number, y: number): void {
  const menu = contextMenuElement;
  if (menu === null) return;
  menu.hidden = false;
  // Clamp inside the viewport so every entry stays reachable.
  const left = Math.max(0, Math.min(x, window.innerWidth - menu.offsetWidth));
  const top = Math.max(0, Math.min(y, window.innerHeight - menu.offsetHeight));
  menu.style.left = `${left}px`;
  menu.style.top = `${top}px`;
  menu.querySelector<HTMLButtonElement>("button")?.focus(); // keyboard-operable by construction
}

function closeContextMenu(): void {
  const menu = contextMenuElement;
  if (menu !== null) menu.hidden = true;
}

/** Branch B's Escape — its OWN capture-phase listener (row 6's wording, "so
 *  it does not fight item 2's rule"): while the menu is open the press
 *  belongs to the menu — close and consume, so the same keydown never also
 *  closes the find bar (seam 2) or reaches the fullscreen reflex (seam 3). */
function onContextMenuKeydown(event: KeyboardEvent): void {
  const menu = contextMenuElement;
  if (menu === null || menu.hidden) return;
  if (event.key !== "Escape") return;
  closeContextMenu();
  event.stopPropagation();
  event.preventDefault();
}

function runContextMenuAction(action: string): void {
  // Both actions reuse the ONE implementations the menu actions use (row 6:
  // "both page-side, no crossing") — they are page controls, so row 22 (d)'s
  // "only through applyViewAction" claim stands for the SHELL route.
  if (action === "copy-text") {
    copySelectionFromAction();
    return;
  }
  if (action === "select-all") {
    selectAllInDocument();
    return;
  }
  if (action === "open-link-tab") {
    // AR-7 (FR-044): the marker channel's second form - the path prefix
    // swaps, the encoded target rides unchanged; the shell resolves against
    // the held document and enters run_open (FR-002's dedupe: an
    // already-open target activates its tab - never a duplicate).
    if (contextLinkHref !== null && contextLinkHref.startsWith("/__mv_open/?h=")) {
      window.location.href =
        `/__mv_open_tab/?h=${contextLinkHref.slice("/__mv_open/?h=".length)}`;
    }
    contextLinkHref = null;
    return;
  }
  console.log(`render-surface: unknown context-menu action ${JSON.stringify(action)}`);
}

// ---------------------------------------------------------------------------
// P1 item 2 - the DIAGRAM VIEWER (zoom/pan). The established lightbox
// pattern (a modal stage holding the figure, wheel-zoom toward the cursor,
// drag-pan, Esc/scrim to close - the drawio/Typora preview family; C-009's
// research step recorded: `panzoom` and `medium-zoom` exist and are
// established, but the modal shell is ours either way and the transform
// math is elementary, so NO dependency joins the bundle for it). The
// figure is a CLONE of the rendered SVG - the document's own figure keeps
// its copy corners and its pixels untouched; the clone is chrome state,
// nothing crosses (no message, no capability), and a skin flip closes it
// (`onSystemColorSchemeChange`) because its pixels are the old theme's.
// ---------------------------------------------------------------------------

let viewerScale = 1;
let viewerX = 0;
let viewerY = 0;
let viewerDrag: { id: number; x: number; y: number } | null = null;

function diagramViewerParts(): {
  viewer: HTMLElement;
  stage: HTMLElement;
  figure: HTMLElement;
} | null {
  const viewer = document.getElementById("mv-diagram-viewer");
  const stage = viewer?.querySelector<HTMLElement>(".mv-diagram-stage") ?? null;
  const figure = viewer?.querySelector<HTMLElement>(".mv-diagram-figure") ?? null;
  if (viewer === null || stage === null || figure === null) return null;
  return { viewer, stage, figure };
}

function applyViewerTransform(figure: HTMLElement): void {
  figure.style.transform =
    `translate(${viewerX}px, ${viewerY}px) scale(${viewerScale})`;
}

/** Fit the figure to the stage, centered, never upscaled past 1:1 (a small
 *  diagram does not get blurry) - the one fit path (open + reset share it). */
function fitViewerFigure(
  parts: { stage: HTMLElement; figure: HTMLElement },
  box: { w: number; h: number },
): void {
  const fit = Math.min(
    parts.stage.clientWidth / box.w,
    parts.stage.clientHeight / box.h,
    1,
  );
  viewerScale = fit;
  viewerX = (parts.stage.clientWidth - box.w * fit) / 2;
  viewerY = (parts.stage.clientHeight - box.h * fit) / 2;
  applyViewerTransform(parts.figure);
}

/** Open the viewer on one rendered diagram: the figure CLONE is pinned to
 *  its viewBox size (deterministic, whatever the document's CSS scaled it
 *  to on screen - the clone is vector, so every zoom step stays crisp). */
function openDiagramViewer(slot: HTMLElement): void {
  const parts = diagramViewerParts();
  const svg = slot.querySelector("svg");
  if (parts === null || svg === null) return;
  const vb =
    svg.viewBox && svg.viewBox.baseVal && svg.viewBox.baseVal.width > 0
      ? svg.viewBox.baseVal
      : null;
  const rect = svg.getBoundingClientRect();
  const box = { w: vb ? vb.width : rect.width, h: vb ? vb.height : rect.height };
  const clone = svg.cloneNode(true) as SVGSVGElement;
  clone.setAttribute("width", String(box.w));
  clone.setAttribute("height", String(box.h));
  clone.style.setProperty("max-width", "none");
  parts.figure.replaceChildren(clone);
  parts.viewer.hidden = false;
  fitViewerFigure(parts, box);
}

function closeDiagramViewer(): void {
  const parts = diagramViewerParts();
  if (parts === null || parts.viewer.hidden) return;
  parts.viewer.hidden = true;
  parts.figure.replaceChildren();
  viewerDrag = null;
}

/** Wheel = zoom toward the cursor (the lightbox convention): the scale
 *  factor is exponential (a smooth, unit-independent step), the translate
 *  adjusts so the point under the cursor stays put. `stopPropagation`
 *  keeps the page-zoom's Ctrl+wheel arm from acting behind the modal. */
function onViewerWheel(event: WheelEvent): void {
  const parts = diagramViewerParts();
  if (parts === null || parts.viewer.hidden) return;
  event.preventDefault();
  event.stopPropagation();
  const factor = Math.exp(-event.deltaY * 0.0015);
  const next = Math.min(Math.max(viewerScale * factor, 0.1), 12);
  const rect = parts.stage.getBoundingClientRect();
  const cx = event.clientX - rect.left;
  const cy = event.clientY - rect.top;
  viewerX = cx - (cx - viewerX) * (next / viewerScale);
  viewerY = cy - (cy - viewerY) * (next / viewerScale);
  viewerScale = next;
  applyViewerTransform(parts.figure);
}

/** Drag = pan (pointer capture keeps the drag alive outside the stage).
 *  The close button and the hint never start a drag. */
function onViewerPointerDown(event: PointerEvent): void {
  if (event.button !== 0) return;
  const parts = diagramViewerParts();
  if (parts === null || parts.viewer.hidden) return;
  if ((event.target instanceof Element) && event.target.closest("button") !== null) return;
  viewerDrag = { id: event.pointerId, x: event.clientX, y: event.clientY };
  parts.stage.setPointerCapture(event.pointerId);
}

function onViewerPointerMove(event: PointerEvent): void {
  const drag = viewerDrag;
  if (drag === null || event.pointerId !== drag.id) return;
  const parts = diagramViewerParts();
  if (parts === null) return;
  viewerX += event.clientX - drag.x;
  viewerY += event.clientY - drag.y;
  drag.x = event.clientX;
  drag.y = event.clientY;
  applyViewerTransform(parts.figure);
}

function onViewerPointerUp(event: PointerEvent): void {
  const drag = viewerDrag;
  if (drag === null || event.pointerId !== drag.id) return;
  viewerDrag = null;
  const parts = diagramViewerParts();
  parts?.stage.releasePointerCapture(event.pointerId);
}

/** Double-click = back to fit (the lightbox convention's reset). */
function onViewerDoubleClick(): void {
  const parts = diagramViewerParts();
  if (parts === null || parts.viewer.hidden) return;
  const svg = parts.figure.querySelector("svg");
  if (svg === null) return;
  const vb =
    svg.viewBox && svg.viewBox.baseVal && svg.viewBox.baseVal.width > 0
      ? svg.viewBox.baseVal
      : null;
  const rect = svg.getBoundingClientRect();
  fitViewerFigure(parts, {
    w: vb ? vb.width : rect.width,
    h: vb ? vb.height : rect.height,
  });
}

/** The scrim half of the close routes: a click ON THE STAGE ITSELF (not
 *  the figure riding on it) closes; `detail >= 2` is the double-click's
 *  second click - the reset owns it, never the close. */
function onViewerStageClick(event: MouseEvent): void {
  const parts = diagramViewerParts();
  if (parts === null || parts.viewer.hidden) return;
  if (event.target !== parts.stage) return;
  if (event.detail >= 2) return;
  closeDiagramViewer();
}

/** The viewer's Escape - its own capture-phase listener (the context
 *  menu's own seam rule: "while the overlay is open the press belongs to
 *  the overlay"), so the same keydown never also closes the find bar or
 *  reaches the fullscreen reflex behind the modal. */
function onViewerKeydown(event: KeyboardEvent): void {
  const parts = diagramViewerParts();
  if (parts === null || parts.viewer.hidden) return;
  if (event.key !== "Escape") return;
  closeDiagramViewer();
  event.stopPropagation();
  event.preventDefault();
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

/** The O36 chrome, mounted beside `mountFindChrome` by the SAME rule (DS-029:
 *  "static markup, wired at module load"): the TOC pane's toggle + filter,
 *  the A4 n/m control's input, and branch B's context menu. The delegated
 *  *clicks* (toggle, TOC entries, context buttons, the heading/diagram copy
 *  controls) all ride `onDocumentClick`; only the input events that
 *  delegation cannot see are attached here. Every missing element is a
 *  shipped-mismatch: logged where it happens, that one affordance stays
 *  unwired, everything else keeps working (the `mountFindChrome` precedent). */
function mountPageChrome(): void {
  const tocToggle = document.getElementById("mv-toc-toggle");
  const tocFilter = document.getElementById("mv-toc-filter");
  const tocList = document.getElementById("mv-toc-list");
  if (
    tocToggle instanceof HTMLElement &&
    tocFilter instanceof HTMLInputElement &&
    tocList instanceof HTMLElement
  ) {
    tocChrome = { toggle: tocToggle, filter: tocFilter, list: tocList };
    tocFilter.addEventListener("input", () => renderTocList(tocFilter.value));
    tocFilter.addEventListener("keydown", (event) => {
      // Item 25: Enter takes the FIRST match of the active filter (the id
      // path); with no filter it takes the first entry, which is the plain
      // list's element-view path.
      if (event.key !== "Enter") return;
      event.preventDefault();
      const first = tocList.querySelector<HTMLElement>(".mv-toc-entry");
      if (first !== null) {
        chooseTocEntry(first, tocFilter.value !== "");
      }
    });
  } else {
    console.error("render-surface: TOC chrome missing from index.html — TOC unwired");
  }

  const pagePos = document.getElementById("mv-pagepos");
  const pageInput = document.getElementById("mv-pagepos-input");
  const pageTotal = document.getElementById("mv-pagepos-total");
  if (
    pagePos instanceof HTMLElement &&
    pageInput instanceof HTMLInputElement &&
    pageTotal instanceof HTMLElement
  ) {
    pagePositionChrome = { control: pagePos, input: pageInput, total: pageTotal };
    pageInput.addEventListener("keydown", (event) => {
      if (event.key !== "Enter") return;
      event.preventDefault(); // go-to on Enter (row 9), clamped inside
      goToPage();
    });
    pageInput.addEventListener("change", goToPage);
    // "the derived value is written back on blur" (row 9): the readout
    // never overwrites typing, and blur restores the derived truth.
    pageInput.addEventListener("blur", () => refreshPagePosition());
  } else {
    console.error("render-surface: page-position chrome missing from index.html — n/m unwired");
  }

  const menu = document.getElementById("mv-context");
  if (menu instanceof HTMLElement) {
    contextMenuElement = menu;
    // Branch B's own CAPTURE-phase Escape (row 6's wording): while the menu
    // is open the press is consumed here, before the document-level seam 2
    // ever sees it.
    document.addEventListener("keydown", onContextMenuKeydown, true);
  } else {
    console.error("render-surface: context menu missing from index.html — branch B unwired");
  }
}

/** Row 23's module-load SNAPSHOT of the initial children — taken when the
 *  module self-mounts (evaluating this module is what lets bridge import
 *  `present`, so this provably runs before the bridge's first `present`
 *  can), so the empty re-present re-CLONES it and index.html keeps its
 *  launch-time empty state byte-for-byte — no markup literal ever
 *  duplicates it (row 23 pin (d)). */
let emptyStateSnapshot: Node[] = [];

function captureEmptyState(): void {
  const root = document.getElementById(ROOT_ID);
  if (root === null) return; // present's own guard logs the mismatch
  emptyStateSnapshot = Array.from(root.childNodes, (node) => node.cloneNode(true));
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

  // Row 6 branch B's menu buttons act first; every other click is the
  // click-away that closes an open menu (design: "closed by click-away and
  // by Escape").
  const contextControl = target.closest<HTMLElement>("[data-mv-context]");
  if (contextControl !== null) {
    runContextMenuAction(contextControl.dataset.mvContext ?? "");
    closeContextMenu();
    return;
  }
  // FR-045's same-page half (the owner's live report on the EnterpriseAI
  // docs): a fragment-only link jumps IN THE PAGE through the TOC's
  // paginator-aware scroll - the browser's own fragment navigation is
  // nondeterministic here (the shell cancels what it delivers; culled A4
  // sheets have no geometry for the native jump). preventDefault keeps the
  // webview out of it entirely; the id is the author's own anchor text.
  const fragmentLink = target.closest<HTMLAnchorElement>("a[href^='#']");
  if (fragmentLink !== null) {
    event.preventDefault();
    const raw = fragmentLink.getAttribute("href") ?? "#";
    let id: string;
    try {
      id = raw.length > 1 ? decodeURIComponent(raw.slice(1)) : "";
    } catch {
      id = raw.slice(1); // malformed percent-encoding: the raw bytes, verbatim
    }
    if (id === "") {
      window.scrollTo({ top: 0 });
      return;
    }
    const destination =
      document.getElementById(id) ?? findSlugTolerantAnchor(id);
    if (destination === null) {
      console.log(
        `render-surface: fragment link - no element for id ${JSON.stringify(id)}`,
      );
      return;
    }
    scrollToHeading(destination);
    return;
  }
  closeContextMenu();

  const findControl = target.closest<HTMLElement>("[data-mv-find]");
  if (findControl !== null) {
    if (findControl.dataset.mvFind === "prev") moveCurrent(-1);
    else if (findControl.dataset.mvFind === "next") moveCurrent(1);
    else if (findControl.dataset.mvFind === "close") closeFind();
    return;
  }

  // The TOC toggle (row 10) and its entries (rows 10/25) - the delegated
  // click handling joins this handler's family (row 9's seam wording).
  // The toggle IS the close route (the owner's ruling: the panel sits
  // below the menu bar, so the button that opens it always reaches it).
  const tocToggle = target.closest("[data-mv-toc-toggle]");
  if (tocToggle !== null) {
    toggleToc();
    return;
  }
  const tocEntry = target.closest<HTMLElement>("[data-mv-toc-index]");
  if (tocEntry !== null) {
    const chrome = tocChrome;
    // Item 25's split: a choice made while the FILTER is active jumps BY ID
    // (the id is its mechanism); the plain list selection stays
    // element-view (FR-029's fixed variant).
    chooseTocEntry(tocEntry, chrome !== null && chrome.filter.value !== "");
    return;
  }

  const copyControl = target.closest<HTMLElement>("[data-mv-copy]");
  if (copyControl !== null) {
    const copyKind = copyControl.dataset.mvCopy;
    if (copyKind === "heading") {
      copyHeadingLink(copyControl); // item 14
      return;
    }
    if (copyKind === "source") {
      copyMermaidSource(copyControl); // item 26
      return;
    }
    void copyFrom(copyControl);
    return;
  }

  // P1 item 2: a click on a rendered diagram opens the zoom/pan viewer -
  // the established lightbox gesture. The copy corners above own their
  // clicks (they return first), a selection drag opens nothing (the
  // browser's own selection wins), and the figure's own pixels stay
  // untouched (the viewer CLONES the SVG - the document keeps its figure,
  // its corners and its geometry).
  const diagram = target.closest<HTMLElement>('div[data-mv-kind="mermaid"]');
  if (diagram !== null && diagram.querySelector("svg") !== null) {
    const selection = window.getSelection();
    if (selection === null || selection.isCollapsed) {
      openDiagramViewer(diagram);
      return;
    }
  }
}

mountFindChrome();
mountPageChrome();
// O47 (FR-045/AR-8): the navigation buttons - page controls emitting the
// SAME field-less messages the chords emit (one primitive, three routes;
// the bridge forwards mv:nav-* via its DS-007 listeners). Mounted at module
// load beside the other chrome (design C5's mounting rule); a missing
// button is a shipped-mismatch log, never an invention.
{
  const nav = document.getElementById("mv-nav-back");
  const fwd = document.getElementById("mv-nav-forward");
  const reload = document.getElementById("mv-nav-reload");
  nav?.addEventListener("click", () =>
    document.dispatchEvent(new CustomEvent("mv:nav-back")),
  );
  fwd?.addEventListener("click", () =>
    document.dispatchEvent(new CustomEvent("mv:nav-forward")),
  );
  reload?.addEventListener("click", () =>
    document.dispatchEvent(new CustomEvent("mv:nav-reload")),
  );
  if (nav === null || fwd === null || reload === null) {
    console.error("render-surface: navbar buttons missing from index.html - navigation unwired");
  }
}
captureEmptyState();
// DS-025's find integration, pushed into the paginator (it imports nothing,
// so this module wires its half here): every COMPLETED pass either drops the
// find state — the text-split case, W7 step 6 exactly as `present()` does it
// (O(1), the next invocation rebuilds) — or, ordinary, redraws the overlay
// against the moved content's NEW rectangles on the next frame
// (`PaginatorState.epoch`'s discipline: a stale indication cannot outlive a
// reflow). The pass is ALSO row 9's second trigger (the n/m derivation
// re-reads the new sheet list) and, in A4, DS-029 (5)'s second
// final-geometry point (the pending position restore, exactly once).
setPaginationHooks({
  onPass: (result) => {
    if (result.textSplit) {
      invalidateFind();
    } else if (findState.open) scheduleOverlayRedraw();
    applyPendingRestore();
    refreshPagePosition();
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
// P1's browser-parity keys (AR-10's family): the Ctrl+Tab cycle (its own
// arm - `Tab` is claimed by no other keydown handler) and the link gesture
// pair (Ctrl/Cmd+click on `click`, middle-click on `auxclick` - the modern
// non-primary-button event, which never collides with `click`). All three
// merge into the existing marker/CustomEvent seams - no new crossing.
document.addEventListener("keydown", onTabCycleKeydown);
document.addEventListener("click", onLinkGestureClick);
document.addEventListener("auxclick", onDocumentAuxClick);
// P1 item 2 (the diagram viewer): its capture-phase Escape (the context
// menu's seam rule - while the overlay is open the press belongs to it)
// plus the stage's own wheel/pointer/dblclick arms on the static markup.
document.addEventListener("keydown", onViewerKeydown, true);
// The Contents drawer's Esc (the owner's no-reachable-close report): its
// own capture-phase arm, registered AFTER the viewer's so the modal wins
// if both are open - the same "while the overlay is open the press belongs
// to the overlay" seam rule.
document.addEventListener("keydown", onTocKeydown, true);
// The left panel's exact top (the owner's 2026-12-20 ruling: the Contents
// bar is a PANEL below the bars, never an overlay over them): the bars
// grow (nav buttons, tab rows, find), so the height is OBSERVED, never a
// constant - the rule the jump landing follows, generalized to the panel.
// ResizeObserver is the established API; it feeds the CSS variable the
// panel's `top` reads.
{
  const topBar = document.getElementById("mv-top");
  if (topBar !== null) {
    const publishTopBarHeight = (): void => {
      document.documentElement.style.setProperty(
        "--mv-top-height",
        `${topBar.offsetHeight}px`,
      );
    };
    publishTopBarHeight();
    new ResizeObserver(publishTopBarHeight).observe(topBar);
  }
}
{
  const parts = diagramViewerParts();
  parts?.stage.addEventListener("wheel", onViewerWheel, { passive: false });
  parts?.stage.addEventListener("pointerdown", onViewerPointerDown);
  parts?.stage.addEventListener("pointermove", onViewerPointerMove);
  parts?.stage.addEventListener("pointerup", onViewerPointerUp);
  parts?.stage.addEventListener("pointercancel", onViewerPointerUp);
  parts?.stage.addEventListener("click", onViewerStageClick);
  parts?.stage.addEventListener("dblclick", onViewerDoubleClick);
  parts?.viewer
    .querySelector<HTMLButtonElement>("button")
    ?.addEventListener("click", closeDiagramViewer);
}
// O36 item 6, branch B: the delegated `contextmenu` listener (row 6's seam,
// "beside `onDocumentClick`") — with `VIEWER_CONTEXT_MENU` false (the
// shipped default) it is a pass-through and the ENGINE's menu shows.
document.addEventListener("contextmenu", onDocumentContextMenu);
window.addEventListener("scroll", onScrollRedraw, { passive: true });
// DS-030 (4) (O36 item 7): Ctrl/Cmd+wheel through the ONE page-side zoom
// system — `{passive: false}` so `preventDefault()` can run (row 7 pin (a)),
// then the SAME clamped, persisted step the chords run (one event = one
// step; the design's documented 100-unit accumulation fallback ships only if
// a target's probe shows it bursts). Plain wheel never reaches here (the
// guard returns untouched, so scrolling is untouched). Registered in
// render-surface's module-load listener block exactly as row 7's seam says -
// no shell involvement, and this stays the only PAGE-level `wheel` handler
// in `frontend/` (row 7 pin (b)) - the diagram viewer's modal wheel arm
// (P1 item 2, 2026-12-20) is scoped to its own stage and stops propagation
// before this arm can see it.
window.addEventListener(
  "wheel",
  (event) => {
    if (!event.ctrlKey && !event.metaKey) return; // plain wheel scrolls, untouched
    event.preventDefault();
    stepZoom(event.deltaY < 0 ? 1 : -1);
  },
  { passive: false },
);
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

// The launch default: mermaid no longer initializes at launch - P0's lazy
// load (ensureMermaid) injects and initializes the engine on the FIRST
// diagram, so a document without diagrams never parses the 2.6 MB engine
// (the owner's roadmap: "fast to launch"). KaTeX and highlight.js stay
// launch-loaded (small, and math/code are the common case).
