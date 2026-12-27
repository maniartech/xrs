//! Go `statistics/count.go`.

use crate::{Result, Value};

/// Go `statistics.Count`. Count, counts the number of items passes in the func.
///
/// Go signature: `func Count(v []any) (any, error)`
///
/// The number of values, of any kind (an `Int`).
pub fn count(v: &[Value]) -> Result<Value> {
    Ok(Value::Int(len(v)))
}

/// Go `statistics.CountA`. CountA, counts the number of items passes in the func.
///
/// Go signature: `func CountA(v ...any) any`
///
/// The number of values, of any kind (an `Int`).
pub fn count_a(v: &[Value]) -> Result<Value> {
    Ok(Value::Int(len(v)))
}

/// Go `statistics.CountBlank`.
///
/// Go signature: `func CountBlank(v []any) float64`
///
/// Counts `Null`s (Go's nil; an empty string or array is not blank).
pub fn count_blank(v: &[Value]) -> Result<f64> {
    #[allow(clippy::cast_precision_loss)] // a count
    Ok(v.iter().filter(|x| matches!(x, Value::Null)).count() as f64)
}

fn len(v: &[Value]) -> i64 {
    i64::try_from(v.len()).unwrap_or(i64::MAX)
}

/// Go `statistics.CountIf`, an xrs extra (PORT-PLAN.md §4.5): how many
/// values `criteria` holds for (an `Int`, as Go's `any`).
pub fn count_if(v: &[Value], criteria: impl Fn(&Value) -> bool) -> Result<Value> {
    Ok(Value::Int(
        i64::try_from(v.iter().filter(|x| criteria(x)).count()).unwrap_or(i64::MAX),
    ))
}
