//! Go `finance/bonds.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.Amordegrc`. Amordegrc calculates depreciation for each accounting period using the French declining-balance method.
///
/// Go signature: `func Amordegrc(cost, purchaseDate, firstPeriodEnd, salvage, period, rate, basis float64) (float64, error)`
pub fn amordegrc(
    cost: f64,
    purchase_date: f64,
    first_period_end: f64,
    salvage: f64,
    period: f64,
    rate: f64,
    basis: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.Amordegrc"))
}

/// Go `finance.Duration`. Duration calculates the Macaulay duration of a security.
///
/// Go signature: `func Duration(settlement, maturity time.Time, coupon, yield, frequency, basis float64) (float64, error)`
pub fn duration(
    settlement: i64,
    maturity: i64,
    coupon: f64,
    yield_: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.Duration"))
}

/// Go `finance.MDuration`. MDuration calculates the modified duration of a security.
///
/// Go signature: `func MDuration(settlement, maturity time.Time, coupon, yield, frequency, basis float64) (float64, error)`
pub fn m_duration(
    settlement: i64,
    maturity: i64,
    coupon: f64,
    yield_: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.MDuration"))
}

/// Go `finance.OddFPrice`. OddFPrice calculates the price of a security with an odd first period.
///
/// Go signature: `func OddFPrice(settlement, maturity, issue, firstCoupon time.Time, rate, yield, redemption, frequency, basis float64) (float64, error)`
pub fn odd_f_price(
    settlement: i64,
    maturity: i64,
    issue: i64,
    first_coupon: i64,
    rate: f64,
    yield_: f64,
    redemption: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.OddFPrice"))
}
