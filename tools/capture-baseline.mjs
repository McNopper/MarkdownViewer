/* global WebSocket */
// ============================================================================
// tools/capture-baseline.mjs - AC-024's baseline capture (design DS-023 (b)).
//
// WHAT: the checked-in golden reference for the O26 window-width default -
// a MANIFEST + SCREENSHOT pair under `fixtures/baseline/`:
//   fixtures/baseline/default-render.json   raw observables of one render
//   fixtures/baseline/default-render.png    the same render as pixels
// Requirements (FR-019) fixed the moment verbatim: "From the first build that
// ships the window-width default, THAT render is the baseline later features
// must not move." So the manifest records RAW OBSERVABLES, never derived
// verdicts:
//   viewport        pinned 1280x800 - deliberately WIDER than the retired
//                   960 px cap (60rem at the 16 px root), or the anchor could
//                   not tell the window-width default from the cap it replaced
//   dataLayout      the `data-layout` state of #mv-document (null = absent)
//   computedMaxWidth  getComputedStyle(#mv-document).max-width ("none")
//   documentWidth   the measured width at that viewport (CSS px)
//   bandProbe       getComputedStyle(#mv-document).background-image ("none")
//   fixtureSha256   fixtures/basic.md - the generator is seeded, so this
//                   moves only when the fixture shape moves (a DELIBERATE
//                   re-capture)
//   screenshotSha256  the PNG's own hash - REFERENCE-ONLY (see below)
//   appVersion / capturedAt  provenance of the capture, recorded not compared
//
// WHY A PAIR, NOT A PAYLOAD HASH (DS-023 (b), judged): mdcore's payload is
// mode-independent by DS-016 - the same input yields the same payload in
// every mode - so no payload hash can observe the O26 default AT ALL. The cap
// lived in CSS, and CSS is observable only in geometry and pixels.
//
// HOW: exactly the measure-*.mjs lane this repo already runs - release exe
// launched with WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port,
// CDP attach, viewport pinned via Emulation.setDeviceMetricsOverride, the
// probe read after the fully-rendered settle, the screenshot via CDP.
//
// MODES (exit codes: 0 = ok, 1 = regression/difference, 2 = ERROR):
//   (no flag)            FIRST CAPTURE: write the pair. REFUSES to overwrite
//                        an existing baseline unless --force (a golden
//                        reference moves only deliberately).
//   --check              re-capture and compare the OBSERVED FIELDS field by
//                        field - ANY difference is reported as the
//                        regression, with the diff. An ABSENT baseline is an
//                        ERROR (exit 2) - NEVER a silent first capture: a
//                        reference that quietly re-anchors itself would be no
//                        reference at all (design's wording fold, DS-023 (b)).
//   --reference          --check PLUS the screenshot sha256 assertion. The
//                        screenshot hash is machine-dependent (fonts and
//                        webview rasterization differ per machine, exactly
//                        like the perf envelopes' reference-machine
//                        constraint), so it is asserted ONLY here - on the
//                        capture machine - and otherwise RECORDED AS SKIPPED,
//                        NEVER AS A PASS (measure-window's own rule,
//                        hyphen-accurate: "recorded as not-confirmed - never
//                        as a pass").
//
// THE FIELD SPLIT, STATED (the field-diff-vs-screenshot-sha tension, made
// explicit per design's wording fold): the default comparison covers the six
// OBSERVED FIELDS - geometry and CSS state, portable across machines. The
// screenshot sha256 is REFERENCE-ONLY: it can only be meaningfully asserted
// on the machine that took the reference, so --check reports it as skipped
// (never a pass) and only --reference turns it into an assertion. The two
// provenance fields (appVersion, capturedAt) are recorded for the record and
// are NOT part of the diff: a version bump or a new timestamp moves no
// render, so counting them as regressions would fail the check for reasons
// that are no feature's doing. Everything the diff DOES cover is printed in
// the report, compared or skipped - nothing is silently ignored.
//
// It is a TEST-STAGE tool, NOT a gate command: system.md's six-command gate
// stays six, and the gate's piece of AC-024 is the command-4 no-cap source
// pin (src-tauri/src/state.rs, `window_width_base_pin`).
//
// ---------------------------------------------------------------------------
// OWNER-RUN STEPS (this tool LAUNCHES the app, so the agent's no-launch
// boundary keeps the first capture and its live check with the owner - the
// same rule as the other measure-* tools):
//   B1. Build the release exe (`cargo build --release --workspace` / the
//       gate) and generate the fixtures (`npm run fixtures`) on this build.
//   B2. FIRST CAPTURE:  node tools/capture-baseline.mjs
//       -> writes fixtures/baseline/default-render.{json,png}; commit both
//       (the .gitignore exception for /fixtures/baseline/ ships with this
//       tool).
//   B3. CHECK:  node tools/capture-baseline.mjs --check
//       -> exit 0 = no observable moved; any difference prints the field
//          diff and exits 1. An absent baseline exits 2 by design.
//   B4. On the CAPTURE MACHINE only: node tools/capture-baseline.mjs
//       --reference  -> additionally asserts the screenshot sha256.
//
// Usage: node tools/capture-baseline.mjs [--check | --reference] [--force] [--port N]
// ============================================================================
import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import http from "node:http";
import { dirname, join } from "node:path";
import { setTimeout as createTimer } from "node:timers";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO = dirname(HERE);
const EXE = join(REPO, "target", "release", "MarkdownViewer.exe");
const FIXTURE = join(REPO, "fixtures", "basic.md");
const CLOSE_WINDOW_PS1 = join(HERE, "close-window.ps1");
const BASELINE_DIR = join(REPO, "fixtures", "baseline");
const BASELINE_JSON = join(BASELINE_DIR, "default-render.json");
const BASELINE_PNG = join(BASELINE_DIR, "default-render.png");

const VIEWPORT = { width: 1280, height: 800 };

// The field split (see the header): what --check compares, what only
// --reference asserts, and what is provenance only. Exported so the diff
// logic is exercisable without launching the app.
export const OBSERVED_FIELDS = [
  "viewport",
  "dataLayout",
  "computedMaxWidth",
  "documentWidth",
  "bandProbe",
  "fixtureSha256",
];
export const REFERENCE_FIELDS = ["screenshotSha256"];
export const PROVENANCE_FIELDS = ["appVersion", "capturedAt"];

function argValue(flag, fallback) {
  const index = process.argv.indexOf(flag);
  return index >= 0 && process.argv[index + 1] ? process.argv[index + 1] : fallback;
}

const CHECK = process.argv.includes("--check");
const REFERENCE = process.argv.includes("--reference");
const FORCE = process.argv.includes("--force");
const PORT = Number(argValue("--port", "9523"));

function sha256(buffer) {
  return createHash("sha256").update(buffer).digest("hex");
}

function readJson(path) {
  return JSON.parse(readFileSync(path, "utf8"));
}

// --------------------------------------------------------------------------
// CDP plumbing (same shape as measure-perf.mjs / measure-skins.mjs).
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

function killStrayInstances() {
  spawnSync("taskkill", ["/IM", "MarkdownViewer.exe", "/F"], { windowsHide: true });
}

function closeWindowGracefully(pid) {
  const result = spawnSync(
    "powershell",
    [
      "-NoProfile",
      "-ExecutionPolicy",
      "Bypass",
      "-File",
      CLOSE_WINDOW_PS1,
      "-ProcessId",
      String(pid),
      "-TimeoutSec",
      "8",
    ],
    { windowsHide: true, encoding: "utf8" },
  );
  return { output: `${result.stdout ?? ""}${result.stderr ?? ""}`.trim(), status: result.status };
}

function launch(port) {
  const env = {
    ...process.env,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
  };
  return spawn(EXE, [FIXTURE], { env, stdio: "ignore", windowsHide: false });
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

// The measure-perf settle: 1 = empty view, 2 = presented with an unresolved
// placeholder, 3 = fully rendered. The baseline may only capture state 3.
async function waitFullyRendered(cdp, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  for (;;) {
    const state = await evaluate(
      cdp,
      `(() => { const d = document.getElementById("mv-document");
        if (!d || d.classList.contains("mv-empty")) return 1;
        if (d.querySelector("[data-mv-kind]:empty")) return 2;
        return 3; })()`,
    );
    if (state >= 3) return state;
    if (Date.now() > deadline) return state;
    await delay(50);
  }
}

// The raw observables of the default render - exactly the manifest fields
// DESIGN names (DS-023 (b)), read from the LIVE page after the settle.
const BASELINE_PROBE = `(() => {
  const root = document.getElementById("mv-document");
  if (!root) return { error: "no #mv-document" };
  const style = getComputedStyle(root);
  return {
    dataLayout: root.dataset.layout ?? null,
    computedMaxWidth: style.getPropertyValue("max-width").trim(),
    documentWidth: Math.round(root.getBoundingClientRect().width),
    bandProbe: style.getPropertyValue("background-image").trim(),
  };
})()`;

// --------------------------------------------------------------------------
// The capture: launch -> attach -> pin the viewport -> settle -> probe ->
// screenshot -> close. Nothing is written here; the caller decides.
// --------------------------------------------------------------------------

async function capture() {
  if (!existsSync(EXE)) {
    throw new Error(`missing ${EXE} - run the release build first (owner step B1)`);
  }
  if (!existsSync(FIXTURE)) {
    throw new Error(`missing ${FIXTURE} - run \`npm run fixtures\` first (owner step B1)`);
  }
  killStrayInstances();
  await delay(500);

  const child = launch(PORT);
  const notes = [];
  try {
    const target = await findPageTarget(PORT, child);
    const cdp = await Cdp.connect(target.webSocketDebuggerUrl);
    await cdp.send("Runtime.enable");
    await cdp.send("Page.enable");

    // The pinned viewport, deliberately wider than the retired 960 px cap so
    // the anchor can tell the window-width default from the cap.
    await cdp.send("Emulation.setDeviceMetricsOverride", {
      ...VIEWPORT,
      deviceScaleFactor: 1,
      mobile: false,
    });

    let state = await waitFullyRendered(cdp, 15000);
    if (state === 1) {
      // The cold-launch payload loss (AC-010) leaves the empty view; recover
      // with F5 exactly as measure-skins does - recorded, never hidden.
      await pressF5(cdp);
      state = await waitFullyRendered(cdp, 15000);
      notes.push(`recoveredWithF5=${state === 3}`);
    }
    if (state !== 3) {
      throw new Error(
        `the fixture never reached the fully-rendered state (state ${state}) - refusing to capture a baseline of something other than the fixture's render`,
      );
    }
    await delay(200); // let layout/fonts settle at the pinned viewport

    const probe = await evaluate(cdp, BASELINE_PROBE);
    if (probe && probe.error) throw new Error(`probe failed: ${probe.error}`);

    const shot = await cdp.send("Page.captureScreenshot", { format: "png" });
    const png = Buffer.from(shot.data, "base64");
    cdp.close();
    return { probe, png, notes };
  } finally {
    closeWindowGracefully(child.pid);
  }
}

function buildManifest(probe, png) {
  return {
    viewport: { width: VIEWPORT.width, height: VIEWPORT.height },
    dataLayout: probe.dataLayout,
    computedMaxWidth: probe.computedMaxWidth,
    documentWidth: probe.documentWidth,
    bandProbe: probe.bandProbe,
    fixtureSha256: sha256(readFileSync(FIXTURE)),
    screenshotSha256: sha256(png),
    appVersion: readJson(join(REPO, "src-tauri", "tauri.conf.json")).version ?? "unknown",
    capturedAt: new Date().toISOString(),
  };
}

// --------------------------------------------------------------------------
// The comparison - the regression oracle, kept free of any I/O so the diff
// logic itself can be exercised without launching the app (the negative
// control in T-045's AC3 uses exactly this).
// --------------------------------------------------------------------------

function fieldText(value) {
  return JSON.stringify(value);
}

/** Compare a CANDIDATE capture against the REFERENCE manifest, field by
 *  field. The observed fields are the regression oracle; the reference-only
 *  fields (screenshot sha) are asserted only when `referenceMode` is on and
 *  otherwise reported as SKIPPED - never as a pass; the provenance fields
 *  are reported as recorded. Returns { ok, exitCode, lines }. */
export function checkManifests(reference, candidate, referenceMode = false) {
  const lines = [];
  let differences = 0;

  for (const field of OBSERVED_FIELDS) {
    const expected = reference[field];
    const actual = candidate[field];
    const same = fieldText(expected) === fieldText(actual);
    if (same) {
      lines.push(`  OK    ${field} = ${fieldText(actual)}`);
    } else {
      differences += 1;
      lines.push(`  FAIL  ${field}: expected ${fieldText(expected)}, got ${fieldText(actual)}`);
    }
  }

  for (const field of REFERENCE_FIELDS) {
    if (referenceMode) {
      const same = fieldText(reference[field]) === fieldText(candidate[field]);
      if (same) {
        lines.push(`  OK    ${field} (reference mode) = ${fieldText(candidate[field])}`);
      } else {
        differences += 1;
        lines.push(
          `  FAIL  ${field} (reference mode): expected ${fieldText(reference[field])}, got ${fieldText(candidate[field])}`,
        );
      }
    } else {
      lines.push(
        `  SKIP  ${field} = ${fieldText(candidate[field])} (reference-only: recorded, never a pass; assert with --reference on the capture machine)`,
      );
    }
  }

  for (const field of PROVENANCE_FIELDS) {
    lines.push(`  INFO  ${field} = ${fieldText(candidate[field])} (provenance: recorded, not compared)`);
  }

  return {
    ok: differences === 0,
    exitCode: differences === 0 ? 0 : 1,
    differences,
    lines,
  };
}

// --------------------------------------------------------------------------
// The CLI paths (I/O + exit codes).
// --------------------------------------------------------------------------

async function runCapture() {
  const { probe, png, notes } = await capture();
  const manifest = buildManifest(probe, png);
  mkdirSync(BASELINE_DIR, { recursive: true });
  writeFileSync(BASELINE_JSON, `${JSON.stringify(manifest, null, 2)}\n`, "utf8");
  writeFileSync(BASELINE_PNG, png);
  for (const note of notes) process.stdout.write(`note: ${note}\n`);
  process.stdout.write(`baseline written:\n  ${BASELINE_JSON}\n  ${BASELINE_PNG}\n`);
  process.stdout.write(`${JSON.stringify(manifest, null, 2)}\n`);
  return 0;
}

async function runCheck(referenceMode) {
  // The ABSENT baseline is an ERROR, never a silent first capture: a check
  // that quietly created the reference it is about to judge would pass by
  // construction (design's wording fold, DS-023 (b)).
  if (!existsSync(BASELINE_JSON)) {
    process.stderr.write(
      `ERROR: no baseline at ${BASELINE_JSON} - --check never captures silently. ` +
        `Run the FIRST CAPTURE (owner step B2: node tools/capture-baseline.mjs) and commit the pair.\n`,
    );
    return 2;
  }
  const reference = readJson(BASELINE_JSON);
  const { probe, png } = await capture();
  const candidate = buildManifest(probe, png);

  const result = checkManifests(reference, candidate, referenceMode);
  process.stdout.write(
    `baseline ${referenceMode ? "--reference" : "--check"}: ${OBSERVED_FIELDS.length} observed fields compared${referenceMode ? ` + ${REFERENCE_FIELDS.length} reference-only field asserted` : `, ${REFERENCE_FIELDS.length} reference-only field skipped`}\n`,
  );
  for (const line of result.lines) process.stdout.write(`${line}\n`);
  if (result.ok) {
    process.stdout.write("RESULT: PASS - no observable moved.\n");
  } else {
    process.stdout.write(
      `RESULT: FAIL - ${result.differences} manifest difference(s) = the regression (see the diff above).\n`,
    );
  }
  return result.exitCode;
}

export async function main() {
  if (CHECK || REFERENCE) return runCheck(REFERENCE);
  if (existsSync(BASELINE_JSON) && !FORCE) {
    process.stderr.write(
      `ERROR: ${BASELINE_JSON} already exists - a golden reference moves only deliberately. ` +
        `Use --check to compare against it (or --force to replace it on purpose).\n`,
    );
    return 2;
  }
  return runCapture();
}

const invokedDirectly =
  process.argv[1] !== undefined && import.meta.url === pathToFileURL(process.argv[1]).href;
if (invokedDirectly) {
  main()
    .then((code) => {
      process.exit(code);
    })
    .catch((error) => {
      process.stderr.write(`ERROR: ${error instanceof Error ? error.message : String(error)}\n`);
      process.exit(2);
    });
}
