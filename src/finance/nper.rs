//! Go `finance/nper.go`.

use crate::go::math::log;
use crate::{Error, Result};

/// Go `finance.Nper`.
///
/// Go signature: `func Nper(rate, payment, pv float64, fv, ty float64) (float64, error)`
pub fn nper(rate: f64, payment: f64, pv: f64, fv: f64, ty: f64) -> Result<f64> {
    if rate < 0.0 || payment == 0.0 || pv == 0.0 {
        return Err(Error::invalid_input());
    }
    if fv < 0.0 {
        return Err(Error::invalid_input());
    }
    if ty < 0.0 || ty > 1.0 {
        return Err(Error::invalid_input());
    }
    if rate == 0.0 {
        return Ok(-(payment + fv) / pv);
    }
    let num = payment * (1.0 + rate * ty) - fv * rate;
    let den = pv * rate + payment * (1.0 + rate * ty);
    Ok(log(num / den) / log(1.0 + rate))
}
