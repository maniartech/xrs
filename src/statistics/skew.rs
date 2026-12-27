//! Go `statistics/skew.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.Skew`.
///
/// Go signature: `func Skew(x []float64) (float64, error)`
pub fn skew(x: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.Skew"))
}

/// Go `statistics.SkewP`.
///
/// Go signature: `func SkewP(x []float64) (float64, error)`
pub fn skew_p(x: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.SkewP"))
}
