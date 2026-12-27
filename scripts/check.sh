#!/usr/bin/env bash
# Everything a commit must pass. xrs is local only for now (PORT-PLAN.md §8),
# so this script stands in for CI.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
# The port must build for the browser, with no Go or JavaScript host.
cargo build --lib --target wasm32-unknown-unknown
cargo doc --no-deps --quiet
