//! Go `finance/issue.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.PriceMat`.
///
/// Go signature: `func PriceMat(settlement, maturity, issue time.Time, rate, yield float64, basis float64) (float64, error)`
pub fn price_mat(
    settlement: i64,
    maturity: i64,
    issue: i64,
    rate: f64,
    yield_: f64,
    basis: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.PriceMat"))
}
