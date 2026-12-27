//! Go `statistics/gauss.go`.

use std::f64::consts::SQRT_2;

use crate::Result;
use crate::go::math::erf;

/// Go `statistics.Gauss`. Gauss returns the probability that a member of a standard normal population will fall between the mean and z standard deviations from the mean.
///
/// Go signature: `func Gauss(x float64) float64`
pub fn gauss(x: f64) -> Result<f64> {
    Ok(0.5 * erf(x / SQRT_2))
}
