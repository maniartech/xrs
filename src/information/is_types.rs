//! Go `information/is_types.go`.

use crate::{ErrorCode, Result, Value};

/// Go `information.IsBlank`. IsBlank returns true for nil, empty string, and empty slices/maps supported without reflection.
///
/// Go signature: `func IsBlank(v any) bool`
pub fn is_blank(v: &Value) -> Result<bool> {
    Ok(match v {
        Value::Null => true,
        Value::Str(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Map(m) => m.is_empty(),
        _ => false,
    })
}

/// Go `information.IsErr`. IsErr is true for any error except NA (if represented).
///
/// Go signature: `func IsErr(v any) bool`
///
/// "NA" is #N/A (code `not-available`), and the codes xlib treats as
/// missing data, `out-of-range` and `invalid-input` (see [`is_na`]). A plain
/// Go error is always an error.
pub fn is_err(v: &Value) -> Result<bool> {
    Ok(match v {
        Value::Error { code, .. } => !na_like(code),
        _ => false,
    })
}

/// Go `information.IsError`.
///
/// Go signature: `func IsError(v any) bool`
///
/// True for any Go error: a `*core.Error` or a plain `error`.
pub fn is_error(v: &Value) -> Result<bool> {
    Ok(matches!(v, Value::Error { .. }))
}

/// Go `information.IsLogical`.
///
/// Go signature: `func IsLogical(v any) bool`
pub fn is_logical(v: &Value) -> Result<bool> {
    Ok(matches!(v, Value::Bool(_)))
}

/// Go `information.IsNa`.
///
/// Go signature: `func IsNa(v any) bool`
///
/// True for a `*core.Error` with code `not-available` (what [`super::na`]
/// returns), and for `out-of-range` or `invalid-input` as missing data. A
/// plain Go error, whose code is [`ErrorCode::Unspecified`], never is.
pub fn is_na(v: &Value) -> Result<bool> {
    Ok(matches!(v, Value::Error { code, .. } if na_like(code)))
}

/// Go `information.IsNonText`. IsNonText returns true if the value is not a text string.
///
/// Go signature: `func IsNonText(v any) bool`
pub fn is_non_text(v: &Value) -> Result<bool> {
    Ok(!matches!(v, Value::Str(_)))
}

/// Go `information.IsNumber`.
///
/// Go signature: `func IsNumber(v any) bool`
///
/// True for Go `int`, `int64` and `float64`; a numeric string is not a number.
pub fn is_number(v: &Value) -> Result<bool> {
    Ok(matches!(v, Value::Int(_) | Value::Number(_)))
}

/// Go `information.IsText`.
///
/// Go signature: `func IsText(v any) bool`
pub fn is_text(v: &Value) -> Result<bool> {
    Ok(matches!(v, Value::Str(_)))
}

/// The codes xlib treats as #N/A: its own, and two it counts as missing data.
fn na_like(code: &ErrorCode) -> bool {
    matches!(
        code,
        ErrorCode::NotAvailable | ErrorCode::OutOfRange | ErrorCode::InvalidInput
    )
}
