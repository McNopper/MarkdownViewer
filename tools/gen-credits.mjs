#!/usr/bin/env node
// tools/gen-credits.mjs — the About credits generator (design DS-024 / W18
// step 1: "Generate (build plane, before the binary exists)").
//
// Source of truth = the manifests declare WHAT, the locks resolve WHICH
// VERSION WITH WHICH LICENSE:
//   - npm:      package.json's `dependencies` + `devDependencies`, versions
//               from the resolved `package-lock.json` tree, license read from
//               the installed package's `package.json` — the same read gate
//               step 6's inventory performs;
//   - Cargo:    the dependency sections of the four manifests that declare
//               any (the root Cargo.toml is the workspace definition only —
//               no `[dependencies]` section), versions from `Cargo.lock`,
//               licenses from `cargo metadata --offline --locked` (offline
//               keeps Q-003's no-network posture; cargo is already a gate
//               prerequisite). Workspace path crates are excepted — a package
//               with no registry `source` in the metadata is one of ours.
//
// Output = the committed `src-tauri/credits.txt`, DETERMINISTIC (fixed
// section order, entries sorted by name, license expressions carried
// verbatim) so re-runs are byte-identical and gate step 6's regenerate-and-
// compare is a meaningful freshness check. Node stdlib only — no new npm
// dependency, no new crate (C8's lane; linted by gate command 5 like every
// other `tools/*.mjs`).
//
// Invoked by `npm run build` (the build chain — beforeBuildCommand's lane, so
// a build can never embed stale credits) and imported in memory by
// `tools/verify.mjs` for gate step 6's in-step freshness check: this module
// WRITES only when it is the invoked script, never when imported.

import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { delimiter, dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import os from "node:os";

const scriptPath = fileURLToPath(import.meta.url);
const repoRoot = resolve(dirname(scriptPath), "..");
const CREDITS_REL = "src-tauri/credits.txt";
const CREDITS_PATH = join(repoRoot, ...CREDITS_REL.split("/"));

// Exactly DS-024's inputs: the npm manifest + its lock, the workspace lock,
// and the four Cargo manifests that declare dependencies. These are ALSO the
// freshness inputs gate step 6 compares against credits.txt's mtime — every
// file whose content can change what the credits say is listed here, once.
const NPM_MANIFEST = "package.json";
const NPM_LOCK = "package-lock.json";
const CARGO_LOCK = "Cargo.lock";
const TAURI_CONF = "src-tauri/tauri.conf.json";
const CARGO_MANIFESTS = [
  "src-tauri/Cargo.toml",
  "watcher/Cargo.toml",
  "mdcore/Cargo.toml",
  "ipc-contract/Cargo.toml",
];

const byName = (a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0);

function readJson(relative) {
  return JSON.parse(readFileSync(join(repoRoot, relative), "utf8"));
}

// rustup's install dir may postdate this process' PATH — same guard the
// gate driver uses, so a fresh machine resolves `cargo` too.
function cargoEnv() {
  const env = { ...process.env };
  const cargoBin = join(os.homedir(), ".cargo", "bin");
  const pathKey = Object.keys(env).find((key) => key.toLowerCase() === "path") ?? "Path";
  const current = env[pathKey] ?? "";
  if (!current.toLowerCase().includes(cargoBin.toLowerCase())) {
    env[pathKey] = `${cargoBin}${delimiter}${current}`;
  }
  return env;
}

// --- npm ---------------------------------------------------------------------------------

function npmEntries(dev) {
  const manifest = readJson(NPM_MANIFEST);
  const lock = readJson(NPM_LOCK);
  const declared = dev ? manifest.devDependencies ?? {} : manifest.dependencies ?? {};
  return Object.keys(declared)
    .sort(byName)
    .map((name) => {
      const locked = lock.packages?.[`node_modules/${name}`];
      if (!locked?.version) {
        throw new Error(`${NPM_LOCK}: no resolved version for \`${name}\` — run \`npm ci\``);
      }
      const installed = join(repoRoot, "node_modules", ...name.split("/"), "package.json");
      if (!existsSync(installed)) {
        throw new Error(`node_modules/${name} is not installed — run \`npm ci\``);
      }
      const { license } = JSON.parse(readFileSync(installed, "utf8"));
      if (typeof license !== "string" || license.trim() === "") {
        throw new Error(`node_modules/${name}: no usable license field`);
      }
      return { name, version: locked.version, license };
    });
}

// --- Cargo --------------------------------------------------------------------------------

function isDependencySection(section) {
  return ["dependencies", "build-dependencies", "dev-dependencies"].some(
    (kind) => section === kind || section.endsWith(`.${kind}`),
  );
}

// The dependency names the four manifests DECLARE (every section class —
// `[dependencies]`, `[build-dependencies]`, `[dev-dependencies]`, and their
// `[target.'…'.…]` spellings; DS-024's "safe reading of FR-026's 'declared
// for the application'"). Path/workspace entries are declared here too and
// are filtered by the metadata's registry `source` below.
function declaredCargoDependencies() {
  const names = new Set();
  for (const rel of CARGO_MANIFESTS) {
    let section = null;
    for (const rawLine of readFileSync(join(repoRoot, rel), "utf8").split("\n")) {
      const line = rawLine.trim();
      if (line.startsWith("#")) continue;
      if (line.startsWith("[")) {
        section = /^\[(.+)\]$/.exec(line)?.[1] ?? null;
        continue;
      }
      if (!section || !isDependencySection(section)) continue;
      const declaration = /^"?([A-Za-z0-9_.-]+)"?\s*=/.exec(line);
      if (declaration) names.add(declaration[1]);
    }
  }
  return [...names];
}

// Cargo.lock is what resolves "which version": name -> the locked version(s),
// read from the `[[package]]` blocks (the manifest's `version = "…"` line is
// skipped by requiring `name` first inside each block).
function cargoLockVersions() {
  const versions = new Map();
  let current = null;
  for (const rawLine of readFileSync(join(repoRoot, CARGO_LOCK), "utf8").split("\n")) {
    const line = rawLine.trim();
    if (line === "[[package]]") {
      current = null;
      continue;
    }
    const name = /^name = "(.+)"$/.exec(line);
    if (name) {
      current = name[1];
      continue;
    }
    const version = /^version = "(.+)"$/.exec(line);
    if (version && current) {
      if (!versions.has(current)) versions.set(current, []);
      versions.get(current).push(version[1]);
    }
  }
  return versions;
}

function cargoMetadata() {
  const cargoBin = join(os.homedir(), ".cargo", "bin");
  const cargo = existsSync(join(cargoBin, "cargo.exe"))
    ? join(cargoBin, "cargo.exe")
    : existsSync(join(cargoBin, "cargo"))
      ? join(cargoBin, "cargo")
      : "cargo";
  const run = spawnSync(cargo, ["metadata", "--offline", "--locked", "--format-version", "1"], {
    cwd: repoRoot,
    env: cargoEnv(),
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  const output = `${run.stdout ?? ""}${run.stderr ?? ""}`;
  if (run.status !== 0) {
    throw new Error(
      `cargo metadata --offline --locked failed (exit ${run.status}): ${output.trim()}`,
    );
  }
  return JSON.parse(run.stdout);
}

function cargoEntries() {
  const locked = cargoLockVersions();
  const packages = new Map(
    cargoMetadata().packages.map((pkg) => [`${pkg.name}@${pkg.version}`, pkg]),
  );
  const entries = [];
  for (const name of declaredCargoDependencies().sort(byName)) {
    const versions = locked.get(name);
    if (!versions?.length) {
      throw new Error(`${CARGO_LOCK}: no locked version for the declared crate \`${name}\``);
    }
    // A crate can lock more than once (different semver ranges); the direct
    // declaration resolves to the registry entry, so prefer one with a
    // `source`, then fall back to whatever the lock names.
    const candidates = versions.map((version) => packages.get(`${name}@${version}`));
    const resolved = candidates.find((pkg) => pkg?.source) ?? candidates.find(Boolean);
    if (!resolved) {
      throw new Error(`${CARGO_LOCK}: no metadata for \`${name}\` — is the registry cached?`);
    }
    if (!resolved.source) continue; // our own workspace path crate (DS-024's exception)
    if (typeof resolved.license !== "string" || resolved.license.trim() === "") {
      throw new Error(`\`${name} ${resolved.version}\`: no license field in its manifest`);
    }
    entries.push({ name, version: resolved.version, license: resolved.license });
  }
  return entries;
}

// --- the file -----------------------------------------------------------------------------

function sectionEntries(entries) {
  return entries.map((entry) => `${entry.name} ${entry.version} — ${entry.license}`);
}

// The whole file, byte for byte — the single definition of credits.txt, so
// the generator's write and gate step 6's in-memory freshness check can
// never drift apart. A blank line between the header and each section keeps
// the dialog readable; nothing else may vary between runs.
export function renderCredits() {
  const version = readJson(TAURI_CONF).version;
  // P1 item 4 (FR-049): the BUNDLED ENGINES line - the versions of the
  // offline-embedded assets (the freshness SLA's subject), read from the
  // same locked tree as everything below and placed at the TOP of the
  // dialog where trust looks first: "always current embeddings" made
  // VISIBLE (no updater by purpose - the version line is the promise's
  // face). Deterministic like the rest: the locks decide, so re-runs are
  // byte-identical and gate step 6's compare keeps it honest.
  const prod = npmEntries(false);
  const dev = npmEntries(true);
  const engines = ["mermaid", "katex", "highlight.js"].map((name) => {
    const entry =
      prod.find((candidate) => candidate.name === name) ??
      dev.find((candidate) => candidate.name === name);
    if (!entry) {
      throw new Error(
        `the bundled engine \`${name}\` is missing from the locked tree - the About line cannot name it`,
      );
    }
    return `${entry.name} ${entry.version}`;
  });
  const lines = [
    `MarkdownViewer ${version} - a cross-platform Markdown viewer.`,
    // O35 (the owner's credits: Norbert Nopper) - a STATIC line of the output
    // structure, never an input, so no manifest edit can drop it and every
    // regeneration re-emits it. Labeled, it reads as an entry of its own in
    // the About dialog: identity line, author, then what the list is.
    "Author: Norbert Nopper",
    `Bundled engines: ${engines.join(", ")}`,
    "Third-party components and their licenses, from the locked tree.",
    "",
    "npm",
    ...sectionEntries(npmEntries(false)),
    "",
    "npm dev",
    ...sectionEntries(npmEntries(true)),
    "",
    "Cargo",
    ...sectionEntries(cargoEntries()),
  ];
  return `${lines.join("\n")}\n`;
}

// Gate step 6's in-step freshness check (DS-024: "regenerates in memory and
// compares with the committed file — stale or mismatched ⇒ a COUNTED ERROR
// inside step 6 … the gate's report names the remedy"). TWO conditions, both
// counted, because both mean the same thing — the committed file is not what
// the tree produces now:
//   - mismatched: the committed bytes differ from a fresh generation
//     (a manifest/lock edit made without a regeneration);
//   - stale: an input is NEWER than credits.txt (a manifest touched after
//     the file was written — the tell a regeneration was skipped).
// Returns `{ errors, report }`; `errors` is what the driver adds to step 6's
// counted total.
export function creditsFreshness() {
  const errors = [];
  const lines = [
    "credits freshness (step 6, built-in — no seventh command; DS-024)",
    `committed: ${CREDITS_REL}`,
  ];

  let committed = null;
  try {
    committed = readFileSync(CREDITS_PATH, "utf8");
  } catch (error) {
    errors.push(`credits.txt is missing or unreadable (${error.message})`);
  }

  if (committed !== null) {
    let regenerated = null;
    try {
      regenerated = renderCredits();
    } catch (error) {
      errors.push(`regeneration from the manifests + locks FAILED (${error.message})`);
    }
    if (regenerated !== null) {
      if (regenerated === committed) {
        lines.push("regenerate-and-compare: MATCH — the committed file is what the locks produce now");
      } else {
        lines.push("regenerate-and-compare: MISMATCH — the committed file differs from the tree");
        errors.push("credits.txt is out of step with the manifests + locks (mismatched content)");
      }
    }

    const creditsMtime = statSync(CREDITS_PATH).mtimeMs;
    const stale = [];
    for (const relativeInput of [NPM_MANIFEST, NPM_LOCK, TAURI_CONF, CARGO_LOCK, ...CARGO_MANIFESTS]) {
      const path = join(repoRoot, relativeInput);
      if (existsSync(path) && statSync(path).mtimeMs > creditsMtime) stale.push(relativeInput);
    }
    if (stale.length > 0) {
      lines.push(`stale: ${stale.length} input(s) newer than ${CREDITS_REL}:`);
      for (const input of stale) lines.push(`  ${input}`);
      errors.push(`${CREDITS_REL} is STALE — newer inputs exist (run the generator)`);
    } else {
      lines.push("input mtimes: no input is newer than the committed file");
    }
  }

  lines.push(`errors: ${errors.length}`);
  for (const error of errors) lines.push(`  ${error}`);
  lines.push(
    `remedy: run \`node tools/gen-credits.mjs\` (or \`npm run build\`) and commit the regenerated ${CREDITS_REL}`,
  );

  return { errors: errors.length, report: `${lines.join("\n")}\n` };
}

// Writing happens only when this file IS the invoked script: `npm run build`
// regenerates the committed file, while gate step 6 imports the module and
// must never write from inside the gate.
if (process.argv[1] && resolve(process.argv[1]) === scriptPath) {
  try {
    const credits = renderCredits();
    writeFileSync(CREDITS_PATH, credits, "utf8");
    // Every entry line reads `name version — license`; the header's first
    // line happens to share that shape, so the count starts after it — the
    // `Author:` line carries no ` — ` and can never count as an entry.
    const entries = credits
      .split("\n")
      .slice(1)
      .filter((line) => /^\S+ \S+ — /.test(line)).length;
    process.stdout.write(
      `credits: wrote ${relative(repoRoot, CREDITS_PATH)} (${entries} entries, ${credits.split("\n").length - 1} lines)\n`,
    );
  } catch (error) {
    process.stderr.write(`credits: FAILED — ${error.message}\n`);
    process.exit(1);
  }
}
