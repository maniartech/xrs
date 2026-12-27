//! Go `statistics/distribution_beta.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.BetaDist`. BetaDist returns the beta distribution.
///
/// Go signature: `func BetaDist(x, alpha, beta float64, cummulative bool, A, B float64) (float64, error)`
pub fn beta_dist(x: f64, alpha: f64, beta: f64, cummulative: bool, a: f64, b: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.BetaDist"))
}

/// Go `statistics.BetaInv`. BetaInv returns the inverse of the beta cumulative probability density function (CDF) for a specified probability and beta distribution.
///
/// Go signature: `func BetaInv(probability, alpha, beta, A, B float64) (float64, error)`
pub fn beta_inv(probability: f64, alpha: f64, beta: f64, a: f64, b: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.BetaInv"))
}
