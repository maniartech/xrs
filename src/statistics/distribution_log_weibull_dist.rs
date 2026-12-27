//! Go `statistics/distribution_log_weibull_dist.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.WeibullDist`. WeibullDist returns the Weibull distribution.
///
/// Go signature: `func WeibullDist(x, alpha, beta float64, cumulative bool) (float64, error)`
pub fn weibull_dist(x: f64, alpha: f64, beta: f64, cumulative: bool) -> Result<f64> {
    Err(Error::not_ported("statistics.WeibullDist"))
}
