//! Go `statistics/trim_mean.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.TrimMean`. TrimMean returns the mean of the given data set after trimming a proportion of the highest and lowest values.
///
/// Go signature: `func TrimMean(array []float64, percent float64) (float64, error)`
pub fn trim_mean(array: &[f64], percent: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.TrimMean"))
}
