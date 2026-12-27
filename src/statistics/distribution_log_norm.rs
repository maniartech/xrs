//! Go `statistics/distribution_log_norm.go`.

use std::f64::consts::{PI, SQRT_2};

use crate::go::math::{erf, erfcinv, exp, log};
use crate::{Error, Result};

/// Go `statistics.LogNormDist`. LogNormDist returns the lognormal distribution.
///
/// Go signature: `func LogNormDist(x, mean, standardDev float64, cumulative bool) (float64, error)`
pub fn log_norm_dist(x: f64, mean: f64, standard_dev: f64, cumulative: bool) -> Result<f64> {
    if standard_dev <= 0.0 || x <= 0.0 {
        return Err(Error::invalid_input());
    }
    if cumulative {
        return Ok(0.5 * (1.0 + erf((log(x) - mean) / (standard_dev * SQRT_2))));
    }
    Ok(
        exp(-((log(x) - mean) * (log(x) - mean)) / (2.0 * standard_dev * standard_dev))
            / (x * standard_dev * (2.0 * PI).sqrt()),
    )
}

/// Go `statistics.LogNormInv`. LogNormInv returns the inverse of the lognormal cumulative distribution.
///
/// Go signature: `func LogNormInv(probability, mean, standardDev float64) (float64, error)`
pub fn log_norm_inv(probability: f64, mean: f64, standard_dev: f64) -> Result<f64> {
    if probability < 0.0 || probability > 1.0 || standard_dev <= 0.0 {
        return Err(Error::invalid_input());
    }
    Ok(exp(mean
        + standard_dev
            * SQRT_2
            * erfcinv(2.0 * (1.0 - probability))))
}
