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
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --quiet --document-private-items
# The math port must give Go's bits in the browser too (no hardware FMA
# there: f64::mul_add is software). Needs Node; skipped without it.
if command -v node >/dev/null; then
    cargo build --quiet --release --target wasm32-unknown-unknown \
        --manifest-path tools/wasm-math/Cargo.toml --target-dir target/wasm-math
    node tools/wasm-math/run.mjs \
        target/wasm-math/wasm32-unknown-unknown/release/xrs_wasm_math.wasm tests/data/go/math
    cargo build --quiet --release --target wasm32-unknown-unknown \
        --manifest-path tools/wasm-vectors/Cargo.toml --target-dir target/wasm-vectors
    node tools/wasm-vectors/run.mjs \
        target/wasm-vectors/wasm32-unknown-unknown/release/xrs_wasm_vectors.wasm tests/data/vectors.jsonl
else
    echo "node not found: skipping the wasm32 replays"
fi
