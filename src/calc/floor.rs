//! Go `calc/floor.go`.

use crate::Result;
use crate::go::math::modf;

/// Go `calc.Floor`. The floor function rounds down the given number to the nearest multiple of significance.
///
/// Go signature: `func Floor(input, factor float64) float64`
pub fn floor(input: f64, factor: f64) -> Result<f64> {
    Ok((input / factor).floor() * factor)
}

/// Go `calc.FloorMath`. The FloorMath function rounds down the given number to the nearest multiple of significance.
///
/// Go signature: `func FloorMath(number, significance, mode float64) float64`
pub fn floor_math(number: f64, significance: f64, mode: f64) -> Result<f64> {
    let abs = significance.abs();
    // Go's comparisons, in Go's order, so NaN takes the same branches.
    let round = if mode < 0.0 {
        if number >= 0.0 {
            (-number / abs).floor()
        } else {
            (number / abs).ceil()
        }
    } else {
        (number / abs).floor()
    };
    Ok(round * abs)
}

/// Go `calc.FloorPrecise`. That is the returned number is shifted towards zero and closer to the multiple of significance.
///
/// Go signature: `func FloorPrecise(number, significance float64) float64`
pub fn floor_precise(number: f64, significance: f64) -> Result<f64> {
    let q = number / significance;
    let round = if modf(q).1 >= 0.0 {
        q.floor()
    } else {
        q.ceil() - 1.0
    };
    Ok(round * significance)
}
