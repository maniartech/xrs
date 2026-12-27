//! Go `finance/pmt.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.CumIPMT`.
///
/// Go signature: `func CumIPMT(rate, periods, value, start, end, typ float64) (float64, error)`
pub fn cum_ipmt(
    rate: f64,
    periods: f64,
    value: f64,
    start: f64,
    end: f64,
    typ: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.CumIPMT"))
}

/// Go `finance.IPMT`. Some issue I cant figure out
///
/// Go signature: `func IPMT(rate, per, nper, pv float64, fv, typ float64) (float64, error)`
pub fn ipmt(rate: f64, per: f64, nper: f64, pv: f64, fv: f64, typ: f64) -> Result<f64> {
    Err(Error::not_ported("finance.IPMT"))
}

/// Go `finance.IsPMT`.
///
/// Go signature: `func IsPMT(rate, per, nper, pv float64) float64`
pub fn is_pmt(rate: f64, per: f64, nper: f64, pv: f64) -> Result<f64> {
    Err(Error::not_ported("finance.IsPMT"))
}

/// Go `finance.PMT`.
///
/// Go signature: `func PMT(rate, nper, pv float64, fv, typ float64) (float64, error)`
pub fn pmt(rate: f64, nper: f64, pv: f64, fv: f64, typ: f64) -> Result<f64> {
    Err(Error::not_ported("finance.PMT"))
}

/// Go `finance.PPMT`.
///
/// Go signature: `func PPMT(rate, period, periods, presentValue float64, fv, ty float64) (float64, error)`
pub fn ppmt(
    rate: f64,
    period: f64,
    periods: f64,
    present_value: f64,
    fv: f64,
    ty: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.PPMT"))
}
