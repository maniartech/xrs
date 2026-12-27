//! Go `logical/boolish.go`.

use crate::{Result, Value};

/// Go `logical.Boolish`. Boolish converts a value to a boolean following simple rules.
///
/// Go signature: `func Boolish(v any) bool`
///
/// `nil` is false; a bool is itself; a number is true unless 0 (so NaN is
/// true); a string, slice or map is true unless empty. Any other Go type
/// (`time.Time`, an error) is true.
pub fn boolish(v: &Value) -> Result<bool> {
    Ok(truthy(v))
}

/// [`boolish`] without the `Result`, for the other functions here.
pub(super) fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Int(i) => *i != 0,
        Value::Number(f) => *f != 0.0,
        // Go's len(string) counts bytes, as Rust's does; only emptiness matters.
        Value::Str(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Map(m) => !m.is_empty(),
        Value::DateTime(_) | Value::Error { .. } | Value::Other { .. } => true,
    }
}
