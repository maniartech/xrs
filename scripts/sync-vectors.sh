#!/usr/bin/env bash
# Copies the Go-recorded vectors and the generated dispatch table from
# uexl-rs, and records where they came from in tests/data/VERSION.
#
#   scripts/sync-vectors.sh [path/to/uexl-rs]     (default ../uexl-rs)
#
# codec.rs is not copied: xrs's copy names the backend `super::xl` instead
# of `xlib`. Once uexl-rs's codec.rs does the same (step X2), copy it too.
set -euo pipefail
cd "$(dirname "$0")/.."
src=${1:-../uexl-rs}
cp "$src/xlib-ffi/vectors.jsonl" tests/data/vectors.jsonl
cp "$src/xlib/tests/vectors/dispatch_gen.rs" tests/vectors/dispatch_gen.rs
{
  echo "uexl-rs $(git -C "$src" rev-parse --short HEAD)$(git -C "$src" diff --quiet -- xlib-ffi/vectors.jsonl xlib/tests/vectors || echo ' (uncommitted changes)')"
  echo "xlib $(go -C "$src/xlib-ffi" list -m -f '{{.Replace.Dir}}' github.com/maniartech/x 2>/dev/null | xargs -r -I{} git -C {} rev-parse --short HEAD 2>/dev/null || echo unknown)"
  echo "vectors $(wc -l < tests/data/vectors.jsonl)"
} > tests/data/VERSION
cat tests/data/VERSION
