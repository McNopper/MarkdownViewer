#!/usr/bin/env node
// Gate driver — docs/system.md's verification gate (SW-008, NFR-QA-001, AC-014).
//
// Runs the six gate steps in order, captures each step's full stdout+stderr
// into gate-logs/<step>.log, counts diagnostics per tool (the gate table's
// counting rules), prints a summary table plus gate-logs/summary.json, and
// exits 0 iff every step exited 0 AND counted errors = 0 AND counted
// warnings = 0 (counted zero/zero).
//
// No suppression: this driver has NO message-text allow-list — a diagnostic
// counts by its severity marker, never filtered by content. The only
// exclusions are path scopes declared up front in the tool configs
// (eslint.config.js ignores), exactly as system.md's no-suppression rule says.
//
// Step 6 also carries the driver's TWO BUILT-IN checks (system.md's decision:
// inside step 6, no seventh command): the npm license inventory — the resolved
// package-lock.json tree is walked, each installed package's license field is
// read and matched against system.md's approved list — counted by license id,
// never suppressed by package name or message text — and, since the O26/O27
// round (DS-024), the About CREDITS freshness check: `tools/gen-credits.mjs`
// regenerates the file in memory and compares it with the committed
// `src-tauri/credits.txt` (plus the input-mtime staleness tell), stale or
// mismatched ⇒ a counted error here, remedy named in the step's report.

import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { delimiter, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import os from "node:os";

import { creditsFreshness } from "./gen-credits.mjs";

const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const logDir = join(repoRoot, "gate-logs");
mkdirSync(logDir, { recursive: true });

// rustup's install dir may postdate this process' PATH — make the gate robust
// for a fresh machine (setup step: rustup, per system.md's prerequisites).
// Windows env keys are case-insensitive but a spread object is not: reuse the
// existing `Path`-style key so the child never ends up with a second, shorter
// variant that shadows the real PATH.
function spawnEnv() {
  const env = { ...process.env };
  const cargoBin = join(os.homedir(), ".cargo", "bin");
  const pathKey = Object.keys(env).find((key) => key.toLowerCase() === "path") ?? "Path";
  const current = env[pathKey] ?? "";
  if (!current.toLowerCase().includes(cargoBin.toLowerCase())) {
    env[pathKey] = `${cargoBin}${delimiter}${current}`;
  }
  return env;
}

const countMatches = (output, re) => (output.match(re) ?? []).length;

// ---------------------------------------------------------------------------
// Step 6's built-in npm license inventory (C-005 / O9 — system.md's gate
// section owns this list; this constant MIRRORS it, exactly as deny.toml
// mirrors it for the Cargo tree). A change to the policy is a visible diff in
// all three places — docs/system.md, deny.toml, this constant — never a quiet
// drop. Counting is by license id: no package-name suppression, no
// message-text allow-list.
// ---------------------------------------------------------------------------
const APPROVED_LICENSES = new Set([
  "MIT",
  "Apache-2.0",
  "Apache-2.0 WITH LLVM-exception",
  "BSD-3-Clause",
  "BSD-2-Clause",
  "0BSD",
  "Zlib",
  "Unicode-3.0",
  "MPL-2.0",
  "CC0-1.0",
  "MIT-0",
  "Unlicense",
  "ISC",
  "Python-2.0",
  "BSL-1.0",
  "BlueOak-1.0.0",
]);

// SPDX expression semantics (system.md): an `OR` passes when at least one
// alternative is approved, an `AND` requires every part. Parens are grouping
// only; each term must be an approved id verbatim (incl. `X WITH Y` forms).
function licenseApproved(expression) {
  if (typeof expression !== "string" || expression.trim() === "") return false;
  const normalized = expression.replace(/[()]/g, " ").replace(/\s+/g, " ").trim();
  return normalized
    .split(/\s+OR\s+/)
    .some((alternative) =>
      alternative
        .split(/\s+AND\s+/)
        .every((term) => APPROVED_LICENSES.has(term.trim())),
    );
}

// Walk the RESOLVED package-lock.json tree (root entry + link entries skipped)
// and read each node_modules package's license field — system.md's rule:
// "every entry of the resolved package-lock.json tree SHALL have its license
// read from node_modules/<pkg>/package.json". An unreadable/missing file or
// license field, or an off-list id, is a COUNTED ERROR — one per package.
function npmLicenseInventory() {
  const lock = JSON.parse(readFileSync(join(repoRoot, "package-lock.json"), "utf8"));
  const counts = new Map(); // license id -> package count
  const offenders = []; // { entry, license, source }
  let packages = 0;

  for (const [entry, meta] of Object.entries(lock.packages ?? {})) {
    if (entry === "" || meta.link === true) continue; // project root / workspace links
    packages += 1;

    let license;
    const source = `${entry}/package.json`;
    try {
      license = JSON.parse(readFileSync(join(repoRoot, entry, "package.json"), "utf8")).license;
    } catch {
      license = undefined; // absent from disk / unreadable ⇒ missing, counted below
    }

    if (typeof license === "string" && license.trim() !== "") {
      if (licenseApproved(license)) {
        counts.set(license, (counts.get(license) ?? 0) + 1);
        continue;
      }
      offenders.push({ entry, license, source, reason: "off-list license id" });
    } else {
      offenders.push({
        entry,
        license: license === undefined ? "MISSING" : JSON.stringify(license),
        source,
        reason: "missing/unparseable license field",
      });
    }
  }

  const lines = [
    "npm license inventory (step 6, built-in — no seventh command)",
    `approved list: ${APPROVED_LICENSES.size} SPDX ids (docs/system.md gate section)`,
    `resolved tree: ${packages} package-lock.json entries checked`,
    "counts by license id:",
    ...[...counts.entries()]
      .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
      .map(([id, n]) => `  ${id}: ${n}`),
    `off-list/missing: ${offenders.length}`,
    ...offenders.map((o) => `  ${o.entry}: ${o.license} (${o.reason}; ${o.source})`),
  ];

  return {
    packages,
    counts: Object.fromEntries([...counts.entries()].sort((a, b) => a[0].localeCompare(b[0]))),
    offenders,
    errors: offenders.length,
    report: `${lines.join("\n")}\n`,
  };
}

// Per-tool counting, straight from system.md's gate table:
const counters = {
  // 1 — non-empty diff => 1 error counted.
  fmt: ({ exit, output }) => ({
    errors: exit !== 0 || output.trim() !== "" ? 1 : 0,
    warnings: 0,
  }),
  // 2 — lines starting ^warning: and ^error([ or ^error:
  clippy: ({ output }) => ({
    errors: countMatches(output, /^warning:/gm) + countMatches(output, /^error(\[|:)/gm),
    warnings: 0,
  }),
  // 3 — rustc lines starting ^warning: and ^error.
  build: ({ output }) => ({
    errors: countMatches(output, /^warning:/gm) + countMatches(output, /^error/gm),
    warnings: 0,
  }),
  // 4 — exit != 0 or a FAILED result => error counted.
  test: ({ exit, output }) => {
    const failed = countMatches(output, /test result: FAILED/g);
    return { errors: exit !== 0 ? Math.max(1, failed) : failed, warnings: 0 };
  },
  // 5 — the summary "N problems (E errors, W warnings)"; both must be 0.
  //     (A clean eslint run prints nothing at all: exit 0, nothing counted.)
  eslint: ({ exit, output }) => {
    const matches = [...output.matchAll(/(\d+) problems? \((\d+) errors?, (\d+) warnings?\)/g)];
    if (matches.length === 0) {
      return { errors: exit !== 0 ? 1 : 0, warnings: 0 };
    }
    const [, , errors, warnings] = matches[matches.length - 1];
    return { errors: Number(errors), warnings: Number(warnings) };
  },
  // 6 — any finding counts as an error (warn-severity findings included).
  deny: ({ exit, output }) => {
    const findings = countMatches(output, /^(?:error|warning)(?::|\[)/gm);
    return { errors: exit !== 0 ? Math.max(1, findings) : findings, warnings: 0 };
  },
};

const steps = [
  { id: "1-fmt", command: "cargo fmt --all -- --check", count: counters.fmt },
  {
    id: "2-clippy",
    command: "cargo clippy --workspace --all-targets --all-features -- -D warnings",
    count: counters.clippy,
  },
  { id: "3-build", command: "cargo build --release --workspace", count: counters.build },
  { id: "4-test", command: "cargo test --workspace", count: counters.test },
  { id: "5-eslint", command: "npx eslint . --max-warnings=0", count: counters.eslint },
  {
    id: "6-deny",
    command: "cargo deny check licenses bans sources",
    count: counters.deny,
    // system.md: both built-ins are counted INSIDE step 6 — no 7th command.
    // Same iff-exit rule: any off-list/missing license ⇒ counted error ⇒
    // this step's counted errors > 0 ⇒ gate exit ≠ 0.
    inventory: true,
    // DS-024 (T-046): the About credits' freshness rides the same step —
    // regenerate-in-memory vs the committed src-tauri/credits.txt, plus the
    // input-mtime staleness tell; stale or mismatched ⇒ counted error.
    credits: true,
  },
];

const results = [];
for (const [index, step] of steps.entries()) {
  process.stdout.write(`[step ${index + 1}/${steps.length}] ${step.command}\n`);
  const startedAt = process.hrtime.bigint();
  const run = spawnSync(step.command, {
    cwd: repoRoot,
    env: spawnEnv(),
    shell: true,
    encoding: "utf8",
    maxBuffer: 256 * 1024 * 1024,
  });
  const output = `${run.stdout ?? ""}${run.stderr ?? ""}${
    run.error ? `\nerror: failed to spawn: ${run.error.message}\n` : ""
  }`;
  writeFileSync(join(logDir, `${step.id}.log`), output, "utf8");

  const exit = run.status ?? 1; // null status (spawn failure / kill) never passes
  let counted = run.error
    ? { errors: 1, warnings: 0 }
    : step.count({ exit, output });
  // Safety floor: a non-zero exit with zero counted errors means the counter
  // under-counted — counted zero/zero must never pass by missing something.
  if (exit !== 0 && counted.errors === 0) counted.errors = 1;

  // Step 6's built-in npm license inventory: runs alongside cargo-deny and
  // adds its own counted errors to this step (never a separate command).
  let inventory;
  if (step.inventory) {
    inventory = npmLicenseInventory();
    counted = {
      errors: counted.errors + inventory.errors,
      warnings: counted.warnings,
    };
    writeFileSync(join(logDir, `${step.id}-npm-licenses.log`), inventory.report, "utf8");
    process.stdout.write(
      `[step 6/6] npm license inventory — ${inventory.packages} packages, ` +
        `${inventory.offenders.length} off-list/missing (gate-logs/${step.id}-npm-licenses.log)\n`,
    );
  }

  // Step 6's built-in CREDITS freshness check (DS-024, the in-step precedent
  // above): the generator regenerates the About credits in memory from the
  // manifests + both locks and compares them with the committed file; a
  // stale or mismatched credits.txt is a COUNTED ERROR in this very step —
  // never a seventh command — and the step's report names the remedy.
  let credits;
  if (step.credits) {
    credits = creditsFreshness();
    counted = {
      errors: counted.errors + credits.errors,
      warnings: counted.warnings,
    };
    writeFileSync(join(logDir, `${step.id}-credits.log`), credits.report, "utf8");
    process.stdout.write(
      `[step 6/6] credits freshness — ${credits.errors} error(s) ` +
        `(gate-logs/${step.id}-credits.log)\n`,
    );
  }

  results.push({
    id: step.id,
    command: step.command,
    exit,
    errors: counted.errors,
    warnings: counted.warnings,
    seconds: Math.round(Number(process.hrtime.bigint() - startedAt) / 1e6) / 1000,
    log: `gate-logs/${step.id}.log`,
    ...(inventory
      ? { npm: { packages: inventory.packages, counts: inventory.counts, offenders: inventory.offenders } }
      : {}),
    ...(credits ? { credits: { errors: credits.errors } } : {}),
  });
}

const totalErrors = results.reduce((sum, r) => sum + r.errors, 0);
const totalWarnings = results.reduce((sum, r) => sum + r.warnings, 0);
const ok = results.every((r) => r.exit === 0 && r.errors === 0 && r.warnings === 0);

const header = ["step", "exit", "errors", "warnings"];
const rows = results.map((r) => [r.id, String(r.exit), String(r.errors), String(r.warnings)]);
const widths = header.map((h, i) => Math.max(h.length, ...rows.map((row) => row[i].length)));
const line = (cells) => cells.map((c, i) => c.padEnd(widths[i])).join(" | ");
console.log(`\n${line(header)}`);
console.log(widths.map((w) => "-".repeat(w)).join("-+-"));
for (const row of rows) console.log(line(row));

writeFileSync(
  join(logDir, "summary.json"),
  `${JSON.stringify(
    {
      driver: "tools/verify.mjs",
      policy: "exit 0 AND counted errors = 0 AND counted warnings = 0 (no message-text suppression)",
      steps: results,
      totals: { errors: totalErrors, warnings: totalWarnings },
      ok,
    },
    null,
    2,
  )}\n`,
  "utf8",
);

console.log(
  `\nRESULT: ${ok ? "PASS" : "FAIL"} — ${totalErrors} error(s), ${totalWarnings} warning(s) counted; details in gate-logs/`,
);
process.exit(ok ? 0 : 1);
