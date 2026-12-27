//! Go `finance/pmt.go`.

use crate::go::math::{inf, pow};
use crate::internal::utils::ignore_err;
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
    if rate <= 0.0
        || periods <= 0.0
        || value <= 0.0
        || start < 1.0
        || end < 1.0
        || start > end
        || end > periods
        || (typ != 0.0 && typ != 1.0)
    {
        return Err(Error::invalid_input());
    }
    let mut total_interest = 0.0;
    let mut period = start;
    while period <= end {
        total_interest += ignore_err(ipmt(rate, period, periods, value, 0.0, typ))?;
        period += 1.0;
    }
    Ok(total_interest)
}

/// Go `finance.IPMT`. Some issue I cant figure out
///
/// Go signature: `func IPMT(rate, per, nper, pv float64, fv, typ float64) (float64, error)`
pub fn ipmt(rate: f64, per: f64, nper: f64, pv: f64, fv: f64, typ: f64) -> Result<f64> {
    if typ < 0.0 || typ > 1.0 {
        return Err(Error::invalid_input());
    }
    if per < 1.0 || per > nper {
        return Err(Error::invalid_input());
    }
    let payment = ignore_err(pmt(rate, nper, pv, fv, typ))?;
    if typ == 1.0 {
        if per == 1.0 {
            return Ok(0.0);
        }
        return Ok((excel_fv(rate, per - 2.0, payment, pv, 1.0) - payment) * rate);
    }
    Ok(excel_fv(rate, per - 1.0, payment, pv, 0.0) * rate)
}

/// Go `finance.IsPMT`.
///
/// Go signature: `func IsPMT(rate, per, nper, pv float64) float64`
///
/// xlib's heuristic, not Excel's ISPMT: the balance after `per` equal
/// principal payments, times `12 * rate`.
pub fn is_pmt(rate: f64, per: f64, nper: f64, pv: f64) -> Result<f64> {
    if nper == 0.0 {
        if pv == 0.0 {
            return Ok(0.0);
        }
        return Ok(-inf(1).copysign(pv));
    }
    if rate == 0.0 {
        return Ok(-(pv / nper));
    }
    let principal_portion = pv / nper;
    let balance = pv - (per * principal_portion);
    let effective_annual_rate = rate * 12.0;
    Ok(-balance * effective_annual_rate)
}

/// Go `finance.PMT`.
///
/// Go signature: `func PMT(rate, nper, pv float64, fv, typ float64) (float64, error)`
pub fn pmt(rate: f64, nper: f64, pv: f64, fv: f64, typ: f64) -> Result<f64> {
    if typ < 0.0 || typ > 1.0 {
        return Err(Error::invalid_input());
    }
    if rate == 0.0 {
        return Ok(-(pv + fv) / nper);
    }
    let fv_factor = fv * pow(1.0 + rate, -nper);
    let mut payment = -(pv + fv_factor) * rate / (1.0 - pow(1.0 + rate, -nper));
    if typ == 1.0 {
        payment /= 1.0 + rate;
    }
    Ok(payment)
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
    if ty < 0.0 || ty > 1.0 {
        return Err(Error::invalid_input());
    }
    let pmt = ignore_err(pmt(rate, periods, present_value, fv, ty))?;
    let ipmt = ignore_err(ipmt(rate, period, periods, present_value, fv, ty))?;
    Ok(pmt - ipmt)
}

/// Go's `excelFV`: the balance after `n` periods, negated.
fn excel_fv(rate: f64, n: f64, payment: f64, pv: f64, typ: f64) -> f64 {
    if rate == 0.0 {
        return -(pv + payment * n);
    }
    let growth = pow(1.0 + rate, n);
    -(pv * growth + payment * (1.0 + rate * typ) * (growth - 1.0) / rate)
}
