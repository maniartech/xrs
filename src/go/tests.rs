//! Checks `go::*` and `internal::utils` against Go's own answers, recorded by
//! `tools/goprobe` into `tests/data/go/`.
//!
//! Each test reads one file and collects every mismatch before failing, so a
//! failure shows the whole picture, not just the first case.

use serde_json::Value as J;

use super::fmt::{float_f, float_f_shortest, float_g, format_int, type_name, value_v};
use super::int::go_int;
use super::parse::{NumError, atoi, parse_float, parse_int};
use super::time::time_string;
use crate::internal::utils;
use crate::{ErrorCode, Value};

fn lines(name: &str) -> Vec<J> {
    let path = format!("{}/tests/data/go/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn f64_of(j: &J) -> f64 {
    f64::from_bits(u64::from_str_radix(j.as_str().unwrap(), 16).unwrap())
}

/// Same bits, or both NaN.
fn same_f64(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn check(failures: &[String], total: usize) {
    assert!(
        failures.is_empty(),
        "{} of {total} differ from Go:\n{}",
        failures.len(),
        failures
            .iter()
            .take(25)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn float_formatting_matches_go() {
    let cases = lines("floats.jsonl");
    let mut failures = Vec::new();
    for c in &cases {
        let f = f64_of(&c["bits"]);
        let mut cmp = |what: &str, got: String, want: &J| {
            if want.as_str() != Some(got.as_str()) {
                failures.push(format!("{what}({f:e}): go {want}, rust {got:?}"));
            }
        };
        cmp("FormatFloat g", float_g(f), &c["g"]);
        cmp("%v", float_g(f), &c["v"]);
        cmp("%g", float_g(f), &c["pct_g"]);
        cmp("FormatFloat f -1", float_f_shortest(f), &c["f"]);
        for (prec, want) in [0, 1, 2, 3, 6, 10]
            .into_iter()
            .zip(c["fixed"].as_array().unwrap())
        {
            cmp(&format!("FormatFloat f {prec}"), float_f(f, prec), want);
        }
    }
    check(&failures, cases.len());
}

#[test]
fn float_to_int_matches_amd64() {
    let cases = lines("ints.jsonl");
    let mut failures = Vec::new();
    for c in &cases {
        let f = f64_of(&c["bits"]);
        let want = c["int"].as_i64().unwrap();
        if go_int(f) != want {
            failures.push(format!("int({f:e}): go {want}, rust {}", go_int(f)));
        }
    }
    check(&failures, cases.len());
}

fn num_err(e: Option<NumError>) -> Option<&'static str> {
    e.map(|e| match e {
        NumError::Syntax => "syntax",
        NumError::Range => "range",
    })
}

#[test]
fn parsing_matches_go() {
    let cases = lines("parse.jsonl");
    let mut failures = Vec::new();
    for c in &cases {
        let s = c["s"].as_str().unwrap();
        let (f, err) = parse_float(s);
        let want = &c["float"];
        if !same_f64(f, f64_of(&want["bits"])) || num_err(err) != want["err"].as_str() {
            failures.push(format!(
                "ParseFloat({s:?}): go {want}, rust ({f:e}, {err:?})"
            ));
        }
        for base in [0, 2, 8, 10, 16] {
            let (i, err) = parse_int(s, base);
            let want = &c[format!("int{base}").as_str()];
            if Some(i) != want["v"].as_i64() || num_err(err) != want["err"].as_str() {
                failures.push(format!(
                    "ParseInt({s:?}, {base}): go {want}, rust ({i}, {err:?})"
                ));
            }
        }
        let (i, err) = atoi(s);
        let want = &c["atoi"];
        if Some(i) != want["v"].as_i64() || num_err(err) != want["err"].as_str() {
            failures.push(format!("Atoi({s:?}): go {want}, rust ({i}, {err:?})"));
        }
    }
    check(&failures, cases.len());
}

#[test]
fn format_int_matches_go() {
    // strconv.FormatInt is simple enough to check against known answers.
    assert_eq!(format_int(255, 16).as_deref(), Some("ff"));
    assert_eq!(format_int(-255, 2).as_deref(), Some("-11111111"));
    assert_eq!(format_int(0, 36).as_deref(), Some("0"));
    assert_eq!(format_int(35, 36).as_deref(), Some("z"));
    assert_eq!(
        format_int(i64::MIN, 10).as_deref(),
        Some("-9223372036854775808")
    );
    assert_eq!(format_int(1, 1), None);
    assert_eq!(format_int(1, 37), None);
}

#[test]
fn time_strings_match_go() {
    let cases = lines("times.jsonl");
    let mut failures = Vec::new();
    for c in &cases {
        let ms = c["ms"].as_i64().unwrap();
        let got = time_string(ms);
        if c["v"].as_str() != Some(got.as_str()) {
            failures.push(format!("UnixMilli({ms}): go {}, rust {got:?}", c["v"]));
        }
    }
    check(&failures, cases.len());
}

/// Decodes the tagged JSON form of a Go `any` (as in the vectors).
fn value(j: &J) -> Value {
    match j {
        J::Null => Value::Null,
        J::Bool(b) => Value::Bool(*b),
        J::String(s) => Value::Str(s.clone()),
        J::Array(items) => Value::Array(items.iter().map(value).collect()),
        J::Object(o) => {
            if let Some(n) = o.get("num") {
                Value::Number(parse_float(n.as_str().unwrap()).0)
            } else if let Some(i) = o.get("int") {
                Value::Int(i.as_i64().unwrap())
            } else if let Some(t) = o.get("time") {
                Value::DateTime(t.as_i64().unwrap())
            } else if let Some(e) = o.get("error") {
                Value::Error {
                    code: ErrorCode::from_go(e["code"].as_str().unwrap()),
                    message: e["message"].as_str().unwrap().to_owned(),
                }
            } else if let Some(m) = o.get("map") {
                Value::Map(
                    m.as_array()
                        .unwrap()
                        .iter()
                        .map(|p| (p[0].as_str().unwrap().to_owned(), value(&p[1])))
                        .collect(),
                )
            } else {
                panic!("bad value {j}")
            }
        }
        J::Number(_) => panic!("bare number {j}"),
    }
}

#[test]
fn values_print_and_convert_as_in_go() {
    let cases = lines("values.jsonl");
    let mut failures = Vec::new();
    for c in &cases {
        let v = value(&c["in"]);
        let mut cmp = |what: &str, got: String, want: &J| {
            if want.as_str() != Some(got.as_str()) {
                failures.push(format!("{what}({}): go {want}, rust {got:?}", c["in"]));
            }
        };
        cmp("%v", value_v(&v), &c["v"]);
        cmp("%T", type_name(&v).to_owned(), &c["T"]);
        cmp("ToString", utils::to_string(&v), &c["to_string"]);

        let want = &c["to_float64"];
        let ok = match utils::to_float64(&v) {
            Ok(f) => want.get("bits").is_some_and(|b| same_f64(f, f64_of(b))),
            Err(e) => {
                want["err"]["code"].as_str() == Some(e.code.as_go())
                    && want["err"]["message"].as_str() == Some(e.message.as_str())
            }
        };
        if !ok {
            failures.push(format!(
                "ToFloat64({}): go {want}, rust {:?}",
                c["in"],
                utils::to_float64(&v)
            ));
        }

        let want = &c["to_int"];
        let ok = match utils::to_int(&v) {
            Ok(i) => want["v"].as_i64() == Some(i),
            Err(e) => {
                want["err"]["code"].as_str() == Some(e.code.as_go())
                    && want["err"]["message"].as_str() == Some(e.message.as_str())
            }
        };
        if !ok {
            failures.push(format!(
                "ToInt({}): go {want}, rust {:?}",
                c["in"],
                utils::to_int(&v)
            ));
        }
    }
    check(&failures, cases.len());
}

#[test]
fn sort_matches_xlibs_bubble_sort() {
    let cases = lines("sort.jsonl");
    let mut failures = Vec::new();
    for c in &cases {
        let mut a: Vec<f64> = c["in"].as_array().unwrap().iter().map(f64_of).collect();
        let want: Vec<f64> = c["out"].as_array().unwrap().iter().map(f64_of).collect();
        utils::sort(&mut a);
        if a.len() != want.len() || !a.iter().zip(&want).all(|(x, y)| same_f64(*x, *y)) {
            failures.push(format!("Sort({}): go {want:?}, rust {a:?}", c["in"]));
        }
    }
    check(&failures, cases.len());
}
