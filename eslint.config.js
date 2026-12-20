import js from "@eslint/js";
import tseslint from "typescript-eslint";

const globalApiBanMessage =
  "DS-002: the global Tauri API is banned — withGlobalTauri is pinned false; bridge/ imports @tauri-apps/api instead (D5).";

const tauriImportBan = {
  group: ["@tauri-apps", "@tauri-apps/*", "@tauri-apps/**"],
  message:
    "D4/D5: Tauri APIs may be imported only by frontend/bridge — the bridge is the sole frontend importer.",
};

// Every file class command 5 lints: JS *and* TypeScript. Before
// typescript-eslint's parser joined this config, `eslint .` skipped *.ts with
// "File ignored because no matching configuration was supplied" — the DS-002 /
// D4/D5 rules below then bound JS only, which is the T-002 F1 hole this file
// closes. The rule forms themselves are unchanged; they now bind both classes.
const lintedFiles = ["**/*.js", "**/*.mjs", "**/*.cjs", "**/*.ts", "**/*.tsx"];

// The frontend browser globals the render surface may touch (DS-002 bans
// __TAURI__ via no-restricted-*, not via these).
const frontendGlobals = {
  window: "readonly",
  document: "readonly",
  console: "readonly",
  CustomEvent: "readonly",
  KeyboardEvent: "readonly",
  setTimeout: "readonly",
  clearTimeout: "readonly",
};

export default [
  {
    // Declared path scopes (system.md's no-suppression rule): third-party and
    // generated trees are excluded here, by path, up front — never by message text.
    ignores: [
      "node_modules/**",
      "dist/**",
      "target/**",
      "gate-logs/**",
      "fixtures/**",
      "frontend/assets/**",
      "packages/offline-embed/assets/**",
    ],
  },
  js.configs.recommended,
  // typescript-eslint's flat configs: the TS parser + the TS rule set for the
  // *.ts/*.tsx classes (its `eslint-recommended` block turns the core rules off
  // that misfire on TypeScript syntax). Deliberately the NON-type-checked
  // `recommended` — no parserOptions.project/tsconfig is required to lint, and
  // command 5 stays a fast offline lint (type-aware linting is a design-time
  // choice for a later ticket, not this gate's contract).
  ...tseslint.configs.recommended,
  {
    files: lintedFiles,
    languageOptions: {
      ecmaVersion: "latest",
      sourceType: "module",
    },
    rules: {
      // D4/D5: @tauri-apps/* outside bridge/ (the exception block below).
      "no-restricted-imports": ["error", { patterns: [tauriImportBan] }],
      // DS-002 catcher 2 — the bare global identifiers, named exactly:
      "no-restricted-globals": [
        "error",
        { name: "__TAURI__", message: globalApiBanMessage },
        { name: "__TAURI_INTERNALS__", message: globalApiBanMessage },
      ],
      // DS-002 catcher 2 — the window.-qualified property forms, named exactly:
      "no-restricted-properties": [
        "error",
        { object: "window", property: "__TAURI__", message: globalApiBanMessage },
        { object: "window", property: "__TAURI_INTERNALS__", message: globalApiBanMessage },
      ],
      // DS-002 catcher 2 — remaining qualified forms: window.__TAURI__… (any
      // property starting with the identifier), the computed
      // window["__TAURI__"] form, and the globalThis equivalents.
      "no-restricted-syntax": [
        "error",
        {
          selector: "MemberExpression[object.name='window'][property.name=/^__TAURI/]",
          message: globalApiBanMessage,
        },
        {
          selector: "MemberExpression[object.name='window'][property.value=/^__TAURI/]",
          message: globalApiBanMessage,
        },
        {
          selector: "MemberExpression[object.name='globalThis'][property.name=/^__TAURI/]",
          message: globalApiBanMessage,
        },
        {
          selector: "MemberExpression[object.name='globalThis'][property.value=/^__TAURI/]",
          message: globalApiBanMessage,
        },
      ],
    },
  },
  {
    // D5's sole exception: bridge/ is the legal Tauri importer in the frontend
    // (JS and TS alike — the bridge mirror is part 2's, the exception is not).
    files: [
      "frontend/bridge/**/*.js",
      "frontend/bridge/**/*.mjs",
      "frontend/bridge/**/*.ts",
      "frontend/bridge/**/*.tsx",
    ],
    rules: {
      "no-restricted-imports": "off",
    },
  },
  {
    files: ["tools/**/*.mjs", "packages/**/*.mjs"],
    languageOptions: {
      globals: {
        Buffer: "readonly",
        process: "readonly",
        console: "readonly",
      },
    },
  },
  {
    files: [
      "frontend/**/*.js",
      "frontend/**/*.mjs",
      "frontend/**/*.ts",
      "frontend/**/*.tsx",
    ],
    languageOptions: {
      globals: frontendGlobals,
    },
  },
];
