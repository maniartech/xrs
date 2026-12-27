//! Replays `tests/data/vectors.jsonl`, the calls recorded in Go, against
//! xrs, gated by `tests/ported.txt` (see `vectors/replay.rs`).
//!
//! The files under `vectors/` come from uexl-rs (`scripts/sync-vectors.sh`),
//! except `replay.rs`, which adds the gate.
//!
//! See the progress table: `cargo test --test vectors -- --nocapture`.

// Test code: unwrap and indexing are fine here (clippy's allow-*-in-tests
// settings cover only #[test] functions, not these helpers).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

#[path = "vectors/codec.rs"]
mod codec;
#[path = "vectors/dispatch_gen.rs"]
mod dispatch_gen;
#[path = "vectors/replay.rs"]
mod replay;

/// The backend under test.
use xrs as xl;

#[test]
fn every_vector_passes_the_gate() {
    replay::replay();
}
