//! Go `finance/t_bill.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.TBillEq`.
///
/// Go signature: `func TBillEq(settlement, maturity time.Time, discount float64) (float64, error)`
pub fn t_bill_eq(settlement: i64, maturity: i64, discount: f64) -> Result<f64> {
    Err(Error::not_ported("finance.TBillEq"))
}

/// Go `finance.TBillPrice`.
///
/// Go signature: `func TBillPrice(settlement, maturity time.Time, discount float64) (float64, error)`
pub fn t_bill_price(settlement: i64, maturity: i64, discount: f64) -> Result<f64> {
    Err(Error::not_ported("finance.TBillPrice"))
}
