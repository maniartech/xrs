//! Go `statistics/distribution_binomial.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.BinomDist`. BinomDist calculates the binomial distribution probability for a given number of successes.
///
/// Go signature: `func BinomDist(num, trials, probability float64, cumulative bool) (float64, error)`
pub fn binom_dist(num: f64, trials: f64, probability: f64, cumulative: bool) -> Result<f64> {
    Err(Error::not_ported("statistics.BinomDist"))
}

/// Go `statistics.BinomDistRange`. BinomDistRange calculates the binomial probability for a range of successes.
///
/// Go signature: `func BinomDistRange(trials, probablity, x1 float64, x2 float64) (float64, error)`
pub fn binom_dist_range(trials: f64, probablity: f64, x1: f64, x2: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.BinomDistRange"))
}

/// Go `statistics.BinomInv`. BinomInv calculates the inverse of the cumulative binomial distribution.
///
/// Go signature: `func BinomInv(trials, probablity, alpha float64) (float64, error)`
pub fn binom_inv(trials: f64, probablity: f64, alpha: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.BinomInv"))
}

/// Go `statistics.NegBinomDist`. NegBinomDist returns the negative binomial distribution.
///
/// Go signature: `func NegBinomDist(x, r, p float64, cumulative bool) (float64, error)`
pub fn neg_binom_dist(x: f64, r: f64, p: f64, cumulative: bool) -> Result<f64> {
    Err(Error::not_ported("statistics.NegBinomDist"))
}
