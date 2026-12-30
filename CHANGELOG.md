# OXK changelog

## 0.11.0

This release updates the [ArkTS fork](https://github.com/ohos-rs/oxc/commit/37a22a93cd6ebe8474829765093cb908f0b9d299)
to Oxc 0.165.1, oxlint 1.100.0, and oxfmt 0.85.0. Plain `.ets` files still use
ArkTS 1.1. Select ArkTS 1.2 with `--lang ets-static` or `{ lang: 'ets-static' }`.

### CLI and formatter

- Use `oxk lint --no-ignore=vcs`, `--no-ignore=cli`, or `--no-ignore=config` to
  disable one source of ignore rules while keeping the others active.
- `arkts/identifiers-as-prop-names` now checks quoted method names in object
  literals and skips computed keys.
- OXK formats Astro and Svelte files natively when the corresponding formatter
  option is enabled.

### JavaScript API

- The parser reports UTF-16 binding ranges for source imports and their
  re-exports. Both can now have the import name kind `Source`.
- Parser diagnostics expose an optional error code with a scope and name.
- If you call `lintWithPlugins` directly, update your `lintFile` callback to
  accept `ArrayBuffer` in place of `Uint8Array` for its third argument. The
  argument can still be `null` or `undefined`. The `@ohos-rs/oxk/lint` wrapper
  handles this change automatically.
