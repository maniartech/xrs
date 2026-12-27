# xrs

xlib, maniartech's Go library of Excel functions, ported to Rust: the same 360
functions, with the same API as uexl-rs's `xlib` crate, and answers that match Go's
bit for bit.

**Work in progress, local only.** See [PORT-PLAN.md](PORT-PLAN.md) for the plan and
status. Functions not yet ported return a `not-implemented` error.

```bash
scripts/check.sh                             # fmt, clippy, tests, wasm32 build, docs
cargo test --test vectors -- --nocapture     # the replay, with the progress table
scripts/sync-vectors.sh                      # re-copy the vectors from ../uexl-rs
```

- `src/<package>/<file>.rs`: one Rust file per xlib Go file, for example
  `calc/matrix.rs` for `calc/matrix.go`.
- `tests/ported.txt`: the ported functions.
- `tests/divergences.toml`: the allowed differences from Go.
- `docs/learning/`: one note per step on the Rust used.
- `old/`: the 2024 code, kept for reference.
