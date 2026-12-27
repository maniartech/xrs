//! Go `statistics/distribution_chisq.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.ChiSqDist`. ChiSqDist returns the probability of the chi-squared distribution.
///
/// Go signature: `func ChiSqDist(x, deg float64, cumulative bool) (float64, error)`
pub fn chi_sq_dist(x: f64, deg: f64, cumulative: bool) -> Result<f64> {
    Err(Error::not_ported("statistics.ChiSqDist"))
}

/// Go `statistics.ChiSqDistRT`. ChiSqRT returns the right-tailed probability of the chi-squared distribution.
///
/// Go signature: `func ChiSqDistRT(x, deg float64) (float64, error)`
pub fn chi_sq_dist_rt(x: f64, deg: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.ChiSqDistRT"))
}

/// Go `statistics.ChiSqInv`. ChiSqInv returns the inverse of the chi-squared cumulative distribution.
///
/// Go signature: `func ChiSqInv(probability, deg float64) (float64, error)`
pub fn chi_sq_inv(probability: f64, deg: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.ChiSqInv"))
}

/// Go `statistics.ChiSqTest`. ChiSqTest returns the test for independence.
///
/// Go signature: `func ChiSqTest(actual, expected [][]float64) (float64, error)`
pub fn chi_sq_test(actual: &[&[f64]], expected: &[&[f64]]) -> Result<f64> {
    Err(Error::not_ported("statistics.ChiSqTest"))
}
