//! Go `statistics/distribution_t.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.TDist`. TDist returns the left-tailed Student's t-distribution.
///
/// Go signature: `func TDist(x, degFreedom float64, cumulative bool) (float64, error)`
pub fn t_dist(x: f64, deg_freedom: f64, cumulative: bool) -> Result<f64> {
    Err(Error::not_ported("statistics.TDist"))
}

/// Go `statistics.TDist2T`. TDist2T The Student's t-distribution is used in the hypothesis testing of small sample data sets.
///
/// Go signature: `func TDist2T(x, degFreedom float64) (float64, error)`
pub fn t_dist2t(x: f64, deg_freedom: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.TDist2T"))
}

/// Go `statistics.TDistRT`. TDistRT returns the right-tailed probability of the Student's t-distribution.
///
/// Go signature: `func TDistRT(x, degFreedom float64) (float64, error)`
pub fn t_dist_rt(x: f64, deg_freedom: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.TDistRT"))
}

/// Go `statistics.TInv`. TInv returns the inverse of the Student's t-distribution.
///
/// Go signature: `func TInv(x, degFreedom float64) (float64, error)`
pub fn t_inv(x: f64, deg_freedom: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.TInv"))
}
