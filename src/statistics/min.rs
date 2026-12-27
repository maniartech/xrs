//! Go `statistics/min.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `statistics.Min`. Min returns the minimum number from the list of numbers.
///
/// Go signature: `func Min(v []float64) (float64, error)`
pub fn min(v: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.Min"))
}

/// Go `statistics.MinA`. MinA returns the minimum number from the list of numbers and other values (i.e., string or bool).
///
/// Go signature: `func MinA(v []any) (float64, error)`
pub fn min_a(v: &[Value]) -> Result<f64> {
    Err(Error::not_ported("statistics.MinA"))
}
