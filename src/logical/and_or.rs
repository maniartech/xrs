//! Go `logical/and_or.go`.

use super::boolish::truthy;
use crate::{Result, Value};

/// Go `logical.And`. And returns true if all arguments are truthy (boolish).
///
/// Go signature: `func And(args ...any) bool`
///
/// With no arguments it is true.
pub fn and(args: &[Value]) -> Result<bool> {
    Ok(args.iter().all(truthy))
}

/// Go `logical.False`. False returns false.
///
/// Go signature: `func False() bool`
pub fn false_() -> Result<bool> {
    Ok(false)
}

/// Go `logical.Not`. Not returns the logical negation of the boolish value.
///
/// Go signature: `func Not(v any) bool`
pub fn not(v: &Value) -> Result<bool> {
    Ok(!truthy(v))
}

/// Go `logical.Or`. Or returns true if any argument is truthy (boolish).
///
/// Go signature: `func Or(args ...any) bool`
///
/// With no arguments it is false.
pub fn or(args: &[Value]) -> Result<bool> {
    Ok(args.iter().any(truthy))
}

/// Go `logical.True`. True returns true.
///
/// Go signature: `func True() bool`
pub fn true_() -> Result<bool> {
    Ok(true)
}

/// Go `logical.Xor`. Xor returns true if exactly one of the two arguments is truthy.
///
/// Go signature: `func Xor(a, b any) bool`
pub fn xor(a: &Value, b: &Value) -> Result<bool> {
    Ok(truthy(a) != truthy(b))
}
