// tools/build-frontend.mjs — the frontend bundler config (design's Files
// row: "frontend build config (bundler config) | C8/build | exists since
// part 2 (2f7aaa5; read this pass)" — "typechecks the TypeScript tree
// (`tsc --noEmit`), transpiles it (mirror, render-surface, bridge) with the
// pinned `esbuild-wasm` into the static directory `tauri.conf.json` names
// (`dist/`), and copies the pinned `mermaid`/`katex`/`highlight.js` npm dist
// into the bundle (SW-003/Q-003: offline assets, pinned once in
// `package-lock.json`).
// No network imports; runs via `beforeBuildCommand`").
//
// Invoked by `npm run build` = tauri.conf.json's beforeBuildCommand /
// beforeDevCommand — not a seventh gate command (design's own note). The
// static directory tauri.conf.json names is `frontendDist` = ../dist, whose
// committed .gitkeep keeps a fresh checkout's `cargo build` (gate step 3)
// embedding a directory that exists before any bundle has run.
//
// The bundler is **esbuild-wasm** (pinned exact in package.json): the
// official esbuild build — MIT, ZERO dependencies beyond itself, one
// package-lock entry, no install scripts. The native `esbuild` package
// resolves 25 platform-variant packages in the lock, none of which is
// installed on any single machine, and the gate's npm inventory counts every
// absent node_modules package as a missing license *by construction*
// (system.md: a missing license field = one counted error), so only the wasm
// build passes step 6. Same API, same output, same source tree (FR-008).

import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  rmSync,
  statSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import esbuild from "esbuild-wasm";

const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const frontend = join(repoRoot, "frontend");
const dist = join(repoRoot, "dist");
const assets = join(dist, "assets");

function requireExists(path, hint) {
  if (!existsSync(path)) {
    throw new Error(`${path} does not exist — ${hint}`);
  }
}

// 1 — typecheck the whole TypeScript tree. Gate command 5 lints types
// without types (typescript-eslint's non-type-checked config — its contract);
// this is where type errors are caught, using the already-pinned
// `typescript` devDependency (no new npm entry).
const tsc = join(repoRoot, "node_modules", "typescript", "bin", "tsc");
requireExists(tsc, "run `npm ci` first");
const typecheck = spawnSync(process.execPath, [tsc, "--noEmit"], {
  cwd: repoRoot,
  stdio: "inherit",
});
if (typecheck.status !== 0) {
  throw new Error(`tsc --noEmit failed (exit ${typecheck.status ?? "spawn error"})`);
}
console.log("typecheck: tsc --noEmit clean");

// 2 — assemble the static tree: clean everything the build owns, keep the
// committed .gitkeep (see the header).
mkdirSync(dist, { recursive: true });
for (const entry of readdirSync(dist)) {
  if (entry !== ".gitkeep") {
    rmSync(join(dist, entry), { recursive: true, force: true });
  }
}
mkdirSync(assets, { recursive: true });

await esbuild.initialize({});
await esbuild.build({
  entryPoints: [join(frontend, "entry.ts")],
  bundle: true,
  format: "esm",
  target: "es2021",
  outfile: join(assets, "app.js"),
  // mermaid/katex are deliberately NOT bundled: design copies their pinned
  // dist files and the surface resolves the loaded UMD globals — the
  // offline bundle ships those files verbatim (SW-003 / Q-003).
});
console.log(`bundle: dist/assets/app.js (${statSync(join(assets, "app.js")).size} bytes)`);

// 3 — the pinned offline assets, straight from the locked npm tree.
const nodeModules = join(repoRoot, "node_modules");
const mermaidUmd = join(nodeModules, "mermaid", "dist", "mermaid.min.js");
const katexDist = join(nodeModules, "katex", "dist");
requireExists(mermaidUmd, "run `npm ci` first (pinned mermaid dist)");
requireExists(join(katexDist, "katex.min.css"), "run `npm ci` first (pinned katex dist)");
copyFileSync(mermaidUmd, join(assets, "mermaid.min.js"));
copyFileSync(join(katexDist, "katex.min.js"), join(assets, "katex.min.js"));
copyFileSync(join(katexDist, "katex.min.css"), join(assets, "katex.min.css"));
cpSync(join(katexDist, "fonts"), join(assets, "fonts"), { recursive: true });
console.log("assets: mermaid.min.js, katex.min.js, katex.min.css, fonts/");

// DS-018's one motion on the build side (FR-023): the highlight engine's
// browser asset lands beside mermaid.min.js/katex.min.js, same pinned-offline
// rule (SW-003/Q-003: package.json + lock, no network import, not a seventh
// gate command). MEASURED correction of design's copy-line assumption ("its
// npm-dist copy list gains `highlight.min.js`"): `highlight.js@11.12.0` ships
// `es/`+`lib/` sources and NO prebuilt `dist/` — unlike mermaid/katex — so the
// file is ASSEMBLED from the locked package with the same pinned esbuild-wasm
// instead of copied verbatim.
//
// O33 (T-070) widens the ASSEMBLY, not the motion: the entry is now a stdin
// module that imports the same `lib/common.js` this build has always
// bundled (the vendor's own common-languages entry: core + 36 languages incl.
// rust/ts/js; the same language set as the vendor's published browser build),
// pulls in the pinned third-party `highlightjs-lean4` grammar (Apache-2.0, 0
// dependencies — counted by the gate's npm inventory like every other lock
// entry) and REGISTERS it: `lean4` as the canonical id plus `lean` as an
// alias, because both fence labels must resolve (```lean4 and lean-lang.org's
// ```lean). The registered set is ONE asset with ONE registration call beside
// it — the language can never ship unregistered — and highlight.ts is
// untouched: an engine whose language set grew behind the same
// `hljs.getLanguage(tag)` gate behaves exactly as before for every other tag
// (unknown tag stays plain, by design).
//
// Two esbuild details keep this equivalent to the old `entryPoints` +
// `globalName` shape; both were measured with this pinned esbuild-wasm
// (metafile for the file, a vm evaluation for the global):
//   - `conditions: ["require"]` — a plain ESM `import` of the package's
//     `./lib/common` subpath resolves the package's `import` condition to
//     the ESM twin `es/common.js`; the require condition keeps the bundled
//     file `lib/common.js`, the entry this build used before O33.
//   - NO `globalName` — with one, esbuild assigns the entry's MODULE
//     NAMESPACE to the global, so `window.hljs` would become
//     `{ default: … }` with `getLanguage` undefined (measured). The entry
//     assigns the engine to `globalThis` itself; the observable contract for
//     index.html and highlight.ts is unchanged — `window.hljs` exposes
//     `getLanguage`/`highlight` directly, the global-script precedent's
//     load-order guarantee, exactly like the two UMD globals beside it.
requireExists(
  join(nodeModules, "highlight.js", "lib", "common.js"),
  "run `npm ci` first (pinned highlight.js package)",
);
requireExists(
  join(nodeModules, "highlightjs-lean4", "package.json"),
  "run `npm ci` first (pinned highlightjs-lean4 grammar)",
);
const hljsEntry = {
  contents: [
    `import hljs from "highlight.js/lib/common";`,
    `import lean4 from "highlightjs-lean4";`,
    `hljs.registerLanguage("lean4", lean4);`,
    `hljs.registerAliases(["lean"], { languageName: "lean4" });`,
    `globalThis.hljs = hljs;`,
    ``,
  ].join("\n"),
  loader: "js",
  resolveDir: repoRoot,
  sourcefile: "highlight-entry.js",
};
await esbuild.build({
  stdin: hljsEntry,
  bundle: true,
  format: "iife",
  target: "es2021",
  conditions: ["require"],
  minify: true,
  outfile: join(assets, "highlight.min.js"),
});
console.log(`assets: highlight.min.js (${statSync(join(assets, "highlight.min.js")).size} bytes)`);

// 4 — the committed markup becomes the static tree's index.
copyFileSync(join(frontend, "index.html"), join(dist, "index.html"));
console.log("dist/: index.html + assets/ assembled (static tree ready)");
