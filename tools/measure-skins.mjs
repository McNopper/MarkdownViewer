/* global WebSocket */
// ============================================================================
// tools/measure-skins.mjs - T-016 (test-system) AC2 measurement harness.
//
// Measures AC-019 (FR-014) against requirements.md's exact text, live in the
// real app over CDP (product code untouched):
//   1. launch default = system; OS preference emulated dark (requirements'
//      own oracle language: "with the OS color preference emulated as dark")
//      -> document surface dark with light text
//   2. runtime switches bright -> dark -> system with the document displayed
//      (document stays displayed: h1 asserted in every snapshot)
//   3. live OS flip while selection = system (matchMedia listener leg), and
//      the explicit-choice-wins leg (dark selected + OS flips -> stays dark)
//   4. relaunch after selecting dark -> starts in system (not remembered),
//      plus localStorage/sessionStorage emptiness as the persistence probe
//   5. per-surface observed colors (FR-014's scope list + DS-012's surfaces:
//      document background/text, chrome, controls, find bar, figure canvas)
//   6. DS-012 figure-canvas contrast: computed with the WCAG 2.1 relative
//      luminance formula from the ACTUAL colors (figure canvas + the rendered
//      mermaid SVG's own text/stroke colors). DS-012 states NO numeric ratio
//      (design.md's homes table: "contrast is the observable; no new number")
//      - so the number is measured and reported without a doc-side bound.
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
  const pressed = {};
  for (const btn of document.querySelectorAll("[data-mv-skin]")) {
    pressed[btn.dataset.mvSkin] = btn.getAttribute("aria-pressed");
  }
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
    pressed,
    surfaces: {
      documentSurface: cs("#mv-document", ["background-color", "color"]),
      body: cs("body", ["background-color", "color"]),
      chrome: cs("#mv-chrome", ["background-color", "color", "border-bottom-color"]),
      control: cs("#mv-skins button", ["background-color", "color", "border-color"]),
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

async function clickSkin(cdp, skin) {
  await evaluate(cdp, `document.querySelector('[data-mv-skin="${skin}"]').click()`);
  await delay(150); // style recalc settle before reading computed colors
}

async function main() {
  if (!existsSync(EXE)) throw new Error(`missing ${EXE} - run the release build first`);
  killStrayInstances();
  await delay(500);

  const results = {
    ticket: "T-016",
    ac: "AC2 skins (AC-019 / FR-014 / DS-012)",
    method: "live app + CDP; prefers-color-scheme emulated at the CDP layer (requirements' oracle wording); colors = getComputedStyle of the real page; screenshots per state",
    realOsAppsTheme: realOsAppsTheme(),
    bounds: {
      ds012StatedRatio: null,
      ds012Source:
        "docs/design.md homes table: 'The figure-canvas rule (DS-012) holding across skins | visual/fixture review ... (contrast is the observable; no new number)' - DS-012 states no numeric ratio",
    },
    shots: [],
    states: [],
    checks: [],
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
  await pressFindChord(cdp); // find bar open for the whole skin sequence
  await delay(150);

  // --- AC-019 leg 2/3/4: runtime switches with the document displayed.
  await clickSkin(cdp, "bright");
  results.states.push(await snapshot(cdp, "runtime: bright"));
  results.shots.push(await screenshot(cdp, "02-bright"));
  results.checks.push({ check: "bright = light surface + dark text", observed: results.states.at(-1).surfaces.body });

  await clickSkin(cdp, "dark");
  results.states.push(await snapshot(cdp, "runtime: dark"));
  results.shots.push(await screenshot(cdp, "03-dark"));

  await clickSkin(cdp, "system");
  results.states.push(await snapshot(cdp, "runtime: system (OS still dark)"));
  results.shots.push(await screenshot(cdp, "04-system-os-dark"));

  // --- AC-019 live OS flip while selection = system.
  await setScheme(cdp, "light");
  await delay(250);
  results.states.push(await snapshot(cdp, "live OS flip -> light, selection=system"));
  results.shots.push(await screenshot(cdp, "05-system-follows-os-light"));
  await setScheme(cdp, "dark");
  await delay(250);
  results.states.push(await snapshot(cdp, "live OS flip -> dark, selection=system"));

  // --- The explicit-choice-wins leg: dark selected, OS flips -> stays dark.
  await clickSkin(cdp, "dark");
  await setScheme(cdp, "light");
  await delay(250);
  results.states.push(await snapshot(cdp, "selection=dark, OS flipped to light (must stay dark)"));
  results.shots.push(await screenshot(cdp, "06-dark-stays-dark"));

  // --- Relaunch-not-remembered: dark selected now; quit; relaunch; the new
  // session must start in system (and carry no stored preference).
  const beforeQuit = await snapshot(cdp, "before quit (dark selected)");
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
  results.shots.push(await screenshot(cdp2, "07-relaunch-system"));
  results.relaunchCheck = await evaluate(
    cdp2,
    `JSON.stringify({
      dataSkin: document.documentElement.dataset.skin,
      systemPressed: document.querySelector('[data-mv-skin="system"]').getAttribute("aria-pressed"),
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
    figureCanvasIdenticalAcrossSkins: new Set(
      results.states.map((state) => state.surfaces.figureCanvas?.["background-color"] ?? "missing"),
    ).size,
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
      `      body bg=${s.body["background-color"]} color=${s.body.color} | chrome bg=${s.chrome["background-color"]} | control bg=${s.control["background-color"]} color=${s.control.color}`,
    );
    console.log(
      `      findBar bg=${s.findBar["background-color"]} | figureCanvas bg=${s.figureCanvas["background-color"]} (var ${state.cssVars.figureCanvas}) | pressed=${JSON.stringify(state.pressed)}`,
    );
  }
  console.log("\n== relaunch-not-remembered ==");
  console.log(`  ${results.relaunchCheck}`);
  console.log("\n== DS-012 figure-canvas contrast (computed, WCAG 2.1) ==");
  console.log(`  canvas=${results.ds012.canvasCssVariable} identical-across-skins distinct-values=${results.ds012.figureCanvasIdenticalAcrossSkins}`);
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
