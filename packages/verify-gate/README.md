# @mcnopper/verify-gate

The **counted-zero verification gate** as reusable tooling — the
verification method MarkdownViewer runs before anything is called done,
extracted for the community (C-007: "our architecture should be modular.
that we can give things back to the community.").

> **Status: prepared, published nowhere.** `npm pack`-ready; not on npm
> until the owner decides otherwise.

## The doctrine (what makes it a *gate* and not a linter wrapper)

1. **Counted, not eyeballed.** Every step's output is reduced to counted
   `errors` / `warnings` by a named **counting rule** that matches the
   tool's real output shape. The verdict is the COUNT.
2. **No message-text suppression.** There is no allow-list of ignorable
   messages anywhere in the driver. A diagnostic is never ignored by
   content. The only exclusions are path scopes declared up front in the
   tool configs themselves.
3. **Iff-exit verdict.** PASS exactly when every step exited 0 AND
   counted errors = 0 AND counted warnings = 0 — and a safety floor: a
   non-zero exit can never count as zero (an under-counting counter must
   not pass).
4. **Everything is evidence.** One log per step and a machine-readable
   `gate-logs/summary.json` — a red run names what failed.

## Use it

```sh
npx verify-gate gate.config.json
```

The config names the steps and their rules (nothing about your project is
hardcoded in the driver):

```json
{
  "approvedLicenses": ["MIT", "Apache-2.0", "BSD-3-Clause"],
  "steps": [
    { "id": "1-test", "command": "cargo test --workspace", "count": "test" },
    { "id": "2-lint", "command": "npx eslint . --max-warnings=0", "count": "eslint" },
    { "id": "3-supply", "command": "cargo deny check licenses bans sources",
      "count": "deny", "inventory": true }
  ]
}
```

### The counting rules

| Rule | What it counts |
|---|---|
| `fmt` | a non-empty diff (or failure) = 1 error |
| `clippy` | `^warning:` and `^error[` / `^error:` lines |
| `build` | `^warning:` and `^error` lines |
| `test` | a `test result: FAILED` (or a non-zero exit) |
| `eslint` | the `N problems (E errors, W warnings)` summary |
| `deny` | any `error:`/`warning:`-prefixed finding (warn-severity counts) |
| `exit` | nothing but the exit code (the honest floor) |

### The npm license inventory (optional, `inventory: true`)

Runs **inside** the step it decorates (never a separate command): walks
the resolved lockfile, reads each installed package's license field and
counts off-list/missing expressions — **by license value, never by
package name**. The approved list is YOURS (`approvedLicenses` in the
config); the driver holds no policy of its own. OR-expressions pass when
one alternative is approved; AND-expressions require every part.

## The corpus

`corpus/` is a small, **licence-scrubbed** (CC0-1.0) set of synthetic
Markdown documents — every file is written for this package, none carries
third-party content. `corpus/manifest.json` says what each one exercises
(math delimiters, mermaid fences, GitHub alerts, front matter, hostile
HTML escaping, link schemes). Use it as the known-answer set when
validating a Markdown pipeline against this gate.

## Assembling from source

This package lives in the MarkdownViewer repository
(`packages/verify-gate/`); it is source, not a build product — `npm pack
packages/verify-gate` is the tarball, whenever the owner says publish.

## License

MIT (this driver's own code). The corpus is CC0-1.0 (see `corpus/LICENSE`).
