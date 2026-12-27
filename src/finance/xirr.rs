//! Go `finance/xirr.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.Xirr`. Xirr returns the internal rate of return for irregular cash flows.
///
/// Go signature: `func Xirr(values []float64, dates []time.Time, guess float64) (float64, error)`
pub fn xirr(values: &[f64], dates: &[i64], guess: f64) -> Result<f64> {
    Err(Error::not_ported("finance.Xirr"))
}
