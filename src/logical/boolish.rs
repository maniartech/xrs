//! Go `logical/boolish.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `logical.Boolish`. Boolish determines truthiness of a value without using reflection.
///
/// Go signature: `func Boolish(v any) bool`
pub fn boolish(v: &Value) -> Result<bool> {
    Err(Error::not_ported("logical.Boolish"))
}
