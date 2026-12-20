#!/usr/bin/env node
// @mcnopper/offline-embed - the copy API and CLI (the give-back map's
// "offline asset bundler" row, C-007 / O50). Node stdlib only: no
// dependency, no network, no project coupling - the package carries the
// pinned offline dists (`assets/`), their licenses (`NOTICE.md`) and a
// version manifest with checksums (`manifest.json`), and this module is
// the one way in.
//
// Invoked as a script it copies the embed into the given directory;
// imported as a module it exposes the same operation plus the manifest
// (the invoked-vs-imported split, the tools/gen-credits.mjs precedent).

import { copyFileSync, cpSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const packageRoot = dirname(fileURLToPath(import.meta.url));

/** The engines this package ships (the give-back map's trio). */
export const ENGINES = ["mermaid", "katex", "highlight.js"];

/** The version manifest - the pinned versions, their licenses and every
 *  file's sha256 (what the freshness SLA's face looks like downstream:
 *  what the manifest says IS what the package holds). */
export function manifest() {
  return JSON.parse(readFileSync(join(packageRoot, "manifest.json"), "utf8"));
}

/** Copy the whole embed (assets + manifest + NOTICE) into `targetDir`.
 *  Returns the manifest so a caller can log what it just received. The
 *  layout is flat and boring on purpose: `assets/` beside a document is
 *  the whole integration story for a static app. */
export function copyEmbed(targetDir) {
  const target = resolve(targetDir);
  mkdirSync(target, { recursive: true });
  cpSync(join(packageRoot, "assets"), join(target, "assets"), {
    recursive: true,
  });
  copyFileSync(
    join(packageRoot, "manifest.json"),
    join(target, "offline-embed-manifest.json"),
  );
  copyFileSync(
    join(packageRoot, "NOTICE.md"),
    join(target, "offline-embed-NOTICE.md"),
  );
  return manifest();
}

// The CLI half - only when invoked as a script, never when imported.
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const target = process.argv[2];
  if (!target) {
    console.error("usage: offline-embed <target-directory>");
    process.exit(2);
  }
  const result = copyEmbed(target);
  console.log(
    `offline-embed: copied ${result.engines.length} engines to ${resolve(target)}`,
  );
  for (const engine of result.engines) {
    console.log(`  ${engine.name} ${engine.version} (${engine.license})`);
  }
}
