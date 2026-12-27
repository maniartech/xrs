//! Go `finance/nper.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.Nper`.
///
/// Go signature: `func Nper(rate, payment, pv float64, fv, ty float64) (float64, error)`
pub fn nper(rate: f64, payment: f64, pv: f64, fv: f64, ty: f64) -> Result<f64> {
    Err(Error::not_ported("finance.Nper"))
}
