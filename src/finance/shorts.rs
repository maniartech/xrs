//! Go `finance/shorts.go`.

use super::solver_helpers::year_days;
use crate::datetime::{days_t, days360_t, year_frac};
use crate::go::int::go_int;
use crate::go::math::{log, pow};
use crate::go::time::Time;
use crate::internal::utils::ignore_err;
use crate::{Error, Result};

/// Go `finance.Effect`.
///
/// Go signature: `func Effect(nominalRate, npery float64) (float64, error)`
///
/// `npery` is truncated with Go's `int`, and the power built by `npery`
/// multiplications.
pub fn effect(nominal_rate: f64, npery: f64) -> Result<f64> {
    #[allow(clippy::cast_precision_loss)] // Go's float64(int(npery))
    let npery = go_int(npery) as f64;
    if nominal_rate <= 0.0 || npery < 1.0 {
        return Err(Error::invalid_input());
    }
    let mut power = 1.0;
    let mut i = 0.0;
    while i < npery {
        power *= 1.0 + (nominal_rate / npery);
        i += 1.0;
    }
    Ok(power - 1.0)
}

/// Go `finance.IntRate`.
///
/// Go signature: `func IntRate(settlement, maturity time.Time, investment, redemption float64, basis float64) (float64, error)`
pub fn int_rate(
    settlement: i64,
    maturity: i64,
    investment: f64,
    redemption: f64,
    basis: f64,
) -> Result<f64> {
    let (settlement, maturity) = (Time::from_ms(settlement), Time::from_ms(maturity));
    let b = year_days(settlement, maturity, basis)?;
    let dim = if basis == 0.0 || basis == 4.0 {
        days360_t(settlement, maturity)
    } else {
        days_t(maturity, settlement)
    };
    Ok(((redemption - investment) / investment) * (b / dim))
}

/// Go `finance.PDuaration`.
///
/// Go signature: `func PDuaration(rate, presentValue, futureValue float64) (float64, error)`
pub fn p_duaration(rate: f64, present_value: f64, future_value: f64) -> Result<f64> {
    p_duration(rate, present_value, future_value)
}

/// Go `finance.RRI`.
///
/// Go signature: `func RRI(nper, pv, fv float64) (float64, error)`
pub fn rri(nper: f64, pv: f64, fv: f64) -> Result<f64> {
    if nper <= 0.0 || pv <= 0.0 || fv <= 0.0 {
        return Err(Error::invalid_input());
    }
    Ok(pow(fv / pv, 1.0 / nper) - 1.0)
}

/// Go `finance.Received`.
///
/// Go signature: `func Received(settlement, maturity time.Time, investment, discount, basis float64) (float64, error)`
///
/// A basis `YearFrac` rejects (4, or a fraction) gives a year fraction of
/// 0, and so `investment` back.
pub fn received(
    settlement: i64,
    maturity: i64,
    investment: f64,
    discount: f64,
    basis: f64,
) -> Result<f64> {
    if discount <= 0.0
        || Time::from_ms(settlement).after(Time::from_ms(maturity))
        || investment <= 0.0
        || basis < 0.0
        || basis > 4.0
    {
        return Err(Error::invalid_input());
    }
    let dim_by_b = ignore_err(year_frac(settlement, maturity, basis))?;
    let denominator = 1.0 - discount * dim_by_b;
    Ok(investment / denominator)
}

/// Go `finance.SLN`. SLN is used to find the straight line depreciation for a asset for one period
///
/// Go signature: `func SLN(cost, salvage, life float64) (float64, error)`
pub fn sln(cost: f64, salvage: f64, life: f64) -> Result<f64> {
    if life == 0.0 {
        return Err(Error::invalid_input());
    }
    Ok((cost - salvage) / life)
}

/// Go `finance.SYD`.
///
/// Go signature: `func SYD(cost, salvage, life, per float64) (float64, error)`
pub fn syd(cost: f64, salvage: f64, life: f64, per: f64) -> Result<f64> {
    if life == 0.0 {
        return Err(Error::invalid_input());
    }
    if per < 1.0 || per > life {
        return Err(Error::invalid_input());
    }
    let sum_of_years = life * (life + 1.0) / 2.0;
    Ok((cost - salvage) * (life - per + 1.0) / sum_of_years)
}

/// Go `finance.PDuration`. PDuration returns the number of periods an investment at rate per period takes to grow from presentValue to futureValue, like Excel's PDURATION.
///
/// Go signature: `func PDuration(rate, presentValue, futureValue float64) (float64, error)`
pub fn p_duration(rate: f64, present_value: f64, future_value: f64) -> Result<f64> {
    if rate <= 0.0 {
        return Err(Error::invalid_input());
    }
    Ok((log(future_value) - log(present_value)) / log(1.0 + rate))
}
