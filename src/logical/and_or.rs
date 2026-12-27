//! Go `logical/and_or.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `logical.And`. And returns true if all arguments are truthy (boolish).
///
/// Go signature: `func And(args ...any) bool`
pub fn and(args: &[Value]) -> Result<bool> {
    Err(Error::not_ported("logical.And"))
}

/// Go `logical.False`. False returns false.
///
/// Go signature: `func False() bool`
pub fn false_() -> Result<bool> {
    Err(Error::not_ported("logical.False"))
}

/// Go `logical.Not`. Not returns the logical negation of the boolish value.
///
/// Go signature: `func Not(v any) bool`
pub fn not(v: &Value) -> Result<bool> {
    Err(Error::not_ported("logical.Not"))
}

/// Go `logical.Or`. Or returns true if any argument is truthy (boolish).
///
/// Go signature: `func Or(args ...any) bool`
pub fn or(args: &[Value]) -> Result<bool> {
    Err(Error::not_ported("logical.Or"))
}

/// Go `logical.True`. True returns true.
///
/// Go signature: `func True() bool`
pub fn true_() -> Result<bool> {
    Err(Error::not_ported("logical.True"))
}

/// Go `logical.Xor`. Xor returns true if exactly one of the two arguments is truthy.
///
/// Go signature: `func Xor(a, b any) bool`
pub fn xor(a: &Value, b: &Value) -> Result<bool> {
    Err(Error::not_ported("logical.Xor"))
}
