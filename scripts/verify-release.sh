#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

run() {
  echo "+ $*"
  "$@"
}

cd "$repo_root"

run pnpm run format:check
run pnpm run test:api-versions
run cargo clippy --workspace --all-targets -- -D warnings
run pnpm --filter @ohos-rs/oxk lint
run cargo test --workspace --lib --bins --tests
run pnpm run build
run pnpm --filter @ohos-rs/oxk run build:oxlint-runtime
run pnpm --filter @ohos-rs/oxk run test:build
run pnpm --filter @ohos-rs/oxk run build --target wasm32-wasip1-threads
run pnpm --filter @ohos-rs/oxk run test:wasi

# Restore native generated wrappers after the WASM target build rewrites them.
run pnpm --filter @ohos-rs/oxk run build:debug

# Keep generated declarations formatted and strip the indented blank line
# emitted by napi-rs in the browser loader.
run pnpm exec prettier --write npm/oxk/index.d.ts npm/oxk/oxk.wasi.d.cts
run perl -pi -e 's/^[ \t]+$//' npm/oxk/oxk.wasi-browser.js

run git diff --check
run git diff --cached --check
