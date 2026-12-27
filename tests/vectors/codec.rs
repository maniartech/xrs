//! Decoding the vector file's arguments and comparing results with it.
//! The format is described in `xlib-ffi/cmd/vectors/main.go`.

//!
//! The including file names the backend under test `xl` (`xlib`,
//! `xlib::wire` or `xrs`), so the same file works for all three.

use super::xl::{Complex, Error, ErrorCode, Value};
use serde_json::Value as J;

/// One result value from a Rust binding.
#[derive(Debug)]
pub enum Got {
    F64(f64),
    I64(i64),
    Bool(bool),
    Str(String),
    Complex(Complex),
    Time(i64),
    F64s(Vec<f64>),
    Strs(Vec<String>),
    Jagged(Vec<Vec<f64>>),
    ErrVal(Option<Error>),
    Value(Value),
}

/// A call's outcome: its results, or its error.
pub type Outcome = Result<Vec<Got>, Error>;

pub fn outcome(r: super::xl::Result<Vec<Got>>) -> Outcome {
    r
}

// ----- arguments -----

fn float(s: &str) -> f64 {
    match s {
        "NaN" => f64::NAN,
        "+Inf" => f64::INFINITY,
        "-Inf" => f64::NEG_INFINITY,
        _ => s.parse().unwrap_or_else(|_| panic!("bad float {s:?}")),
    }
}

fn arr(j: &J) -> &Vec<J> {
    j.as_array()
        .unwrap_or_else(|| panic!("expected an array, got {j}"))
}

pub fn d_f64(j: &J) -> f64 {
    float(
        j.as_str()
            .unwrap_or_else(|| panic!("expected a float string, got {j}")),
    )
}

pub fn d_i64(j: &J) -> i64 {
    j.as_i64()
        .unwrap_or_else(|| panic!("expected an integer, got {j}"))
}

pub fn d_bool(j: &J) -> bool {
    j.as_bool()
        .unwrap_or_else(|| panic!("expected a bool, got {j}"))
}

pub fn d_str(j: &J) -> String {
    j.as_str()
        .unwrap_or_else(|| panic!("expected a string, got {j}"))
        .to_owned()
}

pub fn d_time(j: &J) -> i64 {
    d_i64(j)
}

pub fn d_complex(j: &J) -> Complex {
    let a = arr(j);
    Complex {
        re: d_f64(&a[0]),
        im: d_f64(&a[1]),
    }
}

pub fn d_f64s(j: &J) -> Vec<f64> {
    arr(j).iter().map(d_f64).collect()
}

pub fn d_i64s(j: &J) -> Vec<i64> {
    arr(j).iter().map(d_i64).collect()
}

pub fn d_strs(j: &J) -> Vec<String> {
    arr(j).iter().map(d_str).collect()
}

pub fn d_times(j: &J) -> Vec<i64> {
    arr(j).iter().map(d_time).collect()
}

pub fn d_complexes(j: &J) -> Vec<Complex> {
    arr(j).iter().map(d_complex).collect()
}

pub fn d_jagged(j: &J) -> Vec<Vec<f64>> {
    arr(j).iter().map(d_f64s).collect()
}

/// Decodes the tagged JSON form of a Go `any` (see encodeValue in
/// xlib-ffi/cmd/vectors/main.go).
pub fn d_value(j: &J) -> Value {
    match j {
        J::Null => Value::Null,
        J::Bool(b) => Value::Bool(*b),
        J::String(s) => Value::Str(s.clone()),
        J::Array(items) => Value::Array(items.iter().map(d_value).collect()),
        J::Object(o) => {
            if let Some(n) = o.get("num") {
                Value::Number(d_f64(n))
            } else if let Some(i) = o.get("int") {
                Value::Int(d_i64(i))
            } else if let Some(t) = o.get("time") {
                Value::DateTime(d_i64(t))
            } else if let Some(e) = o.get("error") {
                Value::Error {
                    code: ErrorCode::from_go(e["code"].as_str().unwrap_or_default()),
                    message: d_str(&e["message"]),
                }
            } else if let Some(m) = o.get("map") {
                Value::Map(
                    arr(m)
                        .iter()
                        .map(|p| (d_str(&p[0]), d_value(&p[1])))
                        .collect(),
                )
            } else {
                panic!("not an input value: {j}")
            }
        }
        J::Number(_) => panic!("bare number in a value: {j}"),
    }
}

pub fn d_values(j: &J) -> Vec<Value> {
    arr(j).iter().map(d_value).collect()
}

// ----- results -----

pub fn e_f64(v: &f64) -> Got {
    Got::F64(*v)
}
pub fn e_i64(v: &i64) -> Got {
    Got::I64(*v)
}
pub fn e_bool(v: &bool) -> Got {
    Got::Bool(*v)
}
pub fn e_str(v: &str) -> Got {
    Got::Str(v.to_owned())
}
pub fn e_complex(v: &Complex) -> Got {
    Got::Complex(*v)
}
pub fn e_time(v: &i64) -> Got {
    Got::Time(*v)
}
pub fn e_f64s(v: &[f64]) -> Got {
    Got::F64s(v.to_vec())
}
pub fn e_strs(v: &[String]) -> Got {
    Got::Strs(v.to_vec())
}
pub fn e_jagged(v: &[Vec<f64>]) -> Got {
    Got::Jagged(v.to_vec())
}
pub fn e_error_value(v: &Option<Error>) -> Got {
    Got::ErrVal(v.clone())
}
pub fn e_value(v: &Value) -> Got {
    Got::Value(v.clone())
}

/// A result `Value` against the tagged JSON form of the Go value.
fn same_value(got: &Value, want: &J) -> bool {
    match got {
        Value::Null => want.is_null(),
        Value::Bool(b) => want.as_bool() == Some(*b),
        Value::Str(s) => go_string(want).as_deref() == Some(s.as_str()),
        Value::Number(n) => want.get("num").is_some_and(|w| same_f64(*n, w)),
        Value::Int(i) => want.get("int").and_then(J::as_i64) == Some(*i),
        Value::DateTime(ms) => want.get("time").and_then(J::as_i64) == Some(*ms),
        Value::Error { code, message } => want.get("error").is_some_and(|e| {
            e.get("code").and_then(J::as_str) == Some(code.as_go())
                && e.get("message").and_then(go_string).as_deref() == Some(message.as_str())
        }),
        Value::Array(items) => same_list(items, want, same_value),
        Value::Map(pairs) => want.get("map").is_some_and(|m| {
            same_list(pairs, m, |(k, v), w| {
                go_string(&w[0]).as_deref() == Some(k.as_str()) && same_value(v, &w[1])
            })
        }),
        Value::Other { go_type, text } => want.get("other").is_some_and(|o| {
            o.get("type").and_then(J::as_str) == Some(go_type.as_str())
                && o.get("text").and_then(go_string).as_deref() == Some(text.as_str())
        }),
    }
}

/// Same bits, or both NaN.
fn same_f64(got: f64, want: &J) -> bool {
    let Some(s) = want.as_str() else { return false };
    let w = float(s);
    (got.is_nan() && w.is_nan()) || got.to_bits() == w.to_bits()
}

/// A Go string as Rust sees it: invalid UTF-8 replaced, as `take_str` does.
fn go_string(want: &J) -> Option<String> {
    if let Some(s) = want.as_str() {
        return Some(s.to_owned());
    }
    let bytes: Vec<u8> = want
        .get("invalid_utf8")?
        .as_array()?
        .iter()
        .map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
        .collect::<Option<_>>()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn same_error(got: &Error, want: &J) -> bool {
    want.get("code").and_then(J::as_str) == Some(got.code.as_go())
        && want.get("message").and_then(go_string).as_deref() == Some(got.message.as_str())
}

fn same_list<T>(got: &[T], want: &J, eq: impl Fn(&T, &J) -> bool) -> bool {
    want.as_array()
        .is_some_and(|w| w.len() == got.len() && got.iter().zip(w).all(|(g, w)| eq(g, w)))
}

pub fn same(got: &Got, want: &J) -> bool {
    match got {
        Got::F64(v) => same_f64(*v, want),
        Got::I64(v) | Got::Time(v) => want.as_i64() == Some(*v),
        Got::Bool(v) => want.as_bool() == Some(*v),
        Got::Str(v) => go_string(want).as_deref() == Some(v.as_str()),
        Got::Complex(c) => same_list(&[c.re, c.im], want, |g, w| same_f64(*g, w)),
        Got::F64s(v) => same_list(v, want, |g, w| same_f64(*g, w)),
        Got::Strs(v) => same_list(v, want, |g, w| go_string(w).as_deref() == Some(g.as_str())),
        Got::Jagged(v) => same_list(v, want, |row, w| same_list(row, w, |g, w| same_f64(*g, w))),
        Got::ErrVal(None) => want.is_null(),
        Got::ErrVal(Some(e)) => same_error(e, want),
        Got::Value(v) => same_value(v, want),
    }
}

/// A call's outcome against a vector's `ok` or `err` (whichever it has).
/// With `varies`, only the number of results is compared.
#[allow(dead_code)] // xrs's replay compares in its own way
pub fn matches(got: &Outcome, line: &J, varies: bool) -> bool {
    match (got, line.get("ok"), line.get("err")) {
        (Ok(results), Some(want), None) => want.as_array().is_some_and(|want| {
            want.len() == results.len()
                && (varies || results.iter().zip(want).all(|(g, w)| same(g, w)))
        }),
        (Err(e), None, Some(want)) => same_error(e, want),
        _ => false,
    }
}

// ----- encoding outcomes -----
//
// The vector file's encoding of an outcome, so a result from one backend can
// be checked against another's with `matches` (differential.rs). Floats are
// written in Rust's shortest form, which `float` parses back to the same
// bits; Go would write `1e-09` where Rust writes `1e-9`.

/// `{"ok":[...]}` or `{"err":{"code":...,"message":...}}`.
#[allow(dead_code)] // only differential.rs encodes
pub fn encode(o: &Outcome) -> J {
    match o {
        Ok(results) => serde_json::json!({ "ok": results.iter().map(enc_got).collect::<Vec<_>>() }),
        Err(e) => serde_json::json!({ "err": enc_error(e) }),
    }
}

#[allow(dead_code)]
fn enc_f64(v: f64) -> J {
    J::String(if v.is_nan() {
        "NaN".to_owned()
    } else if v == f64::INFINITY {
        "+Inf".to_owned()
    } else if v == f64::NEG_INFINITY {
        "-Inf".to_owned()
    } else {
        format!("{v:?}")
    })
}

#[allow(dead_code)]
fn enc_f64s(v: &[f64]) -> J {
    J::Array(v.iter().map(|x| enc_f64(*x)).collect())
}

#[allow(dead_code)]
fn enc_error(e: &Error) -> J {
    serde_json::json!({ "code": e.code.as_go(), "message": e.message })
}

#[allow(dead_code)]
fn enc_got(g: &Got) -> J {
    match g {
        Got::F64(v) => enc_f64(*v),
        Got::I64(v) | Got::Time(v) => J::from(*v),
        Got::Bool(v) => J::Bool(*v),
        Got::Str(v) => J::String(v.clone()),
        Got::Complex(c) => enc_f64s(&[c.re, c.im]),
        Got::F64s(v) => enc_f64s(v),
        Got::Strs(v) => J::Array(v.iter().cloned().map(J::String).collect()),
        Got::Jagged(v) => J::Array(v.iter().map(|r| enc_f64s(r)).collect()),
        Got::ErrVal(None) => J::Null,
        Got::ErrVal(Some(e)) => enc_error(e),
        Got::Value(v) => enc_value(v),
    }
}

/// The tagged form of a Go `any`, the inverse of `d_value`.
#[allow(dead_code)]
fn enc_value(v: &Value) -> J {
    use serde_json::json;
    match v {
        Value::Null => J::Null,
        Value::Bool(b) => J::Bool(*b),
        Value::Str(s) => J::String(s.clone()),
        Value::Number(n) => json!({ "num": enc_f64(*n) }),
        Value::Int(i) => json!({ "int": i }),
        Value::DateTime(ms) => json!({ "time": ms }),
        Value::Error { code, message } => {
            json!({ "error": { "code": code.as_go(), "message": message } })
        }
        Value::Array(items) => J::Array(items.iter().map(enc_value).collect()),
        Value::Map(pairs) => json!({
            "map": pairs.iter().map(|(k, v)| json!([k, enc_value(v)])).collect::<Vec<_>>()
        }),
        Value::Other { go_type, text } => json!({ "other": { "type": go_type, "text": text } }),
    }
}
