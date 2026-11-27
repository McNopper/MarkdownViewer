/* global WebSocket */
// ============================================================================
// tools/measure-memory.mjs - T-016 (test-system) AC1 / NFR-MEM-001 harness.
//
// Bound (requirements.md NFR-MEM-001, AC-013): while the composition-pinned
// 10 MB Markdown fixture (fixtures/10mb.md = 1,129 mermaid fences + 1,080 $$
// blocks) is displayed, the PROCESS TREE SHALL keep its whole-run peak
// resident memory at or below 1,600 MiB (scope per system.md = main process +
// the webview child processes it owns; LOADED figure, so it includes the
// ~352 MiB idle webview baseline - 1600 = T-016's worst measured 1533.3 MiB +
// ~4% headroom; bound re-scoped from 512 MB at T-018, 2026-11-27, after that
// breach escalated to requirements) and SHALL remain responsive (scroll +
// close normally) with a clean exit.
//
// Method:
//   - Spawn the release exe with fixtures/10mb.md; a PowerShell child
//     (tools/sample-process-tree.ps1) streams per-sample working-set lines
//     (>= 100 ms cadence, child map rebuilt each second) for the whole run.
//   - The real app is attached over CDP; the cold-launch payload loss
//     (AC-010's finding) is recovered with one F5 - recorded, not hidden -
//     then responsiveness is probed in-page while the peak is sampled:
//     a JS evaluate round-trip (ms) and a mouseWheel scroll that must move
//     window.scrollY (the 10 MB document is far taller than the viewport).
//   - Close via WM_CLOSE (tools/close-window.ps1); the exit code comes from
//     the CALLER's child handle (reliable; the ps1's own .ExitCode read is
//     empty on this machine, noted in that script).
//
// Usage: node tools/measure-memory.mjs [--out FILE] [--runs N] [--port N]
// ============================================================================
import { spawn, spawnSync } from "node:child_process";
import { existsSync, statSync, writeFileSync } from "node:fs";
import http from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout as createTimer } from "node:timers";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO = dirname(HERE);
const EXE = join(REPO, "target", "release", "MarkdownViewer.exe");
const FIXTURE = join(REPO, "fixtures", "10mb.md");
const CLOSE_WINDOW_PS1 = join(HERE, "close-window.ps1");
const SAMPLER_PS1 = join(HERE, "sample-process-tree.ps1");

const BOUND_BYTES = 1600 * 1024 * 1024; // 1,600 MiB (loaded, idle included) - re-scoped from 512 MB at T-018, NFR-MEM-001

function argValue(flag, fallback) {
  const index = process.argv.indexOf(flag);
  return index >= 0 && process.argv[index + 1] ? process.argv[index + 1] : fallback;
}

const OUT = argValue("--out", join(tmpdir(), "T-016-memory.json"));
const RUNS = Number(argValue("--runs", "3"));
const PORT = Number(argValue("--port", "9600"));
const HOLD_MS = Number(argValue("--hold-ms", "10000"));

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
      throw new Error(`app exited with ${child.exitCode} before its CDP target appeared`);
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
  static async connect(wsUrl, options = {}) {
    const ws = new WebSocket(wsUrl);
    await new Promise((resolve, reject) => {
      ws.addEventListener("open", resolve, { once: true });
      ws.addEventListener("error", reject, { once: true });
    });
    return new Cdp(ws, options);
  }

  constructor(ws, options = {}) {
    this.ws = ws;
    this.timeoutMs = options.timeoutMs ?? 15000;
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
      }, this.timeoutMs).unref();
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

function closeWindowGracefully(pid) {
  const result = spawnSync(
    "powershell",
    ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", CLOSE_WINDOW_PS1, "-ProcessId", String(pid), "-TimeoutSec", "8"],
    { windowsHide: true, encoding: "utf8" },
  );
  return { output: `${result.stdout ?? ""}${result.stderr ?? ""}`.trim(), status: result.status };
}

// The caller-side exit code (see close-window.ps1's note): Node's own child
// handle is authoritative for the process it spawned.
async function awaitExit(child, timeoutMs = 12000) {
  if (child.exitCode !== null || child.signalCode !== null) return child.exitCode;
  const winner = await Promise.race([
    new Promise((resolve) => {
      child.once("exit", (code) => resolve(code));
    }),
    delay(timeoutMs).then(() => "timeout"),
  ]);
  return winner;
}

function parseSamples(lines) {
  const samples = [];
  for (const line of lines) {
    const match = /^(\d+) (\d+) (.*)$/.exec(line.trim());
    if (!match) continue;
    const breakdown = {};
    for (const pair of match[3].split(";")) {
      const [pid, ws] = pair.split("=");
      if (pid && ws) breakdown[pid] = Number(ws);
    }
    samples.push({ at: Number(match[1]), total: Number(match[2]), breakdown });
  }
  return samples;
}

async function runOnce(index, port) {
  killStrayInstances();
  await delay(800);

  const launchAt = Date.now();
  const child = spawn(EXE, [FIXTURE], {
    env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` },
    stdio: "ignore",
    windowsHide: false,
  });

  // Sample the process tree from the moment of spawn.
  const sampler = spawn(
    "powershell",
    ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", SAMPLER_PS1, "-RootProcessId", String(child.pid), "-IntervalMs", "100"],
    { windowsHide: true, stdio: ["ignore", "pipe", "ignore"] },
  );
  let samplerBuffer = "";
  sampler.stdout.setEncoding("utf8");
  sampler.stdout.on("data", (chunk) => {
    samplerBuffer += chunk;
  });

  const record = { run: index, launchAt, childPid: child.pid };
  let cdp = null;
  try {
    const target = await findPageTarget(port, child);
    // The 10 MB document render can hold the renderer busy for a while;
    // a 60 s CDP evaluate timeout lets the probe WAIT for it instead of
    // declaring the page dead (observed at 15 s on this machine).
    cdp = await Cdp.connect(target.webSocketDebuggerUrl, { timeoutMs: 60000 });
    await cdp.send("Runtime.enable");

    // Cold launch check: the first payload is lost (AC-010's finding), so a
    // short window decides before the F5 recovery - recorded either way.
    const STATE_EXPR = `(() => { const d = document.getElementById("mv-document");
      if (!d || d.classList.contains("mv-empty")) return 1;
      if (d.querySelector("[data-mv-kind]:empty")) return 2;
      return 3; })()`;
    const coldDeadline = Date.now() + 3000;
    let presented = false;
    while (Date.now() < coldDeadline) {
      if ((await evaluate(cdp, STATE_EXPR)) >= 3) {
        presented = true;
        break;
      }
      await delay(150);
    }
    record.coldPresentedWithoutF5 = presented;
    if (!presented) {
      record.recoveredByF5 = true;
      for (const type of ["rawKeyDown", "keyUp"]) {
        await cdp.send("Input.dispatchKeyEvent", {
          type,
          key: "F5",
          code: "F5",
          windowsVirtualKeyCode: 114,
          nativeVirtualKeyCode: 114,
        });
      }
      const recoveryDeadline = Date.now() + 120000;
      for (;;) {
        if ((await evaluate(cdp, STATE_EXPR)) >= 3) break;
        if (Date.now() > recoveryDeadline) throw new Error("document never reached state 3 even after F5 within 120 s");
        await delay(250);
      }
    }
    record.presentedAtMs = Date.now() - launchAt;
    record.documentHtmlChars = await evaluate(cdp, "document.getElementById('mv-document').innerHTML.length");

    // Settle, then the STABLE hold window (NFR-MEM-001: "while displaying"),
    // with responsiveness probes inside it. The sampler runs from spawn, so
    // the report can separate the render phase peak from the stable peak.
    await delay(5000);
    const holdStart = Date.now();
    const jsRtts = [];
    while (Date.now() - holdStart < HOLD_MS) {
      const probeStart = Date.now();
      await evaluate(cdp, "1 + 1");
      jsRtts.push(Date.now() - probeStart);
      await delay(1800);
    }
    const holdEnd = Date.now();
    record.holdStartAt = holdStart;
    record.holdEndAt = holdEnd;
    record.jsRttMs = {
      samples: jsRtts.length,
      max: Math.max(...jsRtts),
      median: [...jsRtts].sort((a, b) => a - b)[Math.floor(jsRtts.length / 2)],
    };

    // Scroll: dispatch real wheel input into the page until scrollY moves.
    const scrollBefore = Number(await evaluate(cdp, "window.scrollY"));
    let scrollAfter = scrollBefore;
    for (let attempt = 0; attempt < 6 && scrollAfter <= scrollBefore; attempt++) {
      await cdp.send("Input.dispatchMouseEvent", {
        type: "mouseWheel",
        x: 500,
        y: 400,
        deltaX: 0,
        deltaY: 800,
        pointerType: "mouse",
      });
      await delay(200);
      scrollAfter = Number(await evaluate(cdp, "window.scrollY"));
    }
    record.scroll = { before: scrollBefore, after: scrollAfter, moved: scrollAfter > scrollBefore };

    cdp.close();
    record.close = closeWindowGracefully(child.pid);
    record.exitCode = await awaitExit(child);
  } catch (error) {
    if (cdp) cdp.close();
    record.error = String(error.message ?? error);
    try {
      closeWindowGracefully(child.pid);
    } catch {
      /* best effort */
    }
    record.exitCode = await awaitExit(child);
    killStrayInstances();
  }

  // Stop the sampler and read its samples (timestamps are per-sample, so
  // delivery buffering cannot distort them).
  sampler.kill();
  await delay(300);
  const samples = parseSamples(samplerBuffer.split(/\r?\n/));
  record.samplerSamples = samples.length;
  if (samples.length > 0) {
    const maxBy = (rows) => rows.reduce((max, row) => (row.total > max.total ? row : max), rows[0]);
    const whole = maxBy(samples);
    record.peakBytes = whole.total;
    record.peakMb = Math.round((whole.total / (1024 * 1024)) * 10) / 10;
    record.peakBreakdown = whole.breakdown;
    record.sampleWindowMs = samples[samples.length - 1].at - samples[0].at;
    if (typeof record.holdStartAt === "number") {
      const stable = samples.filter((sample) => sample.at >= record.holdStartAt && sample.at <= record.holdEndAt);
      const beforeHold = samples.filter((sample) => sample.at < record.holdStartAt);
      if (stable.length > 0) {
        const stablePeak = maxBy(stable);
        record.stableSamples = stable.length;
        record.stablePeakMb = Math.round((stablePeak.total / (1024 * 1024)) * 10) / 10;
        record.stablePeakBreakdown = stablePeak.breakdown;
      }
      if (beforeHold.length > 0) {
        const renderPeak = maxBy(beforeHold);
        record.renderPhasePeakMb = Math.round((renderPeak.total / (1024 * 1024)) * 10) / 10;
      }
    }
  }
  record.wholeRunWithinBound = typeof record.peakBytes === "number" && record.peakBytes <= BOUND_BYTES;
  record.stableWithinBound =
    typeof record.stablePeakMb === "number" ? record.stablePeakMb * 1024 * 1024 <= BOUND_BYTES : null;
  return record;
}

async function main() {
  if (!existsSync(EXE)) throw new Error(`missing ${EXE} - run the release build first`);

  const results = {
    ticket: "T-016",
    ac: "AC1 / MEM-001 (NFR-MEM-001, AC-013)",
    method: "PowerShell process-tree working-set sampler (>=100 ms cadence, child map rebuilt each second) + CDP responsiveness probes + clean WM_CLOSE exit",
    bound: { bytes: BOUND_BYTES, mb: BOUND_BYTES / (1024 * 1024), scope: "MarkdownViewer process tree (main + webview children)" },
    fixture: FIXTURE,
    fixtureBytes: existsSync(FIXTURE) ? statSync(FIXTURE).size : "missing",
    runs: [],
  };

  for (let i = 1; i <= RUNS; i++) {
    const record = await runOnce(i, PORT + i);
    results.runs.push(record);
    console.log(
      `  run ${i}: wholeRunPeak=${record.peakMb} MB${typeof record.stablePeakMb === "number" ? ` (stable hold ${record.stablePeakMb} MB, render-phase ${record.renderPhasePeakMb} MB)` : ""} ` +
        `over ${record.samplerSamples} samples; presented=${record.presentedAtMs ?? "n/a"}ms` +
        `${record.recoveredByF5 ? " (after F5 recovery)" : ""}${record.coldPresentedWithoutF5 === false ? " [cold launch never presented]" : ""} ` +
        `jsRttMax=${record.jsRttMs?.max ?? "n/a"}ms scroll.moved=${record.scroll?.moved ?? "n/a"} exit=${record.exitCode} ` +
        `wholeRunWithinBound=${record.wholeRunWithinBound} stableWithinBound=${record.stableWithinBound}${record.error ? ` ERROR ${record.error}` : ""}`,
    );
    await delay(1500);
  }

  const peaks = results.runs.filter((run) => typeof run.peakBytes === "number");
  const stables = results.runs.filter((run) => typeof run.stablePeakMb === "number");
  results.summary = {
    n: results.runs.length,
    sampledRuns: peaks.length,
    wholeRunPeakMb: peaks.map((run) => run.peakMb),
    stablePeakMb: stables.map((run) => run.stablePeakMb),
    renderPhasePeakMb: results.runs.filter((run) => typeof run.renderPhasePeakMb === "number").map((run) => run.renderPhasePeakMb),
    maxWholeRunPeakMb: peaks.length > 0 ? Math.max(...peaks.map((run) => run.peakMb)) : null,
    maxStablePeakMb: stables.length > 0 ? Math.max(...stables.map((run) => run.stablePeakMb)) : null,
    verdict: peaks.length === results.runs.length && peaks.every((run) => run.wholeRunWithinBound) ? "PASS" : "MISS",
    stableVerdict: stables.length === results.runs.length && stables.every((run) => run.stableWithinBound) ? "PASS" : "MISS",
    responsive: results.runs.map((run) => ({
      run: run.run,
      jsRtt: run.jsRttMs ?? null,
      scrollMoved: run.scroll?.moved ?? null,
    })),
    cleanExits: results.runs.map((run) => ({ run: run.run, exitCode: run.exitCode ?? null })),
    note: "MB = MiB (1024*1024 bytes); peaks are maxima over per-sample tree totals, samples >= every ~100-160 ms; stable hold starts 5 s after full presentation",
  };

  writeFileSync(OUT, `${JSON.stringify(results, null, 2)}\n`);
  console.log(`== MEM-001 peak process-tree RSS vs 1,600 MiB (NFR-MEM-001, re-scoped from 512 MB at T-018) ==`);
  console.log(`  whole-run peaks: ${results.summary.wholeRunPeakMb.join(", ")} MB -> ${results.summary.verdict}`);
  console.log(`  stable-hold peaks: ${results.summary.stablePeakMb.join(", ")} MB -> ${results.summary.stableVerdict}`);
  console.log(`  exits: ${JSON.stringify(results.summary.cleanExits)}`);
  console.log(`  full results: ${OUT}`);
}

main().catch((error) => {
  console.error(`measure-memory FAILED: ${error.stack ?? error}`);
  process.exit(1);
});
