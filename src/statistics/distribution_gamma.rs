//! Go `statistics/distribution_gamma.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.GammaDist`.
///
/// Go signature: `func GammaDist(x, alpha, beta float64, cumulative bool) (float64, error)`
pub fn gamma_dist(x: f64, alpha: f64, beta: f64, cumulative: bool) -> Result<f64> {
    Err(Error::not_ported("statistics.GammaDist"))
}

/// Go `statistics.GammaInv`. GammaInv Returns the inverse of the gamma cumulative distribution (quantile function) using Gonum.
///
/// Go signature: `func GammaInv(probability, alpha, beta float64) (float64, error)`
pub fn gamma_inv(probability: f64, alpha: f64, beta: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.GammaInv"))
}
