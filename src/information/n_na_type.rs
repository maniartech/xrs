//! Go `information/n_na_type.go`.

use crate::go::int::go_int;
use crate::{Error, ErrorCode, Result, Value};

/// Go `information.ErrorType`. ErrorType maps core errors to Excel-like error codes where possible: 2 = divide by zero, 3 = value/type, 6 = numeric, 7 = N/A
///
/// Go signature: `func ErrorType(v any) float64`
///
/// A plain Go error is 3; anything that isn't an error is 0.
pub fn error_type(v: &Value) -> Result<f64> {
    Ok(match v {
        Value::Error { code, .. } => match code {
            ErrorCode::DivideByZero => 2.0,
            ErrorCode::OutOfRange | ErrorCode::InsufficientData => 7.0,
            ErrorCode::NumericOverflow | ErrorCode::ConvergenceFailure => 6.0,
            // invalid-input, type-mismatch, unsupported-type, every other
            // code, and a plain error (Unspecified).
            _ => 3.0,
        },
        _ => 0.0,
    })
}

/// Go `information.IsEven`. IsEven returns true if n is an even integer (0 is even).
///
/// Go signature: `func IsEven(n float64) bool`
///
/// `n` is truncated with Go's `int(n)`, so NaN and ±Inf (which become
/// `MinInt64` on amd64) are even.
pub fn is_even(n: f64) -> Result<bool> {
    Ok(go_int(n) % 2 == 0)
}

/// Go `information.IsOdd`. IsOdd returns true if n is an odd integer.
///
/// Go signature: `func IsOdd(n float64) bool`
///
/// Go's `%` keeps the dividend's sign, as Rust's does, so -3 is odd.
pub fn is_odd(n: f64) -> Result<bool> {
    Ok(go_int(n) % 2 != 0)
}

/// Go `information.N`. N converts supported primitive types to a number: - number: itself - bool: 1 for true, 0 for false - string and others: 0
///
/// Go signature: `func N(v any) float64`
pub fn n(v: &Value) -> Result<f64> {
    #[allow(clippy::cast_precision_loss)] // Go's float64(int)
    Ok(match v {
        Value::Number(f) => *f,
        Value::Int(i) => *i as f64,
        Value::Bool(b) => f64::from(u8::from(*b)),
        _ => 0.0,
    })
}

/// Go `information.NA`. NA returns an error sentinel representing a missing/unknown value.
///
/// Go signature: `func NA() *core.Error`
///
/// Before maniartech/x#33 it uses code `out-of-range` as a stand-in for #N/A.
pub fn na() -> Result<Option<Error>> {
    Ok(Some(Error::new(ErrorCode::OutOfRange, "#N/A")))
}

/// Go `information.Type`. Type returns a simplified type code similar to Excel TYPE: 1 = number, 2 = text, 4 = logical, 16 = error, 64 = array
///
/// Go signature: `func Type(v any) float64`
///
/// Anything else (`nil`, a map, a `time.Time`) is 0.
pub fn type_(v: &Value) -> Result<f64> {
    Ok(match v {
        Value::Int(_) | Value::Number(_) => 1.0,
        Value::Str(_) => 2.0,
        Value::Bool(_) => 4.0,
        Value::Array(_) => 64.0,
        Value::Error { .. } => 16.0,
        _ => 0.0,
    })
}
