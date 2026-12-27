//! Go `finance/coupon.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.AccRINT`. AccRINT calculates accrued interest for a security with periodic coupon payments.
///
/// Go signature: `func AccRINT(issue, settlement time.Time, rate, par, frequency, basis float64) (float64, error)`
pub fn acc_rint(
    issue: i64,
    settlement: i64,
    rate: f64,
    par: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.AccRINT"))
}

/// Go `finance.AccRINTM`. AccRINTM calculates the accrued interest for a security that pays interest at maturity.
///
/// Go signature: `func AccRINTM(issue, settlement time.Time, rate, par, basis float64) (float64, error)`
pub fn acc_rintm(issue: i64, settlement: i64, rate: f64, par: f64, basis: f64) -> Result<f64> {
    Err(Error::not_ported("finance.AccRINTM"))
}

/// Go `finance.CoupDays`. CoupDays returns the number of days in the coupon period containing the settlement date.
///
/// Go signature: `func CoupDays(settlement, maturity time.Time, frequency, basis float64) (float64, error)`
pub fn coup_days(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<f64> {
    Err(Error::not_ported("finance.CoupDays"))
}

/// Go `finance.CoupDaysBS`. CoupDaysBS returns the number of days from the beginning of the coupon period to the settlement date.
///
/// Go signature: `func CoupDaysBS(settlement, maturity time.Time, frequency, basis float64) (float64, error)`
pub fn coup_days_bs(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<f64> {
    Err(Error::not_ported("finance.CoupDaysBS"))
}

/// Go `finance.CoupDaysNC`. CoupDaysNC returns the number of days from the settlement date to the next coupon date.
///
/// Go signature: `func CoupDaysNC(settlement, maturity time.Time, frequency, basis float64) (float64, error)`
pub fn coup_days_nc(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<f64> {
    Err(Error::not_ported("finance.CoupDaysNC"))
}

/// Go `finance.CoupNCD`. CoupNCD returns the next coupon date after the settlement date.
///
/// Go signature: `func CoupNCD(settlement, maturity time.Time, frequency, basis float64) (time.Time, error)`
pub fn coup_ncd(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<i64> {
    Err(Error::not_ported("finance.CoupNCD"))
}

/// Go `finance.CoupNum`. CoupNum returns the number of coupons payable between the settlement date and maturity date.
///
/// Go signature: `func CoupNum(settlement, maturity time.Time, frequency, basis float64) (float64, error)`
pub fn coup_num(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<f64> {
    Err(Error::not_ported("finance.CoupNum"))
}

/// Go `finance.CoupPCD`. CoupPCD returns the previous coupon date before the settlement date.
///
/// Go signature: `func CoupPCD(settlement, maturity time.Time, frequency, basis float64) (time.Time, error)`
pub fn coup_pcd(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<i64> {
    Err(Error::not_ported("finance.CoupPCD"))
}
