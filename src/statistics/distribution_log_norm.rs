//! Go `statistics/distribution_log_norm.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.LogNormDist`. LogNormDist returns the lognormal distribution.
///
/// Go signature: `func LogNormDist(x, mean, standardDev float64, cumulative bool) (float64, error)`
pub fn log_norm_dist(x: f64, mean: f64, standard_dev: f64, cumulative: bool) -> Result<f64> {
    Err(Error::not_ported("statistics.LogNormDist"))
}

/// Go `statistics.LogNormInv`. LogNormInv returns the inverse of the lognormal cumulative distribution.
///
/// Go signature: `func LogNormInv(probability, mean, standardDev float64) (float64, error)`
pub fn log_norm_inv(probability: f64, mean: f64, standard_dev: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.LogNormInv"))
}
