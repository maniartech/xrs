//! Go `information/is_types.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `information.IsBlank`. IsBlank returns true for nil, empty string, and empty slices/maps supported without reflection.
///
/// Go signature: `func IsBlank(v any) bool`
pub fn is_blank(v: &Value) -> Result<bool> {
    Err(Error::not_ported("information.IsBlank"))
}

/// Go `information.IsErr`. IsErr is true for any error except NA (if represented).
///
/// Go signature: `func IsErr(v any) bool`
pub fn is_err(v: &Value) -> Result<bool> {
    Err(Error::not_ported("information.IsErr"))
}

/// Go `information.IsError`.
///
/// Go signature: `func IsError(v any) bool`
pub fn is_error(v: &Value) -> Result<bool> {
    Err(Error::not_ported("information.IsError"))
}

/// Go `information.IsLogical`.
///
/// Go signature: `func IsLogical(v any) bool`
pub fn is_logical(v: &Value) -> Result<bool> {
    Err(Error::not_ported("information.IsLogical"))
}

/// Go `information.IsNa`.
///
/// Go signature: `func IsNa(v any) bool`
pub fn is_na(v: &Value) -> Result<bool> {
    Err(Error::not_ported("information.IsNa"))
}

/// Go `information.IsNonText`. IsNonText returns true if the value is not a text string.
///
/// Go signature: `func IsNonText(v any) bool`
pub fn is_non_text(v: &Value) -> Result<bool> {
    Err(Error::not_ported("information.IsNonText"))
}

/// Go `information.IsNumber`.
///
/// Go signature: `func IsNumber(v any) bool`
pub fn is_number(v: &Value) -> Result<bool> {
    Err(Error::not_ported("information.IsNumber"))
}

/// Go `information.IsText`.
///
/// Go signature: `func IsText(v any) bool`
pub fn is_text(v: &Value) -> Result<bool> {
    Err(Error::not_ported("information.IsText"))
}
