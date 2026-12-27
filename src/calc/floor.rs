//! Go `calc/floor.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.Floor`. The floor function rounds down the given number to the nearest multiple of significance.
///
/// Go signature: `func Floor(input, factor float64) float64`
pub fn floor(input: f64, factor: f64) -> Result<f64> {
    Err(Error::not_ported("calc.Floor"))
}

/// Go `calc.FloorMath`. The FloorMath function rounds down the given number to the nearest multiple of significance.
///
/// Go signature: `func FloorMath(number, significance, mode float64) float64`
pub fn floor_math(number: f64, significance: f64, mode: f64) -> Result<f64> {
    Err(Error::not_ported("calc.FloorMath"))
}

/// Go `calc.FloorPrecise`. That is the returned number is shifted towards zero and closer to the multiple of significance.
///
/// Go signature: `func FloorPrecise(number, significance float64) float64`
pub fn floor_precise(number: f64, significance: f64) -> Result<f64> {
    Err(Error::not_ported("calc.FloorPrecise"))
}
