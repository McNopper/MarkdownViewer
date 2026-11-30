/* global WebSocket */
// ============================================================================
// tools/measure-perf.mjs - T-016 (test-system) AC1 measurement harness.
//
// What this measures, on THIS machine, against the numbers in docs/
// requirements.md (read-only there; findings are reported, never tuned):
//
//   AC-010 / NFR-PERF-001  cold process launch with the 1 MB fixture ->
//                          first fully rendered view <= 2000 ms
//   AC-011 / NFR-PERF-002  file changed on disk (watch trigger) and manual
//                          re-open (F5 trigger) on a displayed 100 KB
//                          document -> refreshed view painted <= 300 ms,
//                          the watcher's 100 ms trailing debounce counted
//                          INSIDE the budget (system.md's SW-004 decision)
//   search present (AC-017 non-regression clause) - every run below is on
//                          the build that contains the O8 find feature, and
//                          an informational find-open/first-query number is
//                          recorded (no stated bound for find itself)
//
// Method (stated up front so the numbers are interpretable):
//   - The app is launched with WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=
//     --remote-debugging-port=<port>; the harness attaches to the real app
//     over the Chrome DevTools Protocol. The product code is untouched.
//   - Clock: every timestamp is the OS wall clock (Date.now()), taken either
//     in the harness process (file write, key dispatch, process spawn) or in
//     the app's page via Runtime.evaluate / an in-page MutationObserver.
//     Page-vs-harness clock skew is measured and reported each session.
//   - "Refreshed view painted" (AC-011): the in-page observer stamps
//     tDom = Date.now() at the childList mutation that IS present()'s
//     one-shot DOM swap, then stamps tRaf1/tRaf2 around two
//     requestAnimationFrame callbacks - the frame containing the new pixels
//     paints between tRaf1 and tRaf2. The REPORTED value is tRaf2 - write
//     start (the conservative upper edge: paint has definitely happened by
//     then). tDom is reported beside it. Measurement precision does not
//     depend on any polling cadence: the stamps are taken in-page.
//   - "First fully rendered view" (AC-010): harness stamps t0 = Date.now()
//     immediately before Process spawn, then polls the real page (every
//     20 ms after CDP attach) until the document is presented AND every
//     mdcore placeholder ([data-mv-kind]:empty) has resolved to KaTeX/mermaid
//     output or its badge. Detection slack <= one poll interval + one frame
//     (stated per run); if the state is already complete at the first poll,
//     the run is reported as an UPPER BOUND instead of a point value.
//     A run that never presents within the 10 s observation window is
//     recorded as a MISS (never silently dropped) and is followed by one
//     F5-recovery probe, so the evidence separates a lost first payload
//     from a slow pipeline (the recovery leg uses the same open pipeline).
//   - n and warm/cold are stated per item in the output. "Cold launch" is
//     the requirement's own definition: a fresh process with no instance
//     running. Run 1 also has a cold OS file cache; runs 2+ are cache-warm.
//
// Usage:  node tools/measure-perf.mjs [--out FILE] [--cold-runs N]
//                                     [--refresh-runs N] [--f5-runs N]
//         (defaults write to %TEMP%/T-016-perf.json)
// ============================================================================
import { spawn, spawnSync } from "node:child_process";
import { existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import http from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout as createTimer } from "node:timers";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO = dirname(HERE);
const EXE = join(REPO, "target", "release", "MarkdownViewer.exe");
const FIXTURE_1MB = join(REPO, "fixtures", "1mb.md");
const FIXTURE_100KB = join(REPO, "fixtures", "100kb.md");
const SCRATCH_100KB = join(REPO, "fixtures", "t016-refresh-100kb.md");
const CLOSE_WINDOW_PS1 = join(HERE, "close-window.ps1");

const BOUND_PERF_001_MS = 2000;
const BOUND_PERF_002_MS = 300;

function argValue(flag, fallback) {
  const index = process.argv.indexOf(flag);
  return index >= 0 && process.argv[index + 1] ? process.argv[index + 1] : fallback;
}

const OUT = argValue("--out", join(tmpdir(), "T-016-perf.json"));
const COLD_RUNS = Number(argValue("--cold-runs", "5"));
const REFRESH_RUNS = Number(argValue("--refresh-runs", "10"));
const F5_RUNS = Number(argValue("--f5-runs", "5"));
const PORT_BASE = Number(argValue("--port-base", "9400"));

// --------------------------------------------------------------------------
// CDP plumbing (no product code touched; the page is observed, not changed,
// apart from the measurement observer and the real input events below).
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
      throw new Error(`app process exited with ${child.exitCode} before its CDP target appeared (single-instance forward or crash)`);
    }
    try {
      const list = await getJson(`http://127.0.0.1:${port}/json/list`);
      const page = list.find((target) => target.type === "page" && target.webSocketDebuggerUrl);
      if (page) return { target: page, foundAt: Date.now() };
    } catch {
      /* target list not up yet - keep polling */
    }
    if (Date.now() > deadline) throw new Error(`no CDP page target on port ${port} within ${timeoutMs} ms`);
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
      /* already gone with the browser process */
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

// --------------------------------------------------------------------------
// App lifecycle helpers.
// --------------------------------------------------------------------------

function killStrayInstances() {
  spawnSync("taskkill", ["/IM", "MarkdownViewer.exe", "/F"], { windowsHide: true });
}

function strayInstanceCount() {
  const result = spawnSync("tasklist", ["/FI", "IMAGENAME eq MarkdownViewer.exe", "/NH"], {
    windowsHide: true,
    encoding: "utf8",
  });
  const output = result.stdout ?? "";
  return output.includes("MarkdownViewer.exe") ? 1 : 0;
}

// Between runs the machine must be clean: a lingering instance would swallow
// the next launch through the single-instance forward (and a lingering
// WebView2 profile lock made early runs' navigation crawl - observed on this
// reference machine, which is why this wait exists).
async function waitForCleanStart(maxMs = 20000) {
  killStrayInstances();
  const deadline = Date.now() + maxMs;
  while (Date.now() < deadline) {
    if (strayInstanceCount() === 0) {
      await delay(1500); // WebView2 child teardown window
      if (strayInstanceCount() === 0) return true;
    }
    await delay(250);
  }
  return false;
}

function closeWindowGracefully(pid) {
  const result = spawnSync(
    "powershell",
    ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", CLOSE_WINDOW_PS1, "-ProcessId", String(pid), "-TimeoutSec", "8"],
    { windowsHide: true, encoding: "utf8" },
  );
  return { output: `${result.stdout ?? ""}${result.stderr ?? ""}`.trim(), status: result.status };
}

function launch(docPath, port) {
  const env = {
    ...process.env,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
  };
  return spawn(EXE, [docPath], { env, stdio: "ignore", windowsHide: false });
}

// Page states: 0 = no page, 1 = page but mv-empty (no document), 2 = document
// presented but a mdcore placeholder is unresolved, 3 = fully rendered
// (document presented and every placeholder resolved to output or badge).
const RENDER_STATE = `(() => {
  const d = document.getElementById("mv-document");
  if (!d) return 0;
  if (d.classList.contains("mv-empty")) return 1;
  if (d.querySelector("[data-mv-kind]:empty")) return 2;
  return 3;
})()`;

async function pollRenderState(cdp, deadlineMs, onTick) {
  const deadline = Date.now() + deadlineMs;
  let sawSwap = null;
  for (;;) {
    const state = await evaluate(cdp, RENDER_STATE);
    const now = Date.now();
    if (onTick) onTick(state, now);
    if (sawSwap === null && state >= 2) sawSwap = now;
    if (state >= 3) return { fullyRenderedAt: now, swapAt: sawSwap ?? now };
    if (Date.now() > deadline) throw new Error(`document did not reach state 3 within ${deadlineMs} ms (last state ${state})`);
    await delay(20);
  }
}

// --------------------------------------------------------------------------
// AC-010: cold launch with the 1 MB fixture.
// --------------------------------------------------------------------------

async function runCold(index, port) {
  const cleanBefore = await waitForCleanStart();

  const t0 = Date.now();
  const child = launch(FIXTURE_1MB, port);
  const { target, foundAt } = await findPageTarget(port, child);
  const tTarget = foundAt;
  const cdp = await Cdp.connect(target.webSocketDebuggerUrl);
  const tAttach = Date.now();

  const pageNow = await evaluate(cdp, "Date.now()");
  const skewMs = Date.now() - pageNow;
  const timeOrigin = await evaluate(cdp, "performance.timeOrigin");

  const first = await evaluate(cdp, RENDER_STATE);
  let rendered;
  let upperBoundOnly = false;
  let firstRenderMissed = false;
  let recovery = null;
  if (first >= 3) {
    upperBoundOnly = true;
    rendered = { fullyRenderedAt: Date.now(), swapAt: tAttach };
  } else {
    try {
      rendered = await pollRenderState(cdp, 10000);
    } catch {
      // AC-010 MISS candidate: the document never presented within the
      // observation window. Record it, then probe the RECOVERY leg (F5 =
      // the same open pipeline, straight emit after page load) so the
      // evidence separates "payload lost at launch" from "pipeline slow".
      firstRenderMissed = true;
      const f5At = Date.now();
      await cdp.send("Input.dispatchKeyEvent", {
        type: "rawKeyDown",
        key: "F5",
        code: "F5",
        windowsVirtualKeyCode: 114,
        nativeVirtualKeyCode: 114,
      });
      await cdp.send("Input.dispatchKeyEvent", {
        type: "keyUp",
        key: "F5",
        code: "F5",
        windowsVirtualKeyCode: 114,
        nativeVirtualKeyCode: 114,
      });
      rendered = await pollRenderState(cdp, 10000);
      recovery = {
        trigger: "F5",
        launchToF5Ms: f5At - t0,
        f5ToFullyRenderedMs: rendered.fullyRenderedAt - f5At,
      };
    }
  }

  const result = {
    run: index,
    t0,
    cleanBefore,
    tTargetMs: tTarget - t0,
    tAttachMs: tAttach - t0,
    pageNavigationStartMs: timeOrigin - t0,
    swapMs: firstRenderMissed ? null : rendered.swapAt - t0,
    fullyRenderedMs: firstRenderMissed ? null : rendered.fullyRenderedAt - t0,
    firstRenderMissed,
    observationWindowMs: 10000,
    recovery,
    upperBoundOnly,
    clockSkewMs: skewMs,
    boundMs: BOUND_PERF_001_MS,
  };

  cdp.close();
  result.close = closeWindowGracefully(child.pid);
  await waitForCleanStart();
  return result;
}

// --------------------------------------------------------------------------
// AC-011: the refresh pipeline on a displayed 100 KB document.
// The probe observer stamps the swap + two rAFs in-page (see header).
// --------------------------------------------------------------------------

const PROBE_INSTALL = `(() => {
  if (window.__mvProbe) return "already-installed";
  const events = [];
  window.__mvProbe = { events };
  const root = document.getElementById("mv-document");
  new MutationObserver(() => {
    const entry = { tDom: Date.now(), tRaf1: null, tRaf2: null, tObserved: null };
    entry.tObserved = entry.tDom;
    events.push(entry);
    requestAnimationFrame(() => {
      entry.tRaf1 = Date.now();
      requestAnimationFrame(() => {
        entry.tRaf2 = Date.now();
      });
    });
  }).observe(root, { childList: true, subtree: false });
  return "installed";
})()`;

async function waitForPaint(cdp, since, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    const raw = await evaluate(cdp, "JSON.stringify((window.__mvProbe && window.__mvProbe.events) || [])");
    const events = JSON.parse(raw);
    const hit = events.find((entry) => entry.tDom >= since && entry.tRaf2 !== null);
    if (hit) return hit;
    if (Date.now() > deadline) throw new Error(`no paint event stamped within ${timeoutMs} ms of ${since}`);
    await delay(5);
  }
}

async function waitSettled(cdp, expectedH1, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    const state = await evaluate(cdp, RENDER_STATE);
    const h1 = await evaluate(cdp, "document.querySelector('#mv-document h1')?.textContent ?? ''");
    if (state >= 3 && h1 === expectedH1) return;
    if (Date.now() > deadline) throw new Error(`view did not settle to h1="${expectedH1}" within ${timeoutMs} ms (state ${state}, h1 "${h1}")`);
    await delay(25);
  }
}

function refreshVariant(index, original) {
  // Same byte length as the original heading, so the scratch file stays
  // exactly 100 KiB; the heading text changes is enough to prove the
  // refreshed view really re-rendered THIS content.
  const digit = String(index % 10);
  return original.replace("# Size fixture", `# Size fixtur${digit}`);
}

async function runRefreshSession(port) {
  const cleanBefore = await waitForCleanStart();

  const original = readFileSync(FIXTURE_100KB, "utf8");
  writeFileSync(SCRATCH_100KB, original);
  const originalBytes = Buffer.byteLength(original, "utf8");

  const t0 = Date.now();
  const child = launch(SCRATCH_100KB, port);
  const { target } = await findPageTarget(port, child);
  const cdp = await Cdp.connect(target.webSocketDebuggerUrl);
  const pageNow = await evaluate(cdp, "Date.now()");
  const clockSkewMs = Date.now() - pageNow;
  let recoveredByF5 = false;
  try {
    await pollRenderState(cdp, 15000);
  } catch {
    // The cold-launch payload loss (AC-010's finding) would leave the empty
    // view; the refresh envelope still applies to a PRESENTED document, so
    // recover with one F5 - recorded as part of the method, not hidden.
    recoveredByF5 = true;
    await cdp.send("Input.dispatchKeyEvent", {
      type: "rawKeyDown",
      key: "F5",
      code: "F5",
      windowsVirtualKeyCode: 114,
      nativeVirtualKeyCode: 114,
    });
    await cdp.send("Input.dispatchKeyEvent", {
      type: "keyUp",
      key: "F5",
      code: "F5",
      windowsVirtualKeyCode: 114,
      nativeVirtualKeyCode: 114,
    });
    await pollRenderState(cdp, 15000);
  }
  const install = await evaluate(cdp, PROBE_INSTALL);

  const refreshRuns = [];
  const f5Runs = [];
  const findRuns = [];
  let chromeProbeInstall = null;
  const sessionErrors = [];
  try {
  for (let i = 0; i < REFRESH_RUNS; i++) {
    const content = refreshVariant(i, original);
    const expectedH1 = `# Size fixtur${i % 10}`.replace(/^#\s/, "");
    const writeStart = Date.now();
    writeFileSync(SCRATCH_100KB, content);
    const writeEnd = Date.now();
    const event = await waitForPaint(cdp, writeStart, 8000);
    await waitSettled(cdp, expectedH1, 8000);
    refreshRuns.push({
      run: i + 1,
      bytes: Buffer.byteLength(content, "utf8"),
      writeStart,
      writeEndMs: writeEnd - writeStart,
      domSwapMs: event.tDom - writeStart,
      paintUpperMs: event.tRaf2 - writeStart,
      frameSpanMs: event.tRaf2 - event.tRaf1,
      boundMs: BOUND_PERF_002_MS,
    });
    await delay(400);
  }

  for (let i = 0; i < F5_RUNS; i++) {
    const before = await evaluate(cdp, "JSON.stringify(((window.__mvProbe && window.__mvProbe.events) || []).length)");
    const dispatchAt = Date.now();
    await cdp.send("Input.dispatchKeyEvent", {
      type: "rawKeyDown",
      key: "F5",
      code: "F5",
      windowsVirtualKeyCode: 114,
      nativeVirtualKeyCode: 114,
    });
    await cdp.send("Input.dispatchKeyEvent", {
      type: "keyUp",
      key: "F5",
      code: "F5",
      windowsVirtualKeyCode: 114,
      nativeVirtualKeyCode: 114,
    });
    const event = await waitForPaint(cdp, dispatchAt, 8000);
    const after = await evaluate(cdp, "JSON.stringify(((window.__mvProbe && window.__mvProbe.events) || []).length)");
    f5Runs.push({
      run: i + 1,
      probeEventsBefore: Number(before),
      probeEventsAfter: Number(after),
      domSwapMs: event.tDom - dispatchAt,
      paintUpperMs: event.tRaf2 - dispatchAt,
      boundMs: BOUND_PERF_002_MS,
    });
    await delay(400);
  }

  // Informational: find open (chord -> bar visible, i.e. including the
  // lazy FindIndex walk of the 1 MB text - mandate 1) and first query
  // (insert -> count update). No stated bound in requirements; recorded
  // because AC-017's clause keeps AC-010/011 honest with search present,
  // which the runs above already prove by running on this very build.
  chromeProbeInstall = await evaluate(
    cdp,
    `(() => {
      if (window.__mvChrome) return "already-installed";
      const stamps = { open: [], count: [] };
      window.__mvChrome = stamps;
      const bar = document.getElementById("mv-find");
      new MutationObserver(() => { if (!bar.hidden) stamps.open.push(Date.now()); })
        .observe(bar, { attributes: true, attributeFilter: ["hidden"] });
      new MutationObserver(() => { stamps.count.push(Date.now()); })
        .observe(document.getElementById("mv-find-count"), { childList: true, characterData: true, subtree: true });
      return "installed";
    })()`,
  );
  const stampsOf = async (which) =>
    JSON.parse(await evaluate(cdp, `JSON.stringify(window.__mvChrome.${which} || [])`));
  for (let i = 0; i < 3; i++) {
    const openBefore = (await stampsOf("open")).length;
    const chordAt = Date.now();
    await cdp.send("Input.dispatchKeyEvent", {
      type: "rawKeyDown",
      key: "f",
      code: "KeyF",
      modifiers: 2,
      windowsVirtualKeyCode: 70,
      nativeVirtualKeyCode: 70,
    });
    await cdp.send("Input.dispatchKeyEvent", {
      type: "keyUp",
      key: "f",
      code: "KeyF",
      modifiers: 2,
      windowsVirtualKeyCode: 70,
      nativeVirtualKeyCode: 70,
    });
    let openedAt = null;
    const openDeadline = Date.now() + 5000;
    while (Date.now() < openDeadline) {
      const opens = await stampsOf("open");
      const fresh = opens.slice(openBefore).find((stamp) => stamp >= chordAt);
      if (fresh !== undefined) {
        openedAt = fresh;
        break;
      }
      await delay(5);
    }

    // Select-all in the (focused) query box, then type the planted term -
    // the input event re-derives matches, the count element mutates.
    await cdp.send("Input.dispatchKeyEvent", {
      type: "rawKeyDown",
      key: "a",
      code: "KeyA",
      modifiers: 2,
      windowsVirtualKeyCode: 65,
      nativeVirtualKeyCode: 65,
    });
    await cdp.send("Input.dispatchKeyEvent", {
      type: "keyUp",
      key: "a",
      code: "KeyA",
      modifiers: 2,
      windowsVirtualKeyCode: 65,
      nativeVirtualKeyCode: 65,
    });
    const countBefore = (await stampsOf("count")).length;
    const typeAt = Date.now();
    await cdp.send("Input.insertText", { text: "fox" });
    let countedAt = null;
    const queryDeadline = Date.now() + 5000;
    while (Date.now() < queryDeadline) {
      const counts = await stampsOf("count");
      const fresh = counts.slice(countBefore).find((stamp) => stamp >= typeAt);
      if (fresh !== undefined) {
        countedAt = fresh;
        break;
      }
      await delay(5);
    }
    findRuns.push({
      run: i + 1,
      chordToBarOpenMs: openedAt === null ? null : openedAt - chordAt,
      indexWalkIncluded: i === 0,
      queryToCountMs: countedAt === null ? null : countedAt - typeAt,
      countText: await evaluate(cdp, "document.getElementById('mv-find-count').textContent"),
    });
    // Esc closes the bar (render-surface's own binding; the query box holds
    // focus after open), so the next round re-opens it.
    await cdp.send("Input.dispatchKeyEvent", {
      type: "rawKeyDown",
      key: "Escape",
      code: "Escape",
      windowsVirtualKeyCode: 27,
      nativeVirtualKeyCode: 27,
    });
    await cdp.send("Input.dispatchKeyEvent", {
      type: "keyUp",
      key: "Escape",
      code: "Escape",
      windowsVirtualKeyCode: 27,
      nativeVirtualKeyCode: 27,
    });
    await delay(200);
  }
  } catch (error) {
    // Partial session: keep what ran, record why it stopped, still close.
    sessionErrors.push(String(error.message ?? error));
  }

  cdp.close();
  const closed = closeWindowGracefully(child.pid);
  await waitForCleanStart();

  if (existsSync(SCRATCH_100KB)) rmSync(SCRATCH_100KB);

  return {
    sessionStartMs: t0,
    fixtureBytes: originalBytes,
    cleanBefore,
    recoveredByF5,
    partialErrors: sessionErrors,
    probeInstall: install,
    chromeProbeInstall,
    clockSkewMs,
    refreshRuns,
    f5Runs,
    findRuns,
    close: closed,
  };
}

// --------------------------------------------------------------------------
// Aggregation + report.
// --------------------------------------------------------------------------

function stats(values) {
  if (values.length === 0) return { n: 0, min: null, median: null, max: null, mean: null };
  const sorted = [...values].sort((a, b) => a - b);
  const mean = sorted.reduce((sum, value) => sum + value, 0) / sorted.length;
  return {
    n: sorted.length,
    min: sorted[0],
    median: sorted[Math.floor(sorted.length / 2)],
    max: sorted[sorted.length - 1],
    mean: Math.round(mean),
  };
}

function verdict(values, bound) {
  return values.every((value) => value <= bound) ? "PASS" : "MISS";
}

async function main() {
  if (!existsSync(EXE)) throw new Error(`missing ${EXE} - run the release build first`);

  const results = {
    ticket: "T-016",
    ac: "AC1 perf envelopes",
    machine: {
      cpu: process.env.PROCESSOR_IDENTIFIER ?? "unknown",
      node: process.version,
      platform: `${process.platform} ${process.arch}`,
      exe: EXE,
      timestamp: new Date().toISOString(),
    },
    bounds: { perf001Ms: BOUND_PERF_001_MS, perf002Ms: BOUND_PERF_002_MS },
    method: "CDP against the real app; in-page mutation+rAF stamps for paint; wall-clock stamps for writes/dispatch; see tools/measure-perf.mjs header",
    coldRuns: [],
    refreshSession: null,
  };

  console.log(`== AC-010 cold launches (n=${COLD_RUNS}, 1 MB fixture) ==`);
  for (let i = 1; i <= COLD_RUNS; i++) {
    const port = PORT_BASE + i;
    let run;
    try {
      run = await runCold(i, port);
    } catch (error) {
      killStrayInstances();
      await waitForCleanStart();
      run = { run: i, error: String(error.message ?? error) };
    }
    results.coldRuns.push(run);
    if (run.error) {
      console.log(`  run ${i}: ERROR ${run.error}`);
    } else if (run.firstRenderMissed) {
      console.log(
        `  run ${i}: target=${run.tTargetMs}ms attach=${run.tAttachMs}ms navStart=${run.pageNavigationStartMs}ms ` +
          `firstRender=NEVER within ${run.observationWindowMs}ms (F5 recovery: +${run.recovery.launchToF5Ms}ms, rendered ${run.recovery.f5ToFullyRenderedMs}ms later) skew=${run.clockSkewMs}ms`,
      );
    } else {
      console.log(
        `  run ${i}: target=${run.tTargetMs}ms attach=${run.tAttachMs}ms navStart=${run.pageNavigationStartMs}ms ` +
          `swap=${run.swapMs}ms fullyRendered=${run.fullyRenderedMs}ms${run.upperBoundOnly ? " (upper bound: already complete at first poll)" : ""} skew=${run.clockSkewMs}ms`,
      );
    }
    await delay(500);
  }

  console.log(`== AC-011 refresh session (n=${REFRESH_RUNS} watch-trigger, n=${F5_RUNS} F5-trigger, 100 KB fixture) ==`);
  try {
    results.refreshSession = await runRefreshSession(PORT_BASE + 100);
  } catch (error) {
    killStrayInstances();
    await waitForCleanStart();
    results.refreshSession = { error: String(error.message ?? error) };
  }
  if (results.refreshSession.error) {
    console.log(`  session ERROR ${results.refreshSession.error}`);
  }
  for (const run of results.refreshSession.refreshRuns ?? []) {
    console.log(
      `  watch run ${run.run}: write=${run.writeEndMs}ms dom=+${run.domSwapMs}ms paint<=+${run.paintUpperMs}ms (frame ${run.frameSpanMs}ms, ${run.bytes} bytes)`,
    );
  }
  for (const run of results.refreshSession.f5Runs ?? []) {
    console.log(`  F5 run ${run.run}: dom=+${run.domSwapMs}ms paint<=+${run.paintUpperMs}ms`);
  }
  for (const run of results.refreshSession.findRuns ?? []) {
    console.log(
      `  find run ${run.run}: chord->bar=${run.chordToBarOpenMs}ms${run.indexWalkIncluded ? " (includes lazy 1 MB index walk)" : ""} query->count=${run.queryToCountMs}ms count="${run.countText}"`,
    );
  }

  const coldRendered = results.coldRuns.filter((run) => typeof run.fullyRenderedMs === "number");
  const coldMissed = results.coldRuns.filter((run) => run.firstRenderMissed === true);
  const coldErrors = results.coldRuns.filter((run) => run.error);
  const coldValues = coldRendered.map((run) => run.fullyRenderedMs);
  const refreshRuns = results.refreshSession.refreshRuns ?? [];
  const f5Runs = results.refreshSession.f5Runs ?? [];
  const watchValues = refreshRuns.map((run) => run.paintUpperMs);
  const f5Values = f5Runs.map((run) => run.paintUpperMs);

  results.summary = {
    ac010: {
      bound: BOUND_PERF_001_MS,
      n: results.coldRuns.length,
      renderedRuns: coldRendered.length,
      missedRuns: coldMissed.length,
      erroredRuns: coldErrors.length,
      stats: coldValues.length > 0 ? stats(coldValues) : null,
      run1ColdCache: coldValues.length > 0 ? coldValues[0] : null,
      runs2plusWarmCache: coldValues.length > 1 ? stats(coldValues.slice(1)) : null,
      verdict: coldMissed.length === 0 && coldErrors.length === 0 ? verdict(coldValues, BOUND_PERF_001_MS) : "MISS",
      observationWindowMs: 10000,
      recoveryAfterF5: stats(coldMissed.filter((run) => run.recovery).map((run) => run.recovery.f5ToFullyRenderedMs)),
      note: "cold = fresh process, no instance running (the requirement's definition); run 1 additionally has a cold OS file cache. A miss = the document never presented within the observation window (see evidence: first-payload loss at the page-load flush).",
    },
    ac011Watch: {
      bound: BOUND_PERF_002_MS,
      n: watchValues.length,
      stats: stats(watchValues),
      verdict: verdict(watchValues, BOUND_PERF_002_MS),
      note: "trigger = file write start on disk -> painted frame upper edge (includes the watcher's 100 ms trailing debounce by construction)",
    },
    ac011F5: {
      bound: BOUND_PERF_002_MS,
      n: f5Values.length,
      stats: stats(f5Values),
      verdict: verdict(f5Values, BOUND_PERF_002_MS),
      note: "manual re-open trigger = F5 key dispatch -> painted frame upper edge",
    },
    searchPresent: "every run above used the build that contains the O8 find feature (AC-017 non-regression clause)",
    findInformational: (results.refreshSession.findRuns ?? []).map((run) => run.queryToCountMs),
  };

  writeFileSync(OUT, `${JSON.stringify(results, null, 2)}\n`);
  console.log("\n== SUMMARY vs requirements.md bounds ==");
  const ac010 = results.summary.ac010;
  const ac010Detail = ac010.missedRuns + ac010.erroredRuns > 0
    ? `first render missed in ${ac010.missedRuns}/${ac010.n} runs (no rendered frame within ${ac010.observationWindowMs} ms${ac010.erroredRuns > 0 ? `, ${ac010.erroredRuns} run error(s)` : ""}); F5-recovery render n=${ac010.recoveryAfterF5.n} max=${ac010.recoveryAfterF5.max} ms`
    : `n=${ac010.n} max=${ac010.stats.max} ms`;
  console.log(`  AC-010 first render <= ${BOUND_PERF_001_MS} ms : ${ac010Detail} -> ${ac010.verdict}`);
  console.log(`  AC-011 watch refresh <= ${BOUND_PERF_002_MS} ms : n=${results.summary.ac011Watch.n} max=${results.summary.ac011Watch.stats.max} ms -> ${results.summary.ac011Watch.verdict}`);
  console.log(`  AC-011 F5 re-open   <= ${BOUND_PERF_002_MS} ms : n=${results.summary.ac011F5.n} max=${results.summary.ac011F5.stats.max} ms -> ${results.summary.ac011F5.verdict}`);
  console.log(`  full results: ${OUT}`);
}

main().catch((error) => {
  console.error(`measure-perf FAILED: ${error.stack ?? error}`);
  process.exit(1);
});

