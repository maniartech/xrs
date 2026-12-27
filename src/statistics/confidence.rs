//! Go `statistics/confidence.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.ConfidenceNorm`. ConfidenceNorm calculates the confidence interval for a population mean using normal distribution.
///
/// Go signature: `func ConfidenceNorm(alpha, standardDev float64, size int) (float64, error)`
pub fn confidence_norm(alpha: f64, standard_dev: f64, size: i64) -> Result<f64> {
    Err(Error::not_ported("statistics.ConfidenceNorm"))
}

/// Go `statistics.ConfidenceT`. ConfidenceT calculates the confidence interval for a population mean using t-distribution.
///
/// Go signature: `func ConfidenceT(alpha, standardDev float64, size int) (float64, error)`
pub fn confidence_t(alpha: f64, standard_dev: f64, size: i64) -> Result<f64> {
    Err(Error::not_ported("statistics.ConfidenceT"))
}
