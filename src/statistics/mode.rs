//! Go `statistics/mode.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.ModeMult`. ModeMult function returns all the most frequently occurring (modal) values in an array or range of data.
///
/// Go signature: `func ModeMult(array []float64) ([]float64, error)`
pub fn mode_mult(array: &[f64]) -> Result<Vec<f64>> {
    Err(Error::not_ported("statistics.ModeMult"))
}

/// Go `statistics.ModeSngl`. ModeSngl function returns the most frequently occurring, or repetitive, value in an array or range of data.
///
/// Go signature: `func ModeSngl(array []float64) (float64, error)`
pub fn mode_sngl(array: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.ModeSngl"))
}
