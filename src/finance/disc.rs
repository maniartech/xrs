//! Go `finance/disc.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.Disc`. Disc returns discount percentage for a security.
///
/// Go signature: `func Disc(settlement, maturity time.Time, pr, redemption float64, basis float64) (float64, error)`
pub fn disc(settlement: i64, maturity: i64, pr: f64, redemption: f64, basis: f64) -> Result<f64> {
    Err(Error::not_ported("finance.Disc"))
}

/// Go `finance.PriceDisc`. PriceDisc returns the price of a discounted security per $100 face value.
///
/// Go signature: `func PriceDisc(settlement, maturity time.Time, discount, redemption float64, basis float64) (float64, error)`
pub fn price_disc(
    settlement: i64,
    maturity: i64,
    discount: f64,
    redemption: f64,
    basis: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.PriceDisc"))
}
