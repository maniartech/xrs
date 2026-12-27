//! Go `internal/utils`: the conversions and helpers xlib's packages share.
//!
//! Ported: `ToFloat64`, `ToInt`, `ToString`, `Sort`, `NotDigit`. The rest of
//! the Go package is either unused outside it or lives elsewhere:
//! `ToUTF16String` is [`crate::go::strings::lossy`], since it only makes
//! sense for Go's byte strings.

use crate::go::fmt::{type_name, value_v};
use crate::go::int::go_int;
use crate::go::parse::{parse_float, parse_int};
use crate::{Error, ErrorCode, Result, Value};

/// The error `ToFloat64` and `ToInt` return for a value they can't convert:
/// `[unsupported-type] cannot convert value to float64: map[type:string value:abc]`.
fn unsupported(what: &str, text: String, v: &Value) -> Error {
    Error::with_context(
        ErrorCode::UnsupportedType,
        &format!("cannot convert value to {what}"),
        &[
            ("value", Value::Str(text)),
            ("type", Value::Str(type_name(v).to_owned())),
        ],
    )
}

/// Go `utils.ToFloat64`: `nil` is 0, a bool is 1 or 0, numbers convert, and
/// anything else is printed with `%v` and parsed with `ParseFloat`.
pub(crate) fn to_float64(v: &Value) -> Result<f64> {
    match v {
        Value::Null => Ok(0.0),
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        #[allow(clippy::cast_precision_loss)] // Go's float64(int) rounds the same way
        Value::Int(i) => Ok(*i as f64),
        Value::Number(f) => Ok(*f),
        other => {
            let text = value_v(other);
            match parse_float(&text) {
                (f, None) => Ok(f),
                (_, Some(_)) => Err(unsupported("float64", text, other)),
            }
        }
    }
}

/// Go `utils.ToInt`: `nil` is 0, a bool is 1 or 0, a float truncates as Go's
/// `int(f)` does on amd64, and anything else is printed with `%v` and parsed
/// with `ParseInt(s, 10, 64)`.
pub(crate) fn to_int(v: &Value) -> Result<i64> {
    match v {
        Value::Null => Ok(0),
        Value::Bool(b) => Ok(i64::from(*b)),
        Value::Int(i) => Ok(*i),
        Value::Number(f) => Ok(go_int(*f)),
        other => {
            let text = value_v(other);
            match parse_int(&text, 10) {
                (i, None) => Ok(i),
                (_, Some(_)) => Err(unsupported("int", text, other)),
            }
        }
    }
}

/// Go `utils.ToString`: a string as it is, anything else as `%v`.
pub(crate) fn to_string(v: &Value) -> String {
    match v {
        Value::Str(s) => s.clone(),
        other => value_v(other),
    }
}

/// Go `utils.Sort`: sorts ascending, in place, and returns the slice.
///
/// Go's version is a bubble sort that swaps only when `a[j+1] < a[j]`. That
/// makes it stable, and puts NaNs wherever the swaps happen to leave them.
/// Without NaNs, a stable sort gives the same order much faster (−0 and 0
/// keep their relative order in both); with NaNs, this runs the bubble sort.
pub(crate) fn sort(a: &mut [f64]) -> &mut [f64] {
    if a.iter().any(|f| f.is_nan()) {
        for _ in 0..a.len() {
            for j in 1..a.len() {
                if let Some(pair) = a.get_mut(j - 1..=j) {
                    if pair.last() < pair.first() {
                        pair.swap(0, 1);
                    }
                }
            }
        }
    } else {
        a.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    }
    a
}

/// Go `utils.NotDigit`: whether `c` is anything but an ASCII digit.
pub(crate) fn not_digit(c: char) -> bool {
    !c.is_ascii_digit()
}

/// Go's `v, _ := f(...)` on a function returning `(float64, error)`: an
/// error gives the zero value, 0, but a panic inside `f` still unwinds, so
/// it stays an error here.
pub(crate) fn ignore_err(r: Result<f64>) -> Result<f64> {
    match r {
        Err(e) if e.code == ErrorCode::Panic => Err(e),
        r => Ok(r.unwrap_or(0.0)),
    }
}
