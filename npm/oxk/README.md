# `@ohos-rs/oxk`

ArkTS/ArkUI parser, formatter, and lint tooling based on OXC and oxlint.

## Install

```bash
npm install @ohos-rs/oxk
```

For CLI usage, install it in your project and run it through your package
manager, or install it globally:

```bash
npm install -g @ohos-rs/oxk
oxk --help
```

The npm package requires Node.js `^20.19.0 || >=22.18.0`.

## Format

```bash
oxk format src/index.ets
oxk format "src/**/*.{ts,ets}"
oxk format --lang ets-static "src/**/*.ets"
```

Formatter config is loaded from `.oxfmtrc.json` or `.oxfmtrc.jsonc`.

## Lint

```bash
oxk lint src --threads 1
oxk lint src/index.ets --format json
oxk lint --config .oxlintrc.jsonc "src/**/*.ets"
oxk lint --lang ets-static "src/**/*.ets"
```

Static ETS / ArkTS 1.2 must be selected explicitly because it shares the
`.ets` extension with ArkTS 1.1. Without `--lang ets-static`, `.ets` keeps the
ArkTS 1.1 parser behavior.

`oxk lint` embeds `oxlint::CliRunner`; it does not shell out to an external
`oxlint` binary. The npm CLI includes the oxlint JavaScript runtime for:

- `.oxlintrc.json` and `.oxlintrc.jsonc`
- `oxlint.config.ts`
- oxlint built-in plugin configuration, such as `plugins: ["react"]`
- JavaScript plugins configured with `jsPlugins`
- plugin settings and globals

The cargo CLI keeps a pure Rust runner. Use JSON or JSONC config files there;
the JavaScript runtime and `oxlint.config.ts` are npm-only.

## ArkTS Rules

The built-in `arkts` plugin provides migration rules. Enable each rule you
want to run. See [Built-in Lint](https://github.com/ohos-rs/oxc-ark/blob/main/crates/lint/README.md)
for the rule list, configuration examples, `arkts/system-api-version`, and the
SDK sync workflow.

To report uses of `Symbol` and `symbol`, add this configuration to `.oxlintrc.json`.

```json
{
  "plugins": ["arkts"],
  "rules": {
    "arkts/no-symbol": "error"
  }
}
```

The following file triggers two `arkts/no-symbol` errors.

```ts
// index.ets
const key = Symbol('id')
let marker: symbol
```

```bash
oxk lint index.ets --threads 1 --format json
```

## JavaScript API

Use the formatter wrapper:

```js
const { format } = require('@ohos-rs/oxk/format')

const result = await format('index.ets', source, { lang: 'ets-static' })
```

Use the lint wrapper with oxlint-compatible CLI arguments:

```js
const { lint } = require('@ohos-rs/oxk/lint')

const ok = await lint(['src/index.ets', '--threads', '1'])
process.exitCode = ok ? 0 : 1
```

The native module is also available from the package root:

```js
const oxk = require('@ohos-rs/oxk')

const parsed = await oxk.parse('index.ets', source, { lang: 'ets-static' })
```

For linting from JavaScript, prefer `@ohos-rs/oxk/lint`; it wires the oxlint JS
runtime callbacks for plugins and JavaScript config files.

## WASI

Build the WASI artifact locally:

```bash
pnpm build --target wasm32-wasip1-threads
pnpm run test:wasi
```

`test:wasi` sets `NAPI_RS_FORCE_WASI=error` so a missing or invalid WASI binding
fails the test even when a native binary is available. It checks parsing and
formatting, including the default ArkTS 1.1 grammar and explicit `ets-static`
mode. Use the native npm package or Cargo CLI for linting because the oxlint
runner and JavaScript plugin runtime are native-only.

## Local Development

Build the local NAPI binary before running npm CLI tests:

```bash
pnpm --filter @ohos-rs/oxk run build:debug
pnpm --filter @ohos-rs/oxk test
pnpm --filter @ohos-rs/oxk run build --target wasm32-wasip1-threads
pnpm --filter @ohos-rs/oxk run test:wasi
```

Update the bundled oxlint JavaScript runtime after changing the upstream source
or dependency versions:

```bash
pnpm --filter @ohos-rs/oxk run build:oxlint-runtime
```

Run the Rust checks:

```bash
cargo check -p lint -p oxk
cargo check -p oxk-napi
cargo test -p lint -p oxk
git diff --check
```
