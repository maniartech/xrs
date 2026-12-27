//! Go `finance/bond_yield.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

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
    Err(Error::not_ported("finance.Price"))
}

/// Go `finance.Rate`. Rate returns the interest rate per period.
///
/// Go signature: `func Rate(nper, payment, pv, fv, ty, guess float64) (float64, error)`
pub fn rate(nper: f64, payment: f64, pv: f64, fv: f64, ty: f64, guess: f64) -> Result<f64> {
    Err(Error::not_ported("finance.Rate"))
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
    Err(Error::not_ported("finance.Yeild"))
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
    Err(Error::not_ported("finance.YeildDisc"))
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
    Err(Error::not_ported("finance.YeildMat"))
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
    Err(Error::not_ported("finance.Yield"))
}

/// Go `finance.YieldDisc`. YieldDisc returns the annual yield for a discounted security.
///
/// Go signature: `func YieldDisc(settlement, maturity time.Time, pr, redemption float64, basis float64) (float64, error)`
pub fn yield_disc(
    settlement: i64,
    maturity: i64,
    pr: f64,
    redemption: f64,
    basis: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.YieldDisc"))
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
    Err(Error::not_ported("finance.YieldMat"))
}
