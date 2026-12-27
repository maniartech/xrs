//! Go `statistics/quartile.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.QuartileExc`. QuartileExc returns the specified quartile of the given array
///
/// Go signature: `func QuartileExc(array []float64, quartile float64) (float64, error)`
pub fn quartile_exc(array: &[f64], quartile: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.QuartileExc"))
}

/// Go `statistics.QuartileInc`. QuartileInc returns the specified quartile of the given array
///
/// Go signature: `func QuartileInc(array []float64, quartile float64) (float64, error)`
pub fn quartile_inc(array: &[f64], quartile: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.QuartileInc"))
}
