//! Go `logical/iferror_ifna.go`.

use crate::go::any::through_go;
use crate::{ErrorCode, Result, Value};

/// Go `logical.IfError`. IfError returns fallback if val is an error (error or *core.Error), else val.
///
/// Go signature: `func IfError(val any, fallback any) any`
pub fn if_error(val: &Value, fallback: &Value) -> Result<Value> {
    Ok(through_go(match val {
        Value::Error { .. } => fallback,
        _ => val,
    }))
}

/// Go `logical.IfNA`. IfNA returns fallback when val is #N/A, else val.
///
/// Go signature: `func IfNA(val any, fallback any) any`
///
/// #N/A is a `*core.Error` with code `not-available` (what `information.NA`
/// returns); `out-of-range` and `invalid-input` count too, as missing data.
/// A plain Go error never does.
pub fn if_na(val: &Value, fallback: &Value) -> Result<Value> {
    Ok(through_go(match val {
        Value::Error {
            code: ErrorCode::NotAvailable | ErrorCode::OutOfRange | ErrorCode::InvalidInput,
            ..
        } => fallback,
        _ => val,
    }))
}
