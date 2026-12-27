//! Go `logical/iferror_ifna.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `logical.IfError`. IfError returns fallback when val is an error (including \*core.Error), otherwise returns val.
///
/// Go signature: `func IfError(val any, fallback any) any`
pub fn if_error(val: &Value, fallback: &Value) -> Result<Value> {
    Err(Error::not_ported("logical.IfError"))
}

/// Go `logical.IfNA`. IfNA returns fallback when val represents the NA sentinel error.
///
/// Go signature: `func IfNA(val any, fallback any) any`
pub fn if_na(val: &Value, fallback: &Value) -> Result<Value> {
    Err(Error::not_ported("logical.IfNA"))
}
