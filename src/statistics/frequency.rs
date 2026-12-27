//! Go `statistics/frequency.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.Frequency`. Frequency returns an array where each element is the count of values in data that fall into the bin intervals defined by bins.
///
/// Go signature: `func Frequency(data, bins []float64) ([]float64, error)`
pub fn frequency(data: &[f64], bins: &[f64]) -> Result<Vec<f64>> {
    Err(Error::not_ported("statistics.Frequency"))
}
