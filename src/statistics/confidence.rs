//! Go `statistics/confidence.go`.

use super::distribution_func::norm_s_inv;
use super::distribution_t::t_inv;
use crate::internal::utils::ignore_err;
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
    if alpha <= 0.0 || alpha >= 1.0 || standard_dev <= 0.0 || size <= 1 {
        return Err(Error::invalid_input());
    }
    let df = size - 1;
    #[allow(clippy::cast_precision_loss)] // Go's float64(df) and float64(size)
    let (df, n) = (df as f64, size as f64);
    let t_score = ignore_err(t_inv(alpha, df))?;
    if t_score < 0.0 {
        return Ok(-t_score * standard_dev / n.sqrt());
    }
    Ok(t_score * standard_dev / n.sqrt())
}
