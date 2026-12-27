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

/// Go `logical.IfNA`. IfNA returns fallback when val is xlib's stand-in for #N/A, else val.
///
/// Go signature: `func IfNA(val any, fallback any) any`
///
/// xlib (before maniartech/x#33) has no #N/A code: a `*core.Error` with
/// code `out-of-range` (what `information.NA` returns) or `invalid-input`
/// counts as #N/A. A plain Go error never does.
pub fn if_na(val: &Value, fallback: &Value) -> Result<Value> {
    Ok(through_go(match val {
        Value::Error {
            code: ErrorCode::OutOfRange | ErrorCode::InvalidInput,
            ..
        } => fallback,
        _ => val,
    }))
}
