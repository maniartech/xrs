//! Go `statistics/confidence.go`.

// X8b ports the rest of this file; until then its stubs remain.
#![allow(unused_variables)]

use super::distribution_func::norm_s_inv;
use crate::{Error, Result};

/// Go `statistics.ConfidenceNorm`. ConfidenceNorm calculates the confidence interval for a population mean using normal distribution.
///
/// Go signature: `func ConfidenceNorm(alpha, standardDev float64, size int) (float64, error)`
pub fn confidence_norm(alpha: f64, standard_dev: f64, size: i64) -> Result<f64> {
    if alpha <= 0.0 || alpha >= 1.0 || standard_dev <= 0.0 || size <= 0 {
        return Err(Error::invalid_input());
    }
    let z_score = norm_s_inv(1.0 - alpha / 2.0).unwrap_or(0.0);
    #[allow(clippy::cast_precision_loss)] // Go's float64(size)
    Ok(z_score * standard_dev / (size as f64).sqrt())
}

/// Go `statistics.ConfidenceT`. ConfidenceT calculates the confidence interval for a population mean using t-distribution.
///
/// Go signature: `func ConfidenceT(alpha, standardDev float64, size int) (float64, error)`
pub fn confidence_t(alpha: f64, standard_dev: f64, size: i64) -> Result<f64> {
    Err(Error::not_ported("statistics.ConfidenceT"))
}
