//! Go `finance/shorts.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.Effect`.
///
/// Go signature: `func Effect(nominalRate, npery float64) (float64, error)`
pub fn effect(nominal_rate: f64, npery: f64) -> Result<f64> {
    Err(Error::not_ported("finance.Effect"))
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
    Err(Error::not_ported("finance.IntRate"))
}

/// Go `finance.PDuaration`.
///
/// Go signature: `func PDuaration(rate, presentValue, futureValue float64) (float64, error)`
pub fn p_duaration(rate: f64, present_value: f64, future_value: f64) -> Result<f64> {
    Err(Error::not_ported("finance.PDuaration"))
}

/// Go `finance.RRI`.
///
/// Go signature: `func RRI(nper, pv, fv float64) (float64, error)`
pub fn rri(nper: f64, pv: f64, fv: f64) -> Result<f64> {
    Err(Error::not_ported("finance.RRI"))
}

/// Go `finance.Received`.
///
/// Go signature: `func Received(settlement, maturity time.Time, investment, discount, basis float64) (float64, error)`
pub fn received(
    settlement: i64,
    maturity: i64,
    investment: f64,
    discount: f64,
    basis: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.Received"))
}

/// Go `finance.SLN`. SLN is used to find the straight line depreciation for a asset for one period
///
/// Go signature: `func SLN(cost, salvage, life float64) (float64, error)`
pub fn sln(cost: f64, salvage: f64, life: f64) -> Result<f64> {
    Err(Error::not_ported("finance.SLN"))
}

/// Go `finance.SYD`.
///
/// Go signature: `func SYD(cost, salvage, life, per float64) (float64, error)`
pub fn syd(cost: f64, salvage: f64, life: f64, per: f64) -> Result<f64> {
    Err(Error::not_ported("finance.SYD"))
}

/// Go `finance.PDuration`. PDuration returns the number of periods an investment at rate per period takes to grow from presentValue to futureValue, like Excel's PDURATION.
///
/// Go signature: `func PDuration(rate, presentValue, futureValue float64) (float64, error)`
pub fn p_duration(rate: f64, present_value: f64, future_value: f64) -> Result<f64> {
    Err(Error::not_ported("finance.PDuration"))
}
