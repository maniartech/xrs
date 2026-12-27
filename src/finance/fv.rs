//! Go `finance/fv.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.FV`.
///
/// Go signature: `func FV(rate, periods, payment float64, value, ty float64) (float64, error)`
pub fn fv(rate: f64, periods: f64, payment: f64, value: f64, ty: f64) -> Result<f64> {
    Err(Error::not_ported("finance.FV"))
}

/// Go `finance.FVSchedule`.
///
/// Go signature: `func FVSchedule(principal float64, schedule []float64) float64`
pub fn fv_schedule(principal: f64, schedule: &[f64]) -> Result<f64> {
    Err(Error::not_ported("finance.FVSchedule"))
}
