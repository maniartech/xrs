//! Go `statistics/distribution_f.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.FDist`. Returns the F probability distribution.
///
/// Go signature: `func FDist(x, degFreedom1, degFreedom2 float64, cumulative bool) (float64, error)`
pub fn f_dist(x: f64, deg_freedom1: f64, deg_freedom2: f64, cumulative: bool) -> Result<f64> {
    Err(Error::not_ported("statistics.FDist"))
}

/// Go `statistics.FDistRT`. FDistRT returns the F probability distribution.
///
/// Go signature: `func FDistRT(x, degFreedom1, degFreedom2 float64) (float64, error)`
pub fn f_dist_rt(x: f64, deg_freedom1: f64, deg_freedom2: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.FDistRT"))
}

/// Go `statistics.FInv`. FInv returns the inverse of the F cumulative distribution function (CDF).
///
/// Go signature: `func FInv(x, degFreedom1, degFreedom2 float64) (float64, error)`
pub fn f_inv(x: f64, deg_freedom1: f64, deg_freedom2: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.FInv"))
}

/// Go `statistics.FInvRT`. FInvRT returns the inverse of the right-tailed F cumulative distribution function (CDF).
///
/// Go signature: `func FInvRT(x, degFreedom1, degFreedom2 float64) (float64, error)`
pub fn f_inv_rt(x: f64, deg_freedom1: f64, deg_freedom2: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.FInvRT"))
}
