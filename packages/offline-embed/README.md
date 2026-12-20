# @mcnopper/offline-embed

Ship **mermaid + KaTeX + highlight.js fully offline** in any app: the
pinned dist files, their license texts, a version manifest with
checksums, and one tiny copy API. No CDN, no network at runtime, no
build step for the consumer — the give-back map's "offline asset
bundler" row of [MarkdownViewer](https://github.com/McNopper/MarkdownViewer)
(C-007: "our architecture should be modular. that we can give things
back to the community.").

> **Status: prepared, published nowhere.** The package is assembled from
> the locked dependency tree and is `npm pack`-ready; it is not on npm or
> any registry until the owner decides otherwise.

## What ships

| Asset | Engine | License |
|---|---|---|
| `assets/mermaid.min.js` | mermaid (UMD) | MIT |
| `assets/katex.min.js`, `assets/katex.min.css`, `assets/fonts/` | KaTeX (UMD) | MIT |
| `assets/highlight.min.js` | highlight.js (assembled browser global, common languages) | BSD-3-Clause |
| `manifest.json` | every version + license + sha256 | — |
| `NOTICE.md` | the three engines' license texts, verbatim | — |

## Use it

```js
import { copyEmbed, manifest } from "@mcnopper/offline-embed";

// one call: assets/ + manifest + NOTICE land in your app's static dir
const received = copyEmbed("./public");
console.log(`embedded ${received.engines.length} engines`);
```

Or from the shell:

```sh
npx offline-embed ./public
```

Then reference the assets the way the engines document:

```html
<script src="assets/mermaid.min.js"></script>
<script src="assets/katex.min.js"></script>
<link rel="stylesheet" href="assets/katex.min.css" />
<script src="assets/highlight.min.js"></script>
```

`window.mermaid`, `window.katex` and `window.hljs` are then yours — the
same globals the engines' own CDN builds expose.

## Freshness (the promise, not luck)

The versions are pinned in `manifest.json` next to each file's sha256 —
what the manifest says IS what the package holds. The assembly reads the
**locked** dependency tree (never the network, never "latest"), and the
maintainer's SLA is MarkdownViewer's own: the bundled engines are
current at every release cut, or the gap carries a written rationale
(see `docs/system.md`, "Embedding freshness SLA").

## Assembling from source

This package is a build product of the MarkdownViewer repository:

```sh
npm ci
npm run build:offline-embed   # tools/gen-offline-embed.mjs -> packages/offline-embed/{assets,manifest.json,NOTICE.md}
npm pack packages/offline-embed   # the tarball, when the owner says publish
```

## License

MIT for this package's own code (`embed.mjs` and the manifest). The
bundled engines keep their own licenses — see `NOTICE.md`; every one of
them is redistributed unmodified.
