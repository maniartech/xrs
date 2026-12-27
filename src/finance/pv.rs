//! Go `finance/pv.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.Npv`. NPV
///
/// Go signature: `func Npv(rate float64, v []float64) float64`
pub fn npv(rate: f64, v: &[f64]) -> Result<f64> {
    Err(Error::not_ported("finance.Npv"))
}

/// Go `finance.PV`. PV calculates the present value, matching Excel's PV function.
///
/// Go signature: `func PV(rate, nper, pmt, fv float64) (float64, error)`
pub fn pv(rate: f64, nper: f64, pmt: f64, fv: f64) -> Result<f64> {
    Err(Error::not_ported("finance.PV"))
}
