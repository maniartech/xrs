//! Go `calc/ceiling.go`.

use crate::Result;
use crate::go::math::modf;

/// Go `calc.Ceiling`. Ceiling function rounds up the given number to the nearest multiple of significance.
///
/// Go signature: `func Ceiling(number, significance float64) float64`
///
/// Unlike the other ceilings, it rounds the result to 12 decimal places
/// (`math.Round(result*1e12) / 1e12`) to hide floating-point error.
pub fn ceiling(number: f64, significance: f64) -> Result<f64> {
    let q = number / significance;
    let round = if modf(q).1 >= 0.0 {
        q.ceil()
    } else {
        q.floor() + 1.0
    };
    let result = round * significance;
    // Go's math.Round and Rust's f64::round both round half away from zero.
    Ok((result * 1e12).round() / 1e12)
}

/// Go `calc.CeilingMath`. CeilingMath function rounds up the given number to the nearest multiple of significance.
///
/// Go signature: `func CeilingMath(number float64, significance, mode float64) float64`
pub fn ceiling_math(number: f64, significance: f64, mode: f64) -> Result<f64> {
    let q = number / significance;
    let frac = modf(q).1;
    let round = if mode >= 0.0 {
        if frac >= 0.0 {
            q.ceil()
        } else {
            q.floor() + 1.0
        }
    } else if frac >= 0.0 {
        q.floor()
    } else {
        q.ceil() - 1.0
    };
    Ok(round * significance)
}

/// Go `calc.CeilingPrecise`. CeilingPrecise Returns a number that is rounded up to the nearest integer or to the nearest multiple of significance.
///
/// Go signature: `func CeilingPrecise(number, significance float64) float64`
pub fn ceiling_precise(number: f64, significance: f64) -> Result<f64> {
    let q = number / significance;
    let round = if modf(q).1 >= 0.0 {
        q.ceil()
    } else {
        q.floor() + 1.0
    };
    Ok(round * significance)
}

/// Go `calc.IsoCeiling`. IsoCeiling function rounds up the given number to the nearest multiple of significance.
///
/// Go signature: `func IsoCeiling(number float64, significance float64) float64`
pub fn iso_ceiling(number: f64, significance: f64) -> Result<f64> {
    if significance == 0.0 {
        return Ok(0.0);
    }
    let significance = if significance < 0.0 {
        -significance
    } else {
        significance
    };
    let q = number / significance;
    let round = if modf(q).1 >= 0.0 {
        q.ceil()
    } else {
        q.floor() + 1.0
    };
    Ok(round * significance)
}
