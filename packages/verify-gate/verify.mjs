#!/usr/bin/env node
// @mcnopper/verify-gate - the counted-zero verification gate as reusable
// tooling (the give-back map's "verification gate" row, C-007 / P2
// item 3). This is the DOCTRINE, generalized from MarkdownViewer's own
// `tools/verify.mjs`:
//
//   - the steps and their counting rules come from a CONFIG file
//     (`gate.config.json` by default) - nothing about a project is
//     hardcoded here;
//   - a diagnostic is never ignored by CONTENT - there is no
//     message-text allow-list anywhere in this file;
//   - the verdict is iff-exit: pass exactly when every step exited 0 AND
//     counted errors = 0 AND counted warnings = 0 - and the safety floor
//     holds: a non-zero exit can never count as zero (a counter that
//     under-counts must not pass);
//   - everything a run did lands in `gate-logs/` (one log per step) and
//     `gate-logs/summary.json` (the machine-readable verdict).
//
// The counting RULES are the named tools' real output shapes (fmt,
// clippy, build, test, eslint, deny - see the config schema in
// README.md); the optional npm license inventory rides a step (never a
// separate command) with its approved list read from the CONFIG - the
// licence policy is the project's, never this driver's.

import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const countMatches = (output, re) => (output.match(re) ?? []).length;

// ---------------------------------------------------------------------------
// The counting rules (the doctrine's heart). Each takes the step's exit
// code + combined output and returns counted `{ errors, warnings }`.
// Named after the tools whose output shapes they read - a config step
// names its rule.
// ---------------------------------------------------------------------------
export const counters = {
  // Non-empty diff (or a failure) => 1 error.
  fmt: ({ exit, output }) => ({
    errors: exit !== 0 || output.trim() !== "" ? 1 : 0,
    warnings: 0,
  }),
  // Lines starting ^warning: and ^error([ or ^error:.
  clippy: ({ output }) => ({
    errors: countMatches(output, /^warning:/gm) + countMatches(output, /^error(\[|:)/gm),
    warnings: 0,
  }),
  // rustc lines starting ^warning: and ^error.
  build: ({ output }) => ({
    errors: countMatches(output, /^warning:/gm) + countMatches(output, /^error/gm),
    warnings: 0,
  }),
  // exit != 0 or a FAILED result => error counted.
  test: ({ exit, output }) => {
    const failed = countMatches(output, /test result: FAILED/g);
    return { errors: exit !== 0 ? Math.max(1, failed) : failed, warnings: 0 };
  },
  // The summary "N problems (E errors, W warnings)"; both must be 0.
  eslint: ({ exit, output }) => {
    const matches = [...output.matchAll(/(\d+) problems? \((\d+) errors?, (\d+) warnings?\)/g)];
    if (matches.length === 0) {
      return { errors: exit !== 0 ? 1 : 0, warnings: 0 };
    }
    const [, , errors, warnings] = matches[matches.length - 1];
    return { errors: Number(errors), warnings: Number(warnings) };
  },
  // Any finding counts as an error (warn-severity findings included).
  deny: ({ exit, output }) => {
    const findings = countMatches(output, /^(?:error|warning)(?::|\[)/gm);
    return { errors: exit !== 0 ? Math.max(1, findings) : findings, warnings: 0 };
  },
  // Nothing counted but the exit - the honest floor for a tool whose
  // output has no machine-readable finding shape.
  exit: ({ exit }) => ({ errors: exit !== 0 ? 1 : 0, warnings: 0 }),
};

// ---------------------------------------------------------------------------
// The optional npm license inventory (the step-6 built-in, generalized):
// walk the RESOLVED lock, read each installed package's license field,
// and count off-list / missing expressions - BY LICENSE VALUE, never by
// package name, never by message text. The approved list is the
// PROJECT's: `gate.config.json`'s `approvedLicenses` (the licence policy
// never lives in this driver).
// ---------------------------------------------------------------------------
export function npmLicenseInventory(approved, repoRoot) {
  const errors = [];
  const counts = {};
  const offenders = [];
  let packages = 0;
  const manifest = join(repoRoot, "package.json");
  const lock = join(repoRoot, "package-lock.json");
  if (!existsSync(manifest) || !existsSync(lock)) {
    return {
      errors: 1,
      packages,
      counts,
      offenders,
      report: "npm license inventory: package.json / package-lock.json missing\n",
    };
  }
  const lockJson = JSON.parse(readFileSync(lock, "utf8"));
  const approvedSet = new Set(approved);
  for (const [key, entry] of Object.entries(lockJson.packages ?? {})) {
    if (key === "" || key.startsWith("node_modules/") === false) continue;
    if (entry.link === true) continue;
    packages += 1;
    const name = key.slice("node_modules/".length);
    const packageJson = join(repoRoot, key, "package.json");
    let license = null;
    try {
      license = JSON.parse(readFileSync(packageJson, "utf8")).license ?? null;
    } catch {
      // Unreadable package.json: the license stays unknown and is counted
      // below - never a crash on one bad package.
    }
    const id = typeof license === "string" ? license.trim() : null;
    counts[id ?? "(missing)"] = (counts[id ?? "(missing)"] ?? 0) + 1;
    // An OR expression passes when at least one alternative is approved;
    // an AND expression requires every part (the SPDX reading the gate
    // table states).
    const ok = id
      ? id
          .split(/\s+OR\s+/i)
          .some(
            (alt) =>
              alt
                .split(/\s+AND\s+/i)
                .every((part) => approvedSet.has(part.trim().replace(/^\(|\)$/g, ""))),
          )
      : false;
    if (!ok) {
      offenders.push({ name, license: id });
      errors.push(`${name}: ${id ?? "(missing)"}`);
    }
  }
  const report = [
    `npm license inventory - ${packages} packages, ${offenders.length} off-list/missing`,
    `approved: ${[...approvedSet].sort().join(", ")}`,
    ...errors,
    "",
  ].join("\n");
  return { errors: errors.length, packages, counts, offenders, report };
}

// ---------------------------------------------------------------------------
// The runner: steps from the config, logs per step, the iff-exit verdict.
// ---------------------------------------------------------------------------
export function runGate(config, repoRoot) {
  const logDir = join(repoRoot, "gate-logs");
  mkdirSync(logDir, { recursive: true });
  const results = [];
  for (const [index, step] of config.steps.entries()) {
    process.stdout.write(`[step ${index + 1}/${config.steps.length}] ${step.command}\n`);
    const startedAt = process.hrtime.bigint();
    const run = spawnSync(step.command, {
      cwd: repoRoot,
      shell: true,
      encoding: "utf8",
      maxBuffer: 256 * 1024 * 1024,
    });
    const output = `${run.stdout ?? ""}${run.stderr ?? ""}${
      run.error ? `\nerror: failed to spawn: ${run.error.message}\n` : ""
    }`;
    writeFileSync(join(logDir, `${step.id}.log`), output, "utf8");
    const exit = run.status ?? 1; // a failed spawn never passes
    const rule = counters[step.count];
    if (!rule) {
      throw new Error(`gate.config.json: step ${step.id} names unknown rule ${step.count}`);
    }
    let counted = run.error ? { errors: 1, warnings: 0 } : rule({ exit, output });
    // The safety floor: a non-zero exit with zero counted errors means the
    // counter under-counted - counted zero/zero must never pass by missing
    // something.
    if (exit !== 0 && counted.errors === 0) counted.errors = 1;

    let inventory;
    if (step.inventory) {
      inventory = npmLicenseInventory(config.approvedLicenses ?? [], repoRoot);
      counted = { errors: counted.errors + inventory.errors, warnings: counted.warnings };
      writeFileSync(join(logDir, `${step.id}-npm-licenses.log`), inventory.report, "utf8");
      process.stdout.write(
        `[step ${index + 1}/${config.steps.length}] npm license inventory - ` +
          `${inventory.packages} packages, ${inventory.offenders.length} off-list/missing ` +
          `(gate-logs/${step.id}-npm-licenses.log)\n`,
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
        ? {
            npm: {
              packages: inventory.packages,
              counts: inventory.counts,
              offenders: inventory.offenders,
            },
          }
        : {}),
    });
  }

  const totalErrors = results.reduce((sum, r) => sum + r.errors, 0);
  const totalWarnings = results.reduce((sum, r) => sum + r.warnings, 0);
  const ok = results.every((r) => r.exit === 0 && r.errors === 0 && r.warnings === 0);

  const header = ["step", "exit", "errors", "warnings"];
  const rows = results.map((r) => [r.id, String(r.exit), String(r.errors), String(r.warnings)]);
  const widths = header.map((h, i) => Math.max(h.length, ...rows.map((row) => row[i].length)));
  const line = (cells) => cells.map((c, i) => c.padEnd(widths[i])).join(" | ");
  process.stdout.write(`\n${line(header)}\n`);
  process.stdout.write(`${widths.map((w) => "-".repeat(w)).join("-+-")}\n`);
  for (const row of rows) process.stdout.write(`${line(row)}\n`);

  writeFileSync(
    join(logDir, "summary.json"),
    `${JSON.stringify(
      {
        driver: "@mcnopper/verify-gate",
        policy:
          "exit 0 AND counted errors = 0 AND counted warnings = 0 (no message-text suppression)",
        steps: results,
        totals: { errors: totalErrors, warnings: totalWarnings },
        ok,
      },
      null,
      2,
    )}\n`,
    "utf8",
  );
  process.stdout.write(
    `\nRESULT: ${ok ? "PASS" : "FAIL"} - ${totalErrors} error(s), ` +
      `${totalWarnings} warning(s) counted; details in gate-logs/\n`,
  );
  return { ok, totalErrors, totalWarnings };
}

// The CLI half - only when invoked as a script.
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const configPath = resolve(process.argv[2] ?? "gate.config.json");
  const repoRoot = dirname(configPath);
  let config;
  try {
    config = JSON.parse(readFileSync(configPath, "utf8"));
  } catch (error) {
    console.error(`verify-gate: cannot read ${configPath}: ${error.message}`);
    process.exit(2);
  }
  const verdict = runGate(config, repoRoot);
  process.exit(verdict.ok ? 0 : 1);
}
