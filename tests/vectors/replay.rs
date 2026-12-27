//! The vector replay, with xrs's porting gate.
//!
//! uexl-rs has a simpler replay of the same file: every vector must match
//! Go. Here only the functions listed in `tests/ported.txt` must match. The
//! rest must still be stubs that return `not-implemented`.
//!
//! | Function | Its vectors must |
//! |---|---|
//! | listed in `ported.txt` | match Go exactly (same float bits, string, error code and message), unless `divergences.toml` allows a difference |
//! | not listed | return an error with code `not-implemented` |
//!
//! Also:
//! - A Rust panic is always a failure.
//! - A ported function needs at least [`MIN_SUCCESS_VECTORS`] success
//!   vectors. A function with fewer gets curated cases first (PORT-PLAN.md §4.3).
//!   A function with no parameters has only one possible call, so one vector
//!   is enough, success or error.
//! - A vector where Go panicked accepts any error: Rust must not panic, and
//!   it can't reproduce Go's panic message.
//! - A divergence that no ported vector uses, or whose vector matches Go
//!   anyway, is a failure, so the file can't go stale.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};

use serde::Deserialize;
use serde_json::Value as J;

use super::codec::{self, Got, Outcome};
use super::dispatch_gen;
use super::xl::ErrorCode;

/// Functions with no vectors: their answer changes from call to call. Unit
/// tests check them instead (PORT-PLAN.md §4.4).
pub const NONDETERMINISTIC: &[&str] = &[
    "calc.Rand",
    "calc.RandArray",
    "calc.RandBetween",
    "datetime.Now",
    "datetime.Today",
];

/// The fewest success vectors a function needs before it counts as ported.
pub const MIN_SUCCESS_VECTORS: usize = 3;

const DIR: &str = env!("CARGO_MANIFEST_DIR");

/// `tests/divergences.toml`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Divergences {
    #[serde(default)]
    allow: Vec<Allow>,
}

/// One allowed difference from Go.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Allow {
    /// `pkg.Func`.
    #[serde(rename = "fn")]
    func: String,
    /// The vector's `args`, as JSON.
    args: String,
    /// `any-error`, `ulp:N`, or `result` (then `want` is required).
    expect: String,
    /// For `result`: the expected outcome, as `{"ok":[...]}` or
    /// `{"err":{"code":...,"message":...}}` in the vector encoding.
    want: Option<String>,
    /// Why Rust differs from Go here. Required.
    reason: String,
    /// The upstream issue, if there is one.
    #[allow(dead_code)]
    issue: Option<String>,
}

/// Per-package progress.
#[derive(Default)]
struct Count {
    functions: usize,
    ported: usize,
    vectors: usize,
    vectors_ported: usize,
}

/// Replays every vector, prints the progress table, and panics with the
/// list of failures if there are any.
pub fn replay() {
    let mut failures = Vec::new();
    let ported = load_ported(&mut failures);
    let (allows, mut used) = load_divergences(&mut failures);
    let text = std::fs::read_to_string(format!("{DIR}/tests/data/vectors.jsonl")).unwrap();

    let mut counts: BTreeMap<&str, Count> = BTreeMap::new();
    for f in dispatch_gen::FUNCTIONS.iter().chain(NONDETERMINISTIC) {
        let c = counts.entry(package(f)).or_default();
        c.functions += 1;
        c.ported += usize::from(ported.contains(*f));
    }

    let (mut checked, mut seen) = (0, BTreeSet::new());
    let mut successes: BTreeMap<String, usize> = BTreeMap::new();
    let mut vectors_of: BTreeMap<String, usize> = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        let v: J = serde_json::from_str(line).unwrap();
        let name = v["fn"].as_str().unwrap();
        let args = v["args"].as_array().unwrap();
        let varies = v.get("varies").and_then(J::as_bool) == Some(true);
        let at = || format!("line {}: {name}({})", i + 1, v["args"]);
        seen.insert(name.to_owned());
        checked += 1;
        if v.get("ok").is_some() && !varies {
            *successes.entry(name.to_owned()).or_default() += 1;
        }
        *vectors_of.entry(name.to_owned()).or_default() += 1;
        let is_ported = ported.contains(name);
        if let Some(c) = counts.get_mut(package(name)) {
            c.vectors += 1;
            c.vectors_ported += usize::from(is_ported);
        }

        let got = match catch_unwind(AssertUnwindSafe(|| dispatch_gen::call(name, args))) {
            Ok(Some(got)) => got,
            Ok(None) => {
                failures.push(format!("{}: no such function in xrs", at()));
                continue;
            }
            Err(p) => {
                failures.push(format!("{}: Rust panicked: {}", at(), panic_text(&p)));
                continue;
            }
        };

        if !is_ported {
            if !matches!(&got, Err(e) if e.code == ErrorCode::NotImplemented) {
                failures.push(format!(
                    "{}: not in ported.txt, but returned {got:?}. List it, or keep it a stub",
                    at()
                ));
            }
            continue;
        }

        let matches_go = matches(&got, &v, varies);
        let allow = allows.iter().position(|a| {
            a.func == name && serde_json::from_str::<J>(&a.args).ok().as_ref() == Some(&v["args"])
        });
        let go_panicked = v["err"]["code"].as_str() == Some("panic");
        let ok = if let Some(k) = allow {
            used[k] = true;
            if matches_go {
                failures.push(format!("{}: matches Go; remove its divergence", at()));
                true
            } else {
                allowed(&allows[k], &got, &v, &at, &mut failures)
            }
        } else if go_panicked {
            got.is_err()
        } else {
            matches_go
        };
        if !ok {
            failures.push(format!(
                "{}:\n  go:   {}\n  rust: {got:?}",
                at(),
                v.get("ok").or(v.get("err")).unwrap()
            ));
        }
    }

    for (a, used) in allows.iter().zip(&used) {
        if !used {
            failures.push(format!(
                "divergences.toml: {}({}) matches no vector of a ported function",
                a.func, a.args
            ));
        }
    }
    for f in &ported {
        let nullary = dispatch_gen::PARAMS
            .iter()
            .any(|(name, params)| name == f && params.is_empty());
        // A function without parameters has one possible call, and its one
        // vector may be an error (calc.Aggregate always fails).
        let (n, need) = if nullary {
            (vectors_of.get(f).copied().unwrap_or(0), 1)
        } else {
            (successes.get(f).copied().unwrap_or(0), MIN_SUCCESS_VECTORS)
        };
        if !NONDETERMINISTIC.contains(&f.as_str()) && n < need {
            failures.push(format!(
                "{f}: only {n} success vectors (need {need}); add curated cases before porting it"
            ));
        }
    }
    let missing: Vec<_> = dispatch_gen::FUNCTIONS
        .iter()
        .filter(|f| !seen.contains(**f))
        .collect();
    if !missing.is_empty() {
        failures.push(format!("functions with no vectors: {missing:?}"));
    }

    println!("{}", progress(&counts));
    assert!(
        checked > 3000,
        "only {checked} vectors; the file looks truncated"
    );
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures
            .iter()
            .take(30)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// Whether a result matches an expected `{"ok":[...]}` or `{"err":{...}}`.
/// With `varies`, only success vs. error is compared.
fn matches(got: &Outcome, want: &J, varies: bool) -> bool {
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

/// Checks a result against a divergence entry. `vector` is the recorded
/// line, for `ulp:N`.
fn allowed(
    a: &Allow,
    got: &Outcome,
    vector: &J,
    at: &dyn Fn() -> String,
    failures: &mut Vec<String>,
) -> bool {
    if a.expect == "any-error" {
        return got.is_err();
    }
    if a.expect == "result" {
        let Some(want) = a
            .want
            .as_deref()
            .and_then(|w| serde_json::from_str::<J>(w).ok())
        else {
            failures.push(format!(
                "{}: expect = \"result\" needs a valid `want`",
                at()
            ));
            return true;
        };
        return matches(got, &want, false);
    }
    if let Some(n) = a
        .expect
        .strip_prefix("ulp:")
        .and_then(|n| n.parse::<u64>().ok())
    {
        let (Ok(results), Some(want)) = (got, vector.get("ok").and_then(J::as_array)) else {
            return false;
        };
        return results.len() == want.len()
            && results.iter().zip(want).all(|(g, w)| within_ulps(g, w, n));
    }
    failures.push(format!("{}: unknown expect {:?}", at(), a.expect));
    true
}

/// How many representable floats lie between `a` and `b` (0 if equal, or
/// both NaN).
fn ulps(a: f64, b: f64) -> u64 {
    if a.is_nan() || b.is_nan() {
        return if a.is_nan() && b.is_nan() {
            0
        } else {
            u64::MAX
        };
    }
    // Map the bits to integers that are ordered the same way as the floats.
    let ordered = |x: f64| {
        #[allow(clippy::cast_possible_wrap)]
        let i = x.to_bits() as i64;
        i128::from(if i < 0 { i64::MIN - i } else { i })
    };
    u64::try_from((ordered(a) - ordered(b)).unsigned_abs()).unwrap_or(u64::MAX)
}

/// Whether each float in `got` is within `n` ulps of `want` (other results
/// must match exactly).
fn within_ulps(got: &Got, want: &J, n: u64) -> bool {
    let close = |g: f64, w: &J| w.is_string() && ulps(g, codec::d_f64(w)) <= n;
    let list = |g: &[f64], w: &J| {
        w.as_array()
            .is_some_and(|w| w.len() == g.len() && g.iter().zip(w).all(|(g, w)| close(*g, w)))
    };
    match got {
        Got::F64(g) => close(*g, want),
        Got::Complex(c) => list(&[c.re, c.im], want),
        Got::F64s(g) => list(g, want),
        Got::Jagged(rows) => want
            .as_array()
            .is_some_and(|w| w.len() == rows.len() && rows.iter().zip(w).all(|(r, w)| list(r, w))),
        other => codec::same(other, want),
    }
}

fn load_ported(failures: &mut Vec<String>) -> BTreeSet<String> {
    let text = std::fs::read_to_string(format!("{DIR}/tests/ported.txt")).unwrap();
    let mut out = BTreeSet::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if !dispatch_gen::FUNCTIONS.contains(&line) && !NONDETERMINISTIC.contains(&line) {
            failures.push(format!("ported.txt: unknown function {line:?}"));
        }
        if !out.insert(line.to_owned()) {
            failures.push(format!("ported.txt: {line} is listed twice"));
        }
    }
    out
}

fn load_divergences(failures: &mut Vec<String>) -> (Vec<Allow>, Vec<bool>) {
    let text = std::fs::read_to_string(format!("{DIR}/tests/divergences.toml")).unwrap();
    let d: Divergences = toml::from_str(&text).unwrap();
    for a in &d.allow {
        if a.reason.trim().is_empty() {
            failures.push(format!(
                "divergences.toml: {}({}) has no reason",
                a.func, a.args
            ));
        }
    }
    let used = vec![false; d.allow.len()];
    (d.allow, used)
}

fn package(name: &str) -> &str {
    name.split_once('.').map_or(name, |(p, _)| p)
}

fn panic_text(p: &Box<dyn std::any::Any + Send>) -> String {
    p.downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| p.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "(not a string)".to_owned())
}

/// The progress table, as Markdown.
fn progress(counts: &BTreeMap<&str, Count>) -> String {
    let mut out = String::from("| Package | Functions ported | Vectors gated |\n|---|---|---|\n");
    let mut total = Count::default();
    for (pkg, c) in counts {
        let _ = writeln!(
            out,
            "| {pkg} | {}/{} | {}/{} |",
            c.ported, c.functions, c.vectors_ported, c.vectors
        );
        total.functions += c.functions;
        total.ported += c.ported;
        total.vectors += c.vectors;
        total.vectors_ported += c.vectors_ported;
    }
    let _ = write!(
        out,
        "| **all** | **{}/{}** | **{}/{}** |",
        total.ported, total.functions, total.vectors_ported, total.vectors
    );
    out
}
