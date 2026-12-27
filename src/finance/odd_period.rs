//! Go `finance/odd_period.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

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
    Err(Error::not_ported("finance.OddFYeild"))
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
    Err(Error::not_ported("finance.OddLPrice"))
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
    Err(Error::not_ported("finance.OddLYeild"))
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
    Err(Error::not_ported("finance.OddFYield"))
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
    Err(Error::not_ported("finance.OddLYield"))
}
