//! Go `calc/ceiling.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.Ceiling`. Ceiling function rounds up the given number to the nearest multiple of significance.
///
/// Go signature: `func Ceiling(number, significance float64) float64`
pub fn ceiling(number: f64, significance: f64) -> Result<f64> {
    Err(Error::not_ported("calc.Ceiling"))
}

/// Go `calc.CeilingMath`. CeilingMath function rounds up the given number to the nearest multiple of significance.
///
/// Go signature: `func CeilingMath(number float64, significance, mode float64) float64`
pub fn ceiling_math(number: f64, significance: f64, mode: f64) -> Result<f64> {
    Err(Error::not_ported("calc.CeilingMath"))
}

/// Go `calc.CeilingPrecise`. CeilingPrecise Returns a number that is rounded up to the nearest integer or to the nearest multiple of significance.
///
/// Go signature: `func CeilingPrecise(number, significance float64) float64`
pub fn ceiling_precise(number: f64, significance: f64) -> Result<f64> {
    Err(Error::not_ported("calc.CeilingPrecise"))
}

/// Go `calc.IsoCeiling`. IsoCeiling function rounds up the given number to the nearest multiple of significance.
///
/// Go signature: `func IsoCeiling(number float64, significance float64) float64`
pub fn iso_ceiling(number: f64, significance: f64) -> Result<f64> {
    Err(Error::not_ported("calc.IsoCeiling"))
}
