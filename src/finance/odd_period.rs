//! Go `finance/odd_period.go`.

use super::bond_yield::solve_bond_yield;
use super::bonds::odd_f_price;
use super::solver_helpers::security_basis_days;
use crate::datetime::days_t;
use crate::go::int::go_int;
use crate::go::math::pow;
use crate::go::time::Time;
use crate::{Error, Result};

/// Go `finance.OddFYeild`. OddFYeild returns the yield for a security with an odd first coupon period.
///
/// Go signature: `func OddFYeild(settlement, maturity, issue, firstCoupon time.Time, rate, pr, redemption, frequency, basis float64) (float64, error)`
pub fn odd_f_yeild(
    settlement: i64,
    maturity: i64,
    issue: i64,
    first_coupon: i64,
    rate: f64,
    pr: f64,
    redemption: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    odd_f_yield(
        settlement,
        maturity,
        issue,
        first_coupon,
        rate,
        pr,
        redemption,
        frequency,
        basis,
    )
}

/// Go `finance.OddLPrice`. OddLPrice returns the price for a security with an odd last coupon period.
///
/// Go signature: `func OddLPrice(settlement, maturity, lastCoupon time.Time, rate, yield, redemption, frequency, basis float64) (float64, error)`
pub fn odd_l_price(
    settlement: i64,
    maturity: i64,
    last_coupon: i64,
    rate: f64,
    yield_: f64,
    redemption: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    odd_last_price(
        Time::from_ms(settlement),
        Time::from_ms(maturity),
        Time::from_ms(last_coupon),
        rate,
        yield_,
        redemption,
        frequency,
        basis,
    )
}

/// Go `finance.OddLYeild`. OddLYeild returns the yield for a security with an odd last coupon period.
///
/// Go signature: `func OddLYeild(settlement, maturity, lastCoupon time.Time, rate, pr, redemption, frequency, basis float64) (float64, error)`
pub fn odd_l_yeild(
    settlement: i64,
    maturity: i64,
    last_coupon: i64,
    rate: f64,
    pr: f64,
    redemption: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    odd_l_yield(
        settlement,
        maturity,
        last_coupon,
        rate,
        pr,
        redemption,
        frequency,
        basis,
    )
}

/// Go `finance.OddFYield`. OddFYield returns the yield for a security with an odd first coupon period.
///
/// Go signature: `func OddFYield(settlement, maturity, issue, firstCoupon time.Time, rate, pr, redemption, frequency, basis float64) (float64, error)`
pub fn odd_f_yield(
    settlement: i64,
    maturity: i64,
    issue: i64,
    first_coupon: i64,
    rate: f64,
    pr: f64,
    redemption: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    if pr <= 0.0 {
        return Err(Error::invalid_input());
    }
    solve_bond_yield(
        |yield_| {
            odd_f_price(
                settlement,
                maturity,
                issue,
                first_coupon,
                rate,
                yield_,
                redemption,
                frequency,
                basis,
            )
        },
        pr,
    )
}

/// Go `finance.OddLYield`. OddLYield returns the yield for a security with an odd last coupon period.
///
/// Go signature: `func OddLYield(settlement, maturity, lastCoupon time.Time, rate, pr, redemption, frequency, basis float64) (float64, error)`
pub fn odd_l_yield(
    settlement: i64,
    maturity: i64,
    last_coupon: i64,
    rate: f64,
    pr: f64,
    redemption: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    if pr <= 0.0 {
        return Err(Error::invalid_input());
    }
    let (settlement, maturity, last_coupon) = (
        Time::from_ms(settlement),
        Time::from_ms(maturity),
        Time::from_ms(last_coupon),
    );
    solve_bond_yield(
        |yield_| {
            odd_last_price(
                settlement,
                maturity,
                last_coupon,
                rate,
                yield_,
                redemption,
                frequency,
                basis,
            )
        },
        pr,
    )
}

/// Go's `oddLastPrice`: whole periods from settlement to the last coupon,
/// then the final fraction of a period to maturity.
fn odd_last_price(
    settlement: Time,
    maturity: Time,
    last_coupon: Time,
    rate: f64,
    yield_: f64,
    redemption: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    if rate < 0.0 || redemption <= 0.0 || yield_ <= -1.0 {
        return Err(Error::invalid_input());
    }
    let freq = go_int(frequency);
    if freq != 1 && freq != 2 && freq != 4 {
        return Err(Error::invalid_input());
    }
    let (b, _) = security_basis_days(settlement, maturity, basis)?;
    if last_coupon.is_zero() || !last_coupon.before(maturity) || !settlement.before(maturity) {
        return Err(Error::invalid_input());
    }
    let period_days = b / frequency;
    let regular_periods = (days_t(last_coupon, settlement) / period_days).ceil();
    let final_fraction = days_t(maturity, last_coupon) / period_days;
    let coupon = redemption * rate / frequency;
    let periodic_yield = yield_ / frequency;
    let mut price = 0.0;
    let mut period = 1.0;
    while period <= regular_periods {
        price += coupon / pow(1.0 + periodic_yield, period);
        period += 1.0;
    }
    price += (coupon + redemption) / pow(1.0 + periodic_yield, regular_periods + final_fraction);
    Ok(price)
}
