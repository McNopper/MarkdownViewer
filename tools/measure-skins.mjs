/* global WebSocket */
// ============================================================================
// tools/measure-skins.mjs - T-016 (test-system) AC2 measurement harness.
//
// SCOPE AFTER T-031 (honest narrowing - this tool does NOT drive selections):
// the skin selector moved into the native View menu (T-026, FR-017/W12) -
// the header's button row, its DOM hooks and its pressed state are GONE from
// the frontend, and the shell-side choice (main.rs: Window::set_theme)
// crosses no message, runs no eval and leaves no DOM hook, so a skin
// selection is unreachable over CDP by construction. What this tool still
// automates is exactly the legs whose LOGIC survives without a control:
//   1. launch default = system; OS preference emulated dark (requirements'
//      own oracle language: "with the OS color preference emulated as dark")
//      -> document surface dark with light text
//   2. live OS flip while selection = system (at launch nothing is pinned -
//      W9 step 1: no theme key, no storage read - so the matchMedia listener
//      leg runs headlessly right after launch, with the document displayed)
//   3. relaunch -> starts in system (the launch default) plus
//      localStorage/sessionStorage emptiness as the persistence probe
//      (the "not remembered" HALF needs a prior explicit choice - manual M5)
//   4. per-surface observed colors (FR-014's scope list + DS-012's surfaces:
//      document background/text, chrome, find bar, figure canvas, code block)
//      - the skin control is native menu chrome now, so no page control
//      surface exists to probe
//   5. DS-012 figure-canvas contrast: computed with the WCAG 2.1 relative
//      luminance formula from the ACTUAL colors (figure canvas + the rendered
//      mermaid SVG's own text/stroke colors). DS-012 states NO numeric ratio
//      (design.md's homes table: "contrast is the observable; no new number")
//      - so the number is measured and reported without a doc-side bound.
//
// ---------------------------------------------------------------------------
// RETIRED LEGS -> THE MANUAL PROCEDURE (owner-run). Native View-menu legs are
// outside CDP (no DOM node, no message, no eval hook - W12 steps 3-4 run
// shell-side), so option (a) retargeting is impossible for them; they are
// retired here and performed by the owner with the mouse. EXE:
// target\release\MarkdownViewer.exe (run the release build first), fixture
// e.g. fixtures\mermaid.md. Observe surfaces the way this tool does
// (document background/text, chrome, find bar) plus the menu's check mark.
//   M1. Launch with the fixture. Open View with the mouse: it lists exactly
//       Dark, Bright, System with System checked (the launch default), and
//       the window header shows no skin button row. [AC-022]
//   M2. View -> Bright (mouse click): the surface switches to bright's light
//       colors with dark text while the document stays displayed (h1 still
//       there), and the View mark moves to Bright. [AC-019 runtime switch /
//       AC-022]
//   M3. View -> Dark: dark surface again, mark moves to Dark. [AC-019]
//   M4. With Dark chosen, flip the OS color preference: the surface STAYS
//       dark (the explicit choice wins); then View -> System: the surface
//       follows the OS preference again. [AC-019 explicit-wins + live-follow]
//   M5. With Dark chosen: quit, relaunch: the application starts in System
//       with the mark back on System and no stored preference (the choice
//       was not remembered). [AC-019 not-remembered / AC-022]
// These five steps are also T-020's owner-run skins observation; the same
// block is posted there as one comment. Nothing here is ever agent-run: the
// owner executes each step at their own timing (no popups rule).
//
// Method notes: colors are getComputedStyle of the live page (static claims
// about the CSS variable sets are thereby checked in the real engine, not by
// reading the stylesheet). Screenshots (CDP Page.captureScreenshot) accompany
// each state as visual evidence. Contrast math implemented here (no deps).
//
// Usage: node tools/measure-skins.mjs [--out FILE] [--port N]
// ============================================================================
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import http from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout as createTimer } from "node:timers";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO = dirname(HERE);
const EXE = join(REPO, "target", "release", "MarkdownViewer.exe");
const FIXTURE = join(REPO, "fixtures", "mermaid.md");
const CLOSE_WINDOW_PS1 = join(HERE, "close-window.ps1");

function argValue(flag, fallback) {
  const index = process.argv.indexOf(flag);
  return index >= 0 && process.argv[index + 1] ? process.argv[index + 1] : fallback;
}

const OUT = argValue("--out", join(tmpdir(), "T-016-skins.json"));
const SHOT_DIR = argValue("--shots", join(tmpdir(), "T-016-skin-shots"));
const PORT = Number(argValue("--port", "9500"));

// --------------------------------------------------------------------------
// CDP plumbing (same shape as measure-perf.mjs).
// --------------------------------------------------------------------------

function getJson(url, timeoutMs = 1500) {
  return new Promise((resolve, reject) => {
    const req = http.get(url, (res) => {
      let data = "";
      res.on("data", (chunk) => {
        data += chunk;
      });
      res.on("end", () => {
        try {
          resolve(JSON.parse(data));
        } catch (error) {
          reject(error);
        }
      });
    });
    req.on("error", reject);
    req.setTimeout(timeoutMs, () => {
      req.destroy(new Error("cdp http timeout"));
    });
  });
}

async function findPageTarget(port, child, timeoutMs = 30000) {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    if (child && child.exitCode !== null) {
      throw new Error(`app process exited with ${child.exitCode} before its CDP target appeared`);
    }
    try {
      const list = await getJson(`http://127.0.0.1:${port}/json/list`);
      const page = list.find((target) => target.type === "page" && target.webSocketDebuggerUrl);
      if (page) return page;
    } catch {
      /* not up yet */
    }
    if (Date.now() > deadline) throw new Error(`no CDP page target on ${port}`);
    await delay(5);
  }
}

class Cdp {
  static async connect(wsUrl) {
    const ws = new WebSocket(wsUrl);
    await new Promise((resolve, reject) => {
      ws.addEventListener("open", resolve, { once: true });
      ws.addEventListener("error", reject, { once: true });
    });
    return new Cdp(ws);
  }

  constructor(ws) {
    this.ws = ws;
    this.nextId = 1;
    this.pending = new Map();
    ws.addEventListener("message", (event) => {
      void this.onMessage(event);
    });
  }

  async onMessage(event) {
    const raw = typeof event.data === "string" ? event.data : await event.data.text();
    const message = JSON.parse(raw);
    const waiter = this.pending.get(message.id);
    if (!waiter) return;
    this.pending.delete(message.id);
    if (message.error) waiter.reject(new Error(`${message.error.message}`));
    else waiter.resolve(message.result);
  }

  send(method, params = {}) {
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.ws.send(JSON.stringify({ id, method, params }));
      createTimer(() => {
        if (this.pending.has(id)) {
          this.pending.delete(id);
          reject(new Error(`CDP ${method} timed out`));
        }
      }, 15000).unref();
    });
  }

  close() {
    try {
      this.ws.close();
    } catch {
      /* gone with the process */
    }
  }
}

async function evaluate(cdp, expression) {
  const response = await cdp.send("Runtime.evaluate", { expression, returnByValue: true });
  if (response.exceptionDetails) {
    throw new Error(`evaluate failed: ${JSON.stringify(response.exceptionDetails)}`);
  }
  return response.result.value;
}

function killStrayInstances() {
  spawnSync("taskkill", ["/IM", "MarkdownViewer.exe", "/F"], { windowsHide: true });
}

function strayInstanceCount() {
  const result = spawnSync("tasklist", ["/FI", "IMAGENAME eq MarkdownViewer.exe", "/NH"], {
    windowsHide: true,
    encoding: "utf8",
  });
  return (result.stdout ?? "").includes("MarkdownViewer.exe") ? 1 : 0;
}

async function waitForCleanStart(maxMs = 20000) {
  killStrayInstances();
  const deadline = Date.now() + maxMs;
  while (Date.now() < deadline) {
    if (strayInstanceCount() === 0) {
      await delay(1500);
      if (strayInstanceCount() === 0) return true;
    }
    await delay(250);
  }
  return false;
}

// The machine's REAL Windows app-theme preference (read-only probe) so the
// report can distinguish the emulated OS preference from the real one.
function realOsAppsTheme() {
  const result = spawnSync(
    "powershell",
    ["-NoProfile", "-Command", "(Get-ItemProperty 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize' -Name AppsUseLightTheme -ErrorAction SilentlyContinue).AppsUseLightTheme"],
    { windowsHide: true, encoding: "utf8" },
  );
  const value = (result.stdout ?? "").trim();
  if (value === "") return "unreadable";
  return value === "1" ? "light" : "dark";
}

function closeWindowGracefully(pid) {
  const result = spawnSync(
    "powershell",
    ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", CLOSE_WINDOW_PS1, "-ProcessId", String(pid), "-TimeoutSec", "8"],
    { windowsHide: true, encoding: "utf8" },
  );
  return { output: `${result.stdout ?? ""}${result.stderr ?? ""}`.trim(), status: result.status };
}

function launch(port) {
  const env = { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` };
  return spawn(EXE, [FIXTURE], { env, stdio: "ignore", windowsHide: false });
}

async function setScheme(cdp, value) {
  await cdp.send("Emulation.setEmulatedMedia", {
    features: [{ name: "prefers-color-scheme", value }],
  });
}

async function screenshot(cdp, name) {
  const shot = await cdp.send("Page.captureScreenshot", { format: "png" });
  const file = join(SHOT_DIR, `${name}.png`);
  writeFileSync(file, Buffer.from(shot.data, "base64"));
  return file;
}

// --------------------------------------------------------------------------
// The surface probe: computed colors of FR-014's scope + DS-012's canvas.
// --------------------------------------------------------------------------

const SURFACE_PROBE = `(() => {
  const cs = (selector, props) => {
    const el = document.querySelector(selector);
    if (!el) return { missing: true };
    const style = getComputedStyle(el);
    const out = {};
    for (const prop of props) out[prop] = style.getPropertyValue(prop);
    return out;
  };
  const root = getComputedStyle(document.documentElement);
  const diagram = document.querySelector('div[data-mv-kind="mermaid"]');
  let diagramPaint = null;
  if (diagram) {
    const svg = diagram.querySelector("svg");
    const collect = (sel) =>
      [...document.querySelectorAll(sel)]
        .map((el) => getComputedStyle(el).fill)
        .filter((value) => value && value !== "none")
        .slice(0, 6);
    diagramPaint = {
      nodeFills: collect('div[data-mv-kind="mermaid"] rect'),
      textFills: collect('div[data-mv-kind="mermaid"] text, div[data-mv-kind="mermaid"] span'),
      pathStrokes: [...document.querySelectorAll('div[data-mv-kind="mermaid"] path')]
        .map((el) => getComputedStyle(el).stroke)
        .filter((value) => value && value !== "none")
        .slice(0, 4),
      hasSvg: svg !== null,
    };
  }
  return {
    dataSkin: document.documentElement.dataset.skin,
    colorScheme: root.getPropertyValue("color-scheme"),
    documentPresented: !document.getElementById("mv-document").classList.contains("mv-empty"),
    h1: document.querySelector("#mv-document h1")?.textContent ?? null,
    surfaces: {
      documentSurface: cs("#mv-document", ["background-color", "color"]),
      body: cs("body", ["background-color", "color"]),
      chrome: cs("#mv-chrome", ["background-color", "color", "border-bottom-color"]),
      // no control surface probed (T-031): the skin selector is native View
      // menu chrome now - the frontend carries no control to read colors from.
      findBar: cs("#mv-find", ["background-color", "color", "border-color"]),
      findQuery: cs("#mv-find-query", ["background-color", "color"]),
      figureCanvas: cs('div[data-mv-kind="mermaid"]', ["background-color"]),
      codeBlock: cs("#mv-document pre", ["background-color", "color"]),
    },
    cssVars: {
      figureCanvas: root.getPropertyValue("--mv-figure-canvas").trim(),
      bg: root.getPropertyValue("--mv-bg").trim(),
      text: root.getPropertyValue("--mv-text").trim(),
    },
    diagramPaint,
    storage: {
      local: Object.keys(localStorage),
      session: Object.keys(sessionStorage),
    },
  };
})()`;

async function snapshot(cdp, label) {
  return { label, ...(await evaluate(cdp, SURFACE_PROBE)) };
}

// --------------------------------------------------------------------------
// WCAG 2.1 contrast math (implemented here - no dependencies).
// --------------------------------------------------------------------------

function parseRgb(value) {
  const match = /rgba?\((\d+),\s*(\d+),\s*(\d+)/.exec(value ?? "");
  if (!match) return null;
  return [Number(match[1]), Number(match[2]), Number(match[3])];
}

function hexToRgb(hex) {
  const clean = hex.replace("#", "");
  if (clean.length !== 6) return null;
  return [
    Number.parseInt(clean.slice(0, 2), 16),
    Number.parseInt(clean.slice(2, 4), 16),
    Number.parseInt(clean.slice(4, 6), 16),
  ];
}

function luminance([r, g, b]) {
  const channel = (value) => {
    const v = value / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
}

function contrastRatio(a, b) {
  const la = luminance(a);
  const lb = luminance(b);
  const [hi, lo] = la >= lb ? [la, lb] : [lb, la];
  return Math.round(((hi + 0.05) / (lo + 0.05)) * 100) / 100;
}

// --------------------------------------------------------------------------

async function waitPresented(cdp, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    const state = await evaluate(
      cdp,
      `(() => { const d = document.getElementById("mv-document");
        if (!d || d.classList.contains("mv-empty")) return 1;
        if (d.querySelector("[data-mv-kind]:empty")) return 2;
        return 3; })()`,
    );
    if (state >= 3) return;
    if (Date.now() > deadline) throw new Error(`document not presented within ${timeoutMs} ms`);
    await delay(50);
  }
}

async function pressF5(cdp) {
  for (const type of ["rawKeyDown", "keyUp"]) {
    await cdp.send("Input.dispatchKeyEvent", {
      type,
      key: "F5",
      code: "F5",
      windowsVirtualKeyCode: 114,
      nativeVirtualKeyCode: 114,
    });
  }
}

async function pressFindChord(cdp) {
  for (const type of ["rawKeyDown", "keyUp"]) {
    await cdp.send("Input.dispatchKeyEvent", {
      type,
      key: "f",
      code: "KeyF",
      modifiers: 2,
      windowsVirtualKeyCode: 70,
      nativeVirtualKeyCode: 70,
    });
  }
}

async function main() {
  if (!existsSync(EXE)) throw new Error(`missing ${EXE} - run the release build first`);
  killStrayInstances();
  await delay(500);

  const results = {
    ticket: "T-016",
    ac: "AC2 skins (AC-019 / FR-014 / DS-012)",
    method: "live app + CDP; prefers-color-scheme emulated at the CDP layer (requirements' oracle wording); colors = getComputedStyle of the real page; screenshots per state",
    scope: "T-031 narrowing: launch/system/OS-flip/relaunch + color reads only. Skin SELECTION is native View menu (T-026/FR-017) - unreachable over CDP - so its legs are the owner-run manual procedure M1-M5 in this file's header, not run by this script.",
    realOsAppsTheme: realOsAppsTheme(),
    bounds: {
      ds012StatedRatio: null,
      ds012Source:
        "docs/design.md homes table: 'The figure-canvas rule (DS-012) holding across skins | visual/fixture review ... (contrast is the observable; no new number)' - DS-012 states no numeric ratio",
    },
    shots: [],
    states: [],
    checks: [],
    manualLegs: [
      "AC-019 runtime switches bright/dark/system (snapshot per switch) - retired from CDP: native View menu, manual procedure M2/M3 in the header",
      "AC-019 explicit-choice-wins (dark selected + OS flip stays dark) - retired from CDP: requires a selection, manual procedure M4 in the header",
      "AC-019 not-remembered half (a prior explicit choice, then relaunch in system) - manual procedure M5 in the header; this script's relaunch leg covers only the launch default + empty storage",
      "AC-022 menu contents + mark movement + header-has-no-row - manual procedure M1/M2 in the header (owner-run observation of the native menu)",
    ],
  };
  mkdirSync(SHOT_DIR, { recursive: true });

  const child = launch(PORT);
  const target = await findPageTarget(PORT, child);
  results.attachedPreNavigation = target.url === "about:blank";
  const cdp = await Cdp.connect(target.webSocketDebuggerUrl);
  // OS preference dark BEFORE the page scripts run (attach lands on
  // about:blank, before the tauri.localhost navigation).
  await setScheme(cdp, "dark");
  await cdp.send("Runtime.enable");
  await cdp.send("Page.enable");

  // Wait for the chrome mount (render-surface applies the launch skin).
  const mountDeadline = Date.now() + 15000;
  for (;;) {
    const skin = await evaluate(cdp, "document.documentElement.dataset.skin ?? null");
    if (skin !== null) break;
    if (Date.now() > mountDeadline) throw new Error("skin attribute never mounted");
    await delay(50);
  }
  results.states.push(await snapshot(cdp, "launch (OS dark emulated)"));
  results.shots.push(await screenshot(cdp, "01-launch-system-os-dark"));

  // The cold-launch payload loss (AC-010's finding) leaves the empty view;
  // recover with F5 so AC-019's legs run WITH the document displayed, as
  // the requirement's scenario presumes. Recorded, not hidden.
  const presented = await evaluate(cdp, "document.getElementById('mv-document').classList.contains('mv-empty')");
  results.emptyViewAtLaunch = presented;
  if (presented) {
    await pressF5(cdp);
    await waitPresented(cdp, 15000);
    results.recoveredWithF5 = true;
  }
  await pressFindChord(cdp); // find bar open for the whole observation sequence
  await delay(150);

  // --- AC-019 leg 1 check: launch (OS dark emulated) = dark surface + light text.
  results.checks.push({ check: "launch (OS dark emulated) = dark surface + light text", observed: results.states.at(-1).surfaces.body });

  // --- AC-019 legs 2/3 (runtime switches) + the explicit-choice leg are
  // RETIRED from CDP here (T-031): the selector is the native View menu and
  // nothing in the page can click it - owner-run manual procedure M2/M3/M4 in
  // this file's header (posted to T-020). What survives without a control is
  // the media-query listener: at launch NOTHING is pinned (W9 step 1), so
  // selection = system and the live OS-flip legs run headlessly right here,
  // with the document displayed.

  // --- AC-019 live OS flip while selection = system (launch state, unpinned).
  await setScheme(cdp, "light");
  await delay(250);
  results.states.push(await snapshot(cdp, "live OS flip -> light, selection=system"));
  results.shots.push(await screenshot(cdp, "02-system-follows-os-light"));
  await setScheme(cdp, "dark");
  await delay(250);
  results.states.push(await snapshot(cdp, "live OS flip -> dark, selection=system"));

  // --- Relaunch-not-remembered: no explicit selection is reachable headlessly,
  // so this leg proves what it can honestly prove - a fresh session starts in
  // system (the launch default) and carries no stored preference. The "after
  // an explicit choice" HALF is manual procedure M5 in the header.
  const beforeQuit = await snapshot(cdp, "before quit (launch state: system, unpinned)");
  results.states.push(beforeQuit);
  cdp.close();
  const closed = closeWindowGracefully(child.pid);
  results.closeBeforeRelaunch = closed;
  const cleanBetween = await waitForCleanStart();
  results.cleanBeforeRelaunch = cleanBetween;

  const child2 = launch(PORT + 1);
  const target2 = await findPageTarget(PORT + 1, child2);
  const cdp2 = await Cdp.connect(target2.webSocketDebuggerUrl);
  await setScheme(cdp2, "dark");
  await cdp2.send("Runtime.enable");
  await cdp2.send("Page.enable");
  const mountDeadline2 = Date.now() + 15000;
  for (;;) {
    const skin = await evaluate(cdp2, "document.documentElement.dataset.skin ?? null");
    if (skin !== null) break;
    if (Date.now() > mountDeadline2) throw new Error("skin attribute never mounted on relaunch");
    await delay(50);
  }
  results.states.push(await snapshot(cdp2, "relaunch (OS dark emulated) - must be system"));
  results.shots.push(await screenshot(cdp2, "03-relaunch-system"));
  results.relaunchCheck = await evaluate(
    cdp2,
    `JSON.stringify({
      dataSkin: document.documentElement.dataset.skin,
      localStorageKeys: Object.keys(localStorage),
      sessionStorageKeys: Object.keys(sessionStorage),
    })`,
  );
  cdp2.close();
  results.closeAfterRelaunch = closeWindowGracefully(child2.pid);
  await delay(1000);
  killStrayInstances();

  // --- DS-012 figure-canvas contrast from the observed state set.
  const canvas = hexToRgb("#f6f8fa"); // read back from cssVars of the snapshots
  const canvasFromCss = results.states[0].cssVars.figureCanvas;
  const canvasRgb = hexToRgb(canvasFromCss) ?? canvas;
  const diagram = results.states.find((state) => state.diagramPaint)?.diagramPaint ?? null;
  const contrasts = [];
  if (diagram) {
    for (const fill of [...(diagram.nodeFills ?? []), ...(diagram.textFills ?? [])]) {
      const rgb = parseRgb(fill);
      if (rgb) contrasts.push({ against: fill, ratio: contrastRatio(canvasRgb, rgb) });
    }
    for (const stroke of diagram.pathStrokes ?? []) {
      const rgb = parseRgb(stroke);
      if (rgb) contrasts.push({ against: `stroke ${stroke}`, ratio: contrastRatio(canvasRgb, rgb) });
    }
  }
  results.ds012 = {
    canvasCssVariable: canvasFromCss,
    canvasRgb,
    figureCanvasIdenticalAcrossStates: new Set(
      results.states.map((state) => state.surfaces.figureCanvas?.["background-color"] ?? "missing"),
    ).size,
    selectionStatesNote: "the observed states differ by OS flip + relaunch only - skin SELECTION states are owner-run (manual procedure M2-M5 in the header), so 'identical across states' here means across the emulated OS flips and the relaunch",
    diagramTextOrFillContrasts: contrasts,
    formula: "WCAG 2.1 relative luminance, ratio = (Lmax+0.05)/(Lmin+0.05)",
    referenceNote: "external reference only (not a doc claim): WCAG 2.1 AA wants >= 4.5:1 for normal text, >= 3:1 for large text / UI",
  };

  // Document-surface text contrast per skin (informational, FR-014's oracle).
  results.textContrasts = results.states.map((state) => {
    const bg = parseRgb(state.surfaces.body["background-color"]);
    const fg = parseRgb(state.surfaces.body.color);
    return { label: state.label, bodyBg: state.surfaces.body["background-color"], bodyColor: state.surfaces.body.color, ratio: bg && fg ? contrastRatio(bg, fg) : null };
  });

  writeFileSync(OUT, `${JSON.stringify(results, null, 2)}\n`);

  console.log("== AC-019 surface snapshots (computed colors of the live app) ==");
  for (const state of results.states) {
    const s = state.surfaces;
    console.log(
      `  [${state.label}] data-skin=${state.dataSkin} presented=${state.documentPresented} h1="${state.h1}"`,
    );
    console.log(
      `      body bg=${s.body["background-color"]} color=${s.body.color} | chrome bg=${s.chrome["background-color"]}`,
    );
    console.log(
      `      findBar bg=${s.findBar["background-color"]} | figureCanvas bg=${s.figureCanvas["background-color"]} (var ${state.cssVars.figureCanvas})`,
    );
  }
  console.log("\n== relaunch-not-remembered (launch default half) ==");
  console.log(`  ${results.relaunchCheck}`);
  console.log("\n== retired from CDP - owner-run manual procedure (header M1-M5) ==");
  for (const leg of results.manualLegs) console.log(`  - ${leg}`);
  console.log("\n== DS-012 figure-canvas contrast (computed, WCAG 2.1) ==");
  console.log(`  canvas=${results.ds012.canvasCssVariable} identical-across-states distinct-values=${results.ds012.figureCanvasIdenticalAcrossStates}`);
  for (const item of results.ds012.diagramTextOrFillContrasts) {
    console.log(`  canvas vs ${item.against}: ${item.ratio}:1`);
  }
  console.log("\n== document body text contrast per state (informational) ==");
  for (const row of results.textContrasts) {
    console.log(`  ${row.label}: ${row.bodyColor} on ${row.bodyBg} = ${row.ratio}:1`);
  }
  console.log(`\nshots: ${SHOT_DIR}\nfull results: ${OUT}`);
}

main().catch((error) => {
  console.error(`measure-skins FAILED: ${error.stack ?? error}`);
  process.exit(1);
});
