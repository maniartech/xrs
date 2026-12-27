//! Go `finance/pv.go`.

use crate::go::math::pow;
use crate::{Error, Result};

/// Go `finance.Npv`. NPV
///
/// Go signature: `func Npv(rate float64, v []float64) float64`
///
/// Each value's discount is built by repeated multiplication, as Go's loop
/// does, not with `pow`.
pub fn npv(rate: f64, v: &[f64]) -> Result<f64> {
    let mut sum = 0.0;
    for (i, val) in v.iter().enumerate() {
        let mut power = 1.0;
        for _ in 0..=i {
            power *= 1.0 + rate;
        }
        sum += val / power;
    }
    Ok(sum)
}

/// Go `finance.PV`. PV calculates the present value, matching Excel's PV function.
///
/// Go signature: `func PV(rate, nper, pmt, fv float64) (float64, error)`
pub fn pv(rate: f64, nper: f64, pmt: f64, fv: f64) -> Result<f64> {
    if nper <= 0.0 {
        return Err(Error::invalid_input());
    }
    if rate == 0.0 {
        return Ok(-(pmt * nper + fv));
    }
    let pow_n = pow(1.0 + rate, nper);
    Ok(-(pmt * (1.0 - 1.0 / pow_n) / rate + fv / pow_n))
}
