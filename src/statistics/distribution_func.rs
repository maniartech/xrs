//! Go `statistics/distribution_func.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.ExponDist`.
///
/// Go signature: `func ExponDist(x, lamda float64, cumulative bool) (float64, error)`
pub fn expon_dist(x: f64, lamda: f64, cumulative: bool) -> Result<f64> {
    Err(Error::not_ported("statistics.ExponDist"))
}

/// Go `statistics.HypGeomDist`. HypGeomDist returns the hypergeometric distribution.
///
/// Go signature: `func HypGeomDist(sampleSuccesses, sampleSize, populationSuccesses, populationSize float64, cumulative bool) (float64, error)`
pub fn hyp_geom_dist(
    sample_successes: f64,
    sample_size: f64,
    population_successes: f64,
    population_size: f64,
    cumulative: bool,
) -> Result<f64> {
    Err(Error::not_ported("statistics.HypGeomDist"))
}

/// Go `statistics.NormSDist`. NormSDist computes the standard normal distribution function for a given value x.
///
/// Go signature: `func NormSDist(x float64, cumulative bool) float64`
pub fn norm_s_dist(x: f64, cumulative: bool) -> Result<f64> {
    Err(Error::not_ported("statistics.NormSDist"))
}

/// Go `statistics.NormSInv`. NormSInv returns the inverse of the standard normal cumulative distribution.
///
/// Go signature: `func NormSInv(probability float64) (float64, error)`
pub fn norm_s_inv(probability: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.NormSInv"))
}

/// Go `statistics.PoissonDist`. PoissonDist returns the Poisson distribution.
///
/// Go signature: `func PoissonDist(x, mean float64, cumulative bool) (float64, error)`
pub fn poisson_dist(x: f64, mean: f64, cumulative: bool) -> Result<f64> {
    Err(Error::not_ported("statistics.PoissonDist"))
}
