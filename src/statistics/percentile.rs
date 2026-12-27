//! Go `statistics/percentile.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.PercentileExc`. PercentileExc returns the kth percentile of values in a range, where k is in the range 0..1, exclusive.
///
/// Go signature: `func PercentileExc(v []float64, k float64) (float64, error)`
pub fn percentile_exc(v: &[f64], k: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.PercentileExc"))
}

/// Go `statistics.PercentileInc`. PercentileInc returns the kth percentile of values in a range, where k is in the range 0..1, inclusive.
///
/// Go signature: `func PercentileInc(v []float64, k float64) (float64, error)`
pub fn percentile_inc(v: &[f64], k: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.PercentileInc"))
}
