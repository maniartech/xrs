//! Go `statistics/count.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `statistics.Count`. Count, counts the number of items passes in the func.
///
/// Go signature: `func Count(v []any) (any, error)`
pub fn count(v: &[Value]) -> Result<Value> {
    Err(Error::not_ported("statistics.Count"))
}

/// Go `statistics.CountA`. CountA, counts the number of items passes in the func.
///
/// Go signature: `func CountA(v ...any) any`
pub fn count_a(v: &[Value]) -> Result<Value> {
    Err(Error::not_ported("statistics.CountA"))
}

/// Go `statistics.CountBlank`.
///
/// Go signature: `func CountBlank(v []any) float64`
pub fn count_blank(v: &[Value]) -> Result<f64> {
    Err(Error::not_ported("statistics.CountBlank"))
}
