//! Go `finance/fv.go`.

use crate::go::math::pow;
use crate::{Error, Result};

/// Go `finance.FV`.
///
/// Go signature: `func FV(rate, periods, payment float64, value, ty float64) (float64, error)`
pub fn fv(rate: f64, periods: f64, payment: f64, value: f64, ty: f64) -> Result<f64> {
    if ty != 0.0 && ty != 1.0 {
        return Err(Error::invalid_input());
    }
    Ok(if rate == 0.0 {
        value + payment * periods
    } else {
        let term = pow(1.0 + rate, periods);
        if ty == 1.0 {
            value * term + payment * (1.0 + rate) * (term - 1.0) / rate
        } else {
            value * term + payment * (term - 1.0) / rate
        }
    })
}

/// Go `finance.FVSchedule`.
///
/// Go signature: `func FVSchedule(principal float64, schedule []float64) float64`
pub fn fv_schedule(principal: f64, schedule: &[f64]) -> Result<f64> {
    let mut fv = principal;
    for rate in schedule {
        fv *= 1.0 + rate;
    }
    Ok(fv)
}
