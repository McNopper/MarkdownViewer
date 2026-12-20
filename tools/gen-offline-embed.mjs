#!/usr/bin/env node
// tools/gen-offline-embed.mjs - the offline-embed package's assembler
// (the give-back map's "offline asset bundler" row, C-007 / O50 / P2
// item 1): turns the LOCKED dependency tree into the npm-ready package
// `packages/offline-embed/` - the pinned offline dists of mermaid +
// KaTeX + highlight.js, their license texts (NOTICE.md) and a version
// manifest with per-file sha256 (manifest.json).
//
// Rules this script keeps (the repo's own):
//   - the LOCKED tree is the only source (node_modules as `npm ci` laid
//     it out - never the network, never "latest"); the versions the
//     manifest names are the versions package-lock.json resolved;
//   - DETERMINISTIC output (sorted walks, no timestamps) so a re-run is
//     byte-identical and a freshness check is meaningful (the
//     gen-credits.mjs precedent);
//   - Node stdlib + the PINNED esbuild-wasm only (the same tool
//     build-frontend.mjs assembles the highlight.js browser global with;
//     highlight.js ships sources and no prebuilt dist - measured, see the
//     note there). No new dependency, no install script (C8's lane);
//   - this script WRITES only when invoked, never when imported.
//
// The generated parts (assets/, manifest.json, NOTICE.md) are build
// products and gitignored; the package's own files (package.json,
// embed.mjs, README.md, LICENSE) are committed. `npm run
// build:offline-embed` assembles; `npm pack packages/offline-embed` is
// the tarball - prepared, published NOWHERE (the owner's rule).

import esbuild from "esbuild-wasm";
import { createHash } from "node:crypto";
import {
  copyFileSync,
  cpSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const scriptPath = fileURLToPath(import.meta.url);
const repoRoot = resolve(dirname(scriptPath), "..");
const nodeModules = join(repoRoot, "node_modules");
const packageRoot = join(repoRoot, "packages", "offline-embed");
const assets = join(packageRoot, "assets");

/** The engines the package ships - the give-back map's trio. */
const ENGINES = [
  { name: "mermaid", license: "MIT" },
  { name: "katex", license: "MIT" },
  { name: "highlight.js", license: "BSD-3-Clause" },
];

function installedVersion(name) {
  const manifest = JSON.parse(
    readFileSync(join(nodeModules, name, "package.json"), "utf8"),
  );
  return manifest.version;
}

function licenseText(name) {
  return readFileSync(join(nodeModules, name, "LICENSE"), "utf8");
}

function sha256(path) {
  return createHash("sha256").update(readFileSync(path)).digest("hex");
}

/** Every file under `root`, sorted, as `{ path, bytes, sha256 }` - the
 *  manifest's file table (what the SLA's downstream face reads). */
function fileList(root) {
  const out = [];
  const walk = (dir) => {
    for (const entry of readdirSync(dir, { withFileTypes: true }).sort(
      (a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0),
    )) {
      const full = join(dir, entry.name);
      if (entry.isDirectory()) {
        walk(full);
      } else {
        out.push({
          path: relative(root, full).replaceAll("\\", "/"),
          bytes: statSync(full).size,
          sha256: sha256(full),
        });
      }
    }
  };
  walk(root);
  return out;
}

// 1 - the copied dists (mermaid + KaTeX: the UMD families ship their
// browser builds, copied VERBATIM - the build-frontend.mjs rule).
mkdirSync(assets, { recursive: true });
copyFileSync(
  join(nodeModules, "mermaid", "dist", "mermaid.min.js"),
  join(assets, "mermaid.min.js"),
);
copyFileSync(
  join(nodeModules, "katex", "dist", "katex.min.js"),
  join(assets, "katex.min.js"),
);
copyFileSync(
  join(nodeModules, "katex", "dist", "katex.min.css"),
  join(assets, "katex.min.css"),
);
cpSync(join(nodeModules, "katex", "dist", "fonts"), join(assets, "fonts"), {
  recursive: true,
});

// 2 - the assembled browser global (highlight.js ships sources and no
// prebuilt dist - the build-frontend.mjs measurement). The VANILLA common
// set here: the community package carries the engine's own language
// bundle, not this viewer's extra grammars.
await esbuild.initialize({});
await esbuild.build({
  stdin: {
    contents: [
      `import hljs from "highlight.js/lib/common";`,
      `globalThis.hljs = hljs;`,
    ].join("\n"),
    loader: "js",
    resolveDir: repoRoot,
    sourcefile: "offline-embed-highlight-entry.js",
  },
  bundle: true,
  format: "iife",
  target: "es2021",
  conditions: ["require"],
  minify: true,
  outfile: join(assets, "highlight.min.js"),
});

// 3 - NOTICE.md: the three license texts VERBATIM (redistribution keeps
// each engine's own terms beside its bytes).
const notices = [
  "# Third-party notices",
  "",
  "`@mcnopper/offline-embed` redistributes these components UNMODIFIED;",
  "each keeps its own license, quoted verbatim below.",
  "",
];
for (const engine of ENGINES) {
  notices.push(`## ${engine.name} ${installedVersion(engine.name)} - ${engine.license}`, "");
  notices.push(licenseText(engine.name).trim(), "");
}
writeFileSync(join(packageRoot, "NOTICE.md"), `${notices.join("\n").trim()}\n`);

// 4 - manifest.json: the versions + licenses + every shipped file's
// checksum - "what the manifest says IS what the package holds".
const manifest = {
  name: "@mcnopper/offline-embed",
  source: "the locked dependency tree (package-lock.json), never the network",
  engines: ENGINES.map((engine) => ({
    name: engine.name,
    version: installedVersion(engine.name),
    license: engine.license,
  })),
  files: fileList(assets),
};
writeFileSync(
  join(packageRoot, "manifest.json"),
  `${JSON.stringify(manifest, null, 2)}\n`,
);

console.log(
  `offline-embed: ${manifest.engines.map((e) => `${e.name} ${e.version}`).join(", ")}; ${manifest.files.length} files in assets/`,
);
