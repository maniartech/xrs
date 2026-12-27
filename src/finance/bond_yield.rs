//! Go `finance/bond_yield.go`.

use super::solver_helpers::{
    SOLVER_TOLERANCE, newton_solve, security_basis_days, security_basis_days_with_issue,
};
use crate::go::int::go_int;
use crate::go::math::pow;
use crate::go::time::Time;
use crate::internal::utils::ignore_err;
use crate::{Error, Result};

/// Go `finance.Price`. Price returns the price per $100 face value for a security with periodic interest payments.
///
/// Go signature: `func Price(settlement, maturity time.Time, rate, yield, redemption, frequency, basis float64) (float64, error)`
pub fn price(
    settlement: i64,
    maturity: i64,
    rate: f64,
    yield_: f64,
    redemption: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    bond_price(
        Time::from_ms(settlement),
        Time::from_ms(maturity),
        rate,
        yield_,
        redemption,
        frequency,
        basis,
    )
}

/// Go `finance.Rate`. Rate returns the interest rate per period.
///
/// Go signature: `func Rate(nper, payment, pv, fv, ty, guess float64) (float64, error)`
///
/// Newton's method from `guess`, with a central-difference derivative
/// (step 1e-6) away from a rate of 0.
pub fn rate(nper: f64, payment: f64, pv: f64, fv: f64, ty: f64, guess: f64) -> Result<f64> {
    if nper <= 0.0 || payment == 0.0 || ty < 0.0 || ty > 1.0 {
        return Err(Error::invalid_input());
    }
    newton_solve(guess, |rate| {
        if rate == 0.0 {
            let fx = pv + payment * nper + fv;
            return Ok((fx, payment * nper * (nper + 1.0) / 2.0 - fv * nper));
        }
        let pow_n = pow(1.0 + rate, nper);
        let fx = pv + payment * (1.0 + rate * ty) * (1.0 - 1.0 / pow_n) / rate + fv / pow_n;
        let delta = 1e-6;
        let up_pow = pow(1.0 + rate + delta, nper);
        let down_pow = pow(1.0 + rate - delta, nper);
        let up = pv
            + payment * (1.0 + (rate + delta) * ty) * (1.0 - 1.0 / up_pow) / (rate + delta)
            + fv / up_pow;
        let down = pv
            + payment * (1.0 + (rate - delta) * ty) * (1.0 - 1.0 / down_pow) / (rate - delta)
            + fv / down_pow;
        let derivative = (up - down) / (2.0 * delta);
        Ok((fx, derivative))
    })
}

/// Go `finance.Yeild`. Yeild returns the yield for a periodic coupon security.
///
/// Go signature: `func Yeild(settlement, maturity time.Time, rate, pr, redemption, frequency, basis float64) (float64, error)`
pub fn yeild(
    settlement: i64,
    maturity: i64,
    rate: f64,
    pr: f64,
    redemption: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    yield_(settlement, maturity, rate, pr, redemption, frequency, basis)
}

/// Go `finance.YeildDisc`. YeildDisc returns the annual yield for a discounted security.
///
/// Go signature: `func YeildDisc(settlement, maturity time.Time, pr, redemption float64, basis float64) (float64, error)`
pub fn yeild_disc(
    settlement: i64,
    maturity: i64,
    pr: f64,
    redemption: f64,
    basis: f64,
) -> Result<f64> {
    yield_disc(settlement, maturity, pr, redemption, basis)
}

/// Go `finance.YeildMat`. YeildMat returns the annual yield for a security that pays interest at maturity.
///
/// Go signature: `func YeildMat(settlement, maturity, issue time.Time, rate, pr, basis float64) (float64, error)`
pub fn yeild_mat(
    settlement: i64,
    maturity: i64,
    issue: i64,
    rate: f64,
    pr: f64,
    basis: f64,
) -> Result<f64> {
    yield_mat(settlement, maturity, issue, rate, pr, basis)
}

/// Go `finance.Yield`. Yield returns the yield for a periodic coupon security.
///
/// Go signature: `func Yield(settlement, maturity time.Time, rate, pr, redemption, frequency, basis float64) (float64, error)`
pub fn yield_(
    settlement: i64,
    maturity: i64,
    rate: f64,
    pr: f64,
    redemption: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    if pr <= 0.0 {
        return Err(Error::invalid_input());
    }
    let (settlement, maturity) = (Time::from_ms(settlement), Time::from_ms(maturity));
    solve_bond_yield(
        |yield_| {
            bond_price(
                settlement, maturity, rate, yield_, redemption, frequency, basis,
            )
        },
        pr,
    )
}

/// Go `finance.YieldDisc`. YieldDisc returns the annual yield for a discounted security.
///
/// Go signature: `func YieldDisc(settlement, maturity time.Time, pr, redemption float64, basis float64) (float64, error)`
///
/// xlib's `YieldDisc` is its `Disc`.
pub fn yield_disc(
    settlement: i64,
    maturity: i64,
    pr: f64,
    redemption: f64,
    basis: f64,
) -> Result<f64> {
    super::disc::disc(settlement, maturity, pr, redemption, basis)
}

/// Go `finance.YieldMat`. YieldMat returns the annual yield for a security that pays interest at maturity.
///
/// Go signature: `func YieldMat(settlement, maturity, issue time.Time, rate, pr, basis float64) (float64, error)`
pub fn yield_mat(
    settlement: i64,
    maturity: i64,
    issue: i64,
    rate: f64,
    pr: f64,
    basis: f64,
) -> Result<f64> {
    if pr <= 0.0 || rate < 0.0 {
        return Err(Error::invalid_input());
    }
    let (b, a, dim) = security_basis_days_with_issue(
        Time::from_ms(issue),
        Time::from_ms(settlement),
        Time::from_ms(maturity),
        basis,
    )?;
    let dsm = dim - a;
    let numerator = 100.0 + (dim / b) * rate * 100.0;
    let denominator = pr + (a / b) * rate * 100.0;
    Ok(((numerator / denominator) - 1.0) * (b / dsm))
}

/// Go's `bondPrice`: every coupon period discounted at `yield / frequency`,
/// the periods being `ceil(days / (B / frequency))`.
fn bond_price(
    settlement: Time,
    maturity: Time,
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
    let (b, days) = security_basis_days(settlement, maturity, basis)?;
    let periods = (days / (b / frequency)).ceil();
    let coupon = redemption * rate / frequency;
    let periodic_yield = yield_ / frequency;
    let mut price = 0.0;
    let mut period = 1.0;
    while period <= periods {
        let mut cash_flow = coupon;
        if period == periods {
            cash_flow += redemption;
        }
        price += cash_flow / pow(1.0 + periodic_yield, period);
        period += 1.0;
    }
    Ok(price)
}

/// Go's `solveBondYield`: Newton's method from 0.1 on `price_fn(y) - target`,
/// with a central-difference derivative (step 1e-6). An error at either
/// side step reads as a price of 0, as Go's `up, _ :=` does.
pub(super) fn solve_bond_yield(price_fn: impl Fn(f64) -> Result<f64>, target: f64) -> Result<f64> {
    newton_solve(0.1, |yield_| {
        let value = price_fn(yield_)?;
        let fx = value - target;
        if fx.abs() < SOLVER_TOLERANCE {
            return Ok((fx, 1.0));
        }
        let delta = 1e-6;
        let up = ignore_err(price_fn(yield_ + delta))?;
        let down = ignore_err(price_fn(yield_ - delta))?;
        let derivative = (up - down) / (2.0 * delta);
        Ok((fx, derivative))
    })
}
