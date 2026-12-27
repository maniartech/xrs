//! Go `statistics/distribution_gamma.go`.

use crate::go::math::{exp, gamma, inf, pow};
use crate::special::{gamma_cdf, gamma_quantile};
use crate::{Error, Result};

/// Go `statistics.GammaDist`.
///
/// Go signature: `func GammaDist(x, alpha, beta float64, cumulative bool) (float64, error)`
///
/// The density is xlib's own; the CDF is gonum's `distuv.Gamma` with rate `1/beta`.
pub fn gamma_dist(x: f64, alpha: f64, beta: f64, cumulative: bool) -> Result<f64> {
    if x < 0.0 || alpha <= 0.0 || beta <= 0.0 {
        return Err(Error::invalid_input());
    }
    let pdf_val = (pow(x, alpha - 1.0) * exp(-x / beta)) / (pow(beta, alpha) * gamma(alpha));
    if !cumulative {
        return Ok(pdf_val);
    }
    if x == 0.0 {
        return Ok(0.0);
    }
    gamma_cdf(alpha, 1.0 / beta, x)
}

/// Go `statistics.GammaInv`. GammaInv Returns the inverse of the gamma cumulative distribution (quantile function) using Gonum.
///
/// Go signature: `func GammaInv(probability, alpha, beta float64) (float64, error)`
pub fn gamma_inv(probability: f64, alpha: f64, beta: f64) -> Result<f64> {
    if probability < 0.0 || probability > 1.0 || alpha <= 0.0 || beta <= 0.0 {
        return Err(Error::invalid_input());
    }
    if probability == 0.0 {
        return Ok(0.0);
    }
    if probability == 1.0 {
        return Ok(inf(1));
    }
    gamma_quantile(alpha, 1.0 / beta, probability)
}
