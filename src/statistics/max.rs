//! Go `statistics/max.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `statistics.Max`. Max returns the maximum number from the list of numbers.
///
/// Go signature: `func Max(v []float64) float64`
pub fn max(v: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.Max"))
}

/// Go `statistics.MaxA`. MaxA returns the maximum number from the list of numbers and other values (i.e., string or bool).
///
/// Go signature: `func MaxA(v []interface{}) (float64, error)`
pub fn max_a(v: &[Value]) -> Result<f64> {
    Err(Error::not_ported("statistics.MaxA"))
}
