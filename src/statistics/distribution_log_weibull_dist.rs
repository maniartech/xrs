//! Go `statistics/distribution_log_weibull_dist.go`.

use crate::go::math::{exp, pow};
use crate::{Error, Result};

/// Go `statistics.WeibullDist`. WeibullDist returns the Weibull distribution.
///
/// Go signature: `func WeibullDist(x, alpha, beta float64, cumulative bool) (float64, error)`
pub fn weibull_dist(x: f64, alpha: f64, beta: f64, cumulative: bool) -> Result<f64> {
    if alpha <= 0.0 || beta <= 0.0 || x < 0.0 {
        return Err(Error::invalid_input());
    }
    if cumulative {
        return Ok(1.0 - exp(-pow(x / beta, alpha)));
    }
    if x == 0.0 {
        return Ok(0.0);
    }
    Ok((alpha / beta) * pow(x / beta, alpha - 1.0) * exp(-pow(x / beta, alpha)))
}
