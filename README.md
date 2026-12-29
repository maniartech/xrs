# xrs

xlib, maniartech's Go library of Excel functions, ported to Rust: the same 360
functions, with the same API as uexl-rs's `xlib` crate, and answers that match Go's
bit for bit.

**Local only.** All 360 functions are ported, and uexl-rs's `xlib` uses xrs by
default. See [PORT-PLAN.md](PORT-PLAN.md) for the plan and status.

```bash
scripts/check.sh                             # fmt, clippy, tests, wasm32 build, docs
cargo test --test vectors -- --nocapture     # the replay, with the progress table
scripts/sync-vectors.sh                      # re-copy the vectors from ../uexl-rs
scripts/bench-vs-go.sh                       # time 49 calls in Go and in xrs
```

- `src/<package>/<file>.rs`: one Rust file per xlib Go file, for example
  `calc/matrix.rs` for `calc/matrix.go`.
- `tests/ported.txt`: the ported functions.
- `tests/divergences.toml`: the allowed differences from Go.
- `docs/learning/`: one note per step on the Rust used.
- `docs/perf/vs-go.md`: how fast xrs is next to Go. `benches/vs_go.rs` and
  `tools/gobench` are the two sides; both check their answers match first.
- `old/`: the 2024 code, kept for reference.
