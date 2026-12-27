//! Go `finance/mirr.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.Mirr`.
///
/// Go signature: `func Mirr(financeRate, reinvestRate float64, value []float64) (float64, error)`
pub fn mirr(finance_rate: f64, reinvest_rate: f64, value: &[f64]) -> Result<f64> {
    Err(Error::not_ported("finance.Mirr"))
}
