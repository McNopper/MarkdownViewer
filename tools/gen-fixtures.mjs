#!/usr/bin/env node
// Deterministic fixture generator — docs/system.md's fixture set:
// basic, mermaid, math, malformed, 100 KB, 1 MB, 10 MB — seeded (mulberry32)
// and size-asserted (exact byte counts). Output: fixtures/ (gitignored).
//
// The small four carry the requirement oracles' content (basic.md starts with
// "# Title" per FR-001/AC-001; malformed.md carries one broken mermaid fence
// and one unterminated math span per FR-007/AC-007; math.md carries $x^2$ and
// $$\int_0^1 x\,dx$$ per FR-004/FR-005). The three large ones are sized
// documents for the performance oracles (NFR-PERF-001, NFR-MEM-001 …).

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const outDir = join(repoRoot, "fixtures");

// Fixed seed: every machine that runs this script gets identical bytes (A-002).
const SEED = 0x4d564631; // "MVF1"

function mulberry32(seed) {
  let a = seed >>> 0;
  return function next() {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const byteLen = (s) => Buffer.byteLength(s, "utf8");

const SENTENCES = [
  "The quick brown fox jumps over the lazy dog while the renderer measures layout.",
  "Deterministic fixture text: every machine that runs the gate sees the same bytes.",
  "A viewer reads a document once and paints it once; nothing here is fetched at render time.",
  "Headings, tables, code and lists keep the parser honest across dialect boundaries.",
  "Speed budgets are confirmed numbers, measured on the pinned reference machine.",
  "Containment means a broken fragment never takes the rest of the document down.",
  "Offline assets are pinned once and bundled; the window never reaches for a network.",
  "The shell orchestrates and the core parses; neither of them knows about the other's host.",
];

function pick(rng, items) {
  return items[Math.floor(rng() * items.length)];
}

function paragraph(rng) {
  const sentences = 2 + Math.floor(rng() * 4);
  const parts = [];
  for (let i = 0; i < sentences; i += 1) parts.push(pick(rng, SENTENCES));
  return `${parts.join(" ")}\n\n`;
}

function specialSection(rng) {
  const variants = [
    `## Generated section ${Math.floor(rng() * 10000)}\n\n`,
    "| column a | column b | column c |\n| --- | --- | --- |\n| 1 | 2 | 3 |\n| 4 | 5 | 6 |\n\n",
    '```rust\nfn main() {\n    println!("hello");\n}\n```\n\n',
    "```mermaid\nflowchart TD\n    A[open file] --> B{readable?}\n    B -->|yes| C[render]\n```\n\n",
    "Inline math like $x^2 + y^2 = z^2$ stays inside the paragraph.\n\n",
    "$$\n\\int_0^1 x\\,dx = 1/2\n$$\n\n",
    "- first item\n- second item\n- third item\n\n",
    "- [x] checked task\n- [ ] open task\n\n",
  ];
  return pick(rng, variants);
}

function buildSizedDoc(targetBytes, rng) {
  const pieces = ["# Size fixture\n\n"];
  let size = byteLen(pieces[0]);
  while (size < targetBytes) {
    const piece = rng() < 0.2 ? specialSection(rng) : paragraph(rng);
    pieces.push(piece);
    size += byteLen(piece);
  }
  let doc = pieces.join("");
  if (byteLen(doc) > targetBytes) {
    // ASCII-only content: string length == byte length. Cut and terminate on
    // a newline so the fixture stays a line-oriented text file.
    doc = `${doc.slice(0, targetBytes - 1)}\n`;
  }
  if (byteLen(doc) !== targetBytes) {
    throw new Error(`size assertion failed: built ${byteLen(doc)} bytes, wanted ${targetBytes}`);
  }
  return doc;
}

const basic = [
  "# Title",
  "",
  "A short paragraph with **bold**, *emphasis*, `inline code`, and a [link](https://example.com).",
  "",
  "## A list",
  "",
  "- first item",
  "- second item",
  "",
  "| column a | column b |",
  "| --- | --- |",
  "| 1 | 2 |",
  "",
  "```js",
  'console.log("styled code block");',
  "```",
  "",
].join("\n");

const mermaid = [
  "# Mermaid fixture",
  "",
  "```mermaid",
  "flowchart TD",
  "    Start[Open file] --> Render[Render the payload]",
  "    Render --> Done[Visible document]",
  "```",
  "",
  "The diagram fence is above; this sentence stays ordinary text.",
  "",
].join("\n");

const math = [
  "# Math fixture",
  "",
  "Inline math $x^2$ and display math:",
  "",
  "$$\\int_0^1 x\\,dx$$",
  "",
  "Back to ordinary text.",
  "",
].join("\n");

const malformed = [
  "# Malformed fixture",
  "",
  "The rest of this document must still render: a *healthy* paragraph.",
  "",
  "```mermaid",
  "flowchart TD",
  "    A[unclosed bracket --> this mermaid source is invalid",
  "```",
  "",
  "Math that never closes: the cost is $5 and the paragraph keeps going normally.",
  "",
  "A trailing paragraph renders fine too.",
  "",
].join("\n");

const files = [
  ["basic.md", basic],
  ["mermaid.md", mermaid],
  ["math.md", math],
  ["malformed.md", malformed],
  ["100kb.md", buildSizedDoc(100 * 1024, mulberry32(SEED))],
  ["1mb.md", buildSizedDoc(1024 * 1024, mulberry32(SEED + 1))],
  ["10mb.md", buildSizedDoc(10 * 1024 * 1024, mulberry32(SEED + 2))],
];

mkdirSync(outDir, { recursive: true });

let total = 0;
for (const [name, content] of files) {
  const bytes = byteLen(content);
  writeFileSync(join(outDir, name), content, "utf8");
  total += bytes;
  console.log(`fixtures/${name}`.padEnd(24) + `${bytes} bytes`);
}
console.log(`${files.length} fixtures, ${total} bytes total (seed 0x${SEED.toString(16)})`);
