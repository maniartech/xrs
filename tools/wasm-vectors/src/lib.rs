//! Replays `tests/data/vectors.jsonl` through xrs built for wasm32, for
//! `run.mjs`. Uses the replay's own codec and dispatch table (compiled in
//! place, not copied); every function is ported, so every vector must match.
//!
//! `run.mjs` writes the file into memory from `alloc`, calls `replay`, and
//! reads the report from `report_ptr`/`report_len`.

#![allow(dead_code, clippy::all)]

#[path = "../../../tests/vectors/codec.rs"]
mod codec;
#[path = "../../../tests/vectors/dispatch_gen.rs"]
mod dispatch_gen;

use std::fmt::Write as _;
use std::sync::Mutex;

use serde_json::Value as J;
use xrs as xl;

/// As in `tests/vectors/replay.rs`: no vectors, their answers change.
const NONDETERMINISTIC: &[&str] = &[
    "calc.Rand",
    "calc.RandArray",
    "calc.RandBetween",
    "datetime.Now",
    "datetime.Today",
];

static INPUT: Mutex<Vec<u8>> = Mutex::new(Vec::new());
static REPORT: Mutex<String> = Mutex::new(String::new());

/// A buffer of `len` bytes for the input; returns where to write it.
#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut input = INPUT.lock().unwrap();
    *input = vec![0; len];
    input.as_mut_ptr()
}

/// Replays the input; returns the number of vectors that differ. The report
/// lists the first few, then the totals.
#[unsafe(no_mangle)]
pub extern "C" fn replay() -> u32 {
    // wasm32 has no clock or randomness of its own; nothing replayed reads
    // them except `varies` lines, which only compare success with error.
    xl::host::set_clock(|| 1_706_659_200_000);
    xl::host::set_rng(|| 0.5);
    let input = INPUT.lock().unwrap();
    let text = std::str::from_utf8(&input).unwrap();
    let mut report = REPORT.lock().unwrap();
    report.clear();
    let (mut total, mut bad) = (0_u32, 0_u32);
    for (i, line) in text.lines().enumerate() {
        let v: J = serde_json::from_str(line).unwrap();
        let name = v["fn"].as_str().unwrap();
        if NONDETERMINISTIC.contains(&name) {
            continue;
        }
        let args = v["args"].as_array().unwrap();
        let varies = v.get("varies").and_then(J::as_bool) == Some(true);
        total += 1;
        let ok = match dispatch_gen::call(name, args) {
            Some(got) => matches(&got, &v, varies),
            None => false,
        };
        if !ok {
            bad += 1;
            if bad <= 10 {
                let got = dispatch_gen::call(name, args);
                let _ = writeln!(report, "line {}: {name}({}): got {got:?}", i + 1, v["args"]);
            }
        }
    }
    let _ = writeln!(report, "{total} vectors, {bad} differ");
    bad
}

/// As `matches` in `tests/vectors/replay.rs`.
fn matches(got: &codec::Outcome, want: &J, varies: bool) -> bool {
    match (got, want.get("ok"), want.get("err")) {
        (Ok(results), Some(w), None) => {
            let w = w.as_array().unwrap();
            w.len() == results.len()
                && (varies || results.iter().zip(w).all(|(g, w)| codec::same(g, w)))
        }
        (Err(e), None, Some(w)) => codec::same_error(e, w),
        _ => false,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn report_ptr() -> *const u8 {
    REPORT.lock().unwrap().as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn report_len() -> usize {
    REPORT.lock().unwrap().len()
}
