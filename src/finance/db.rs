//! Go `finance/db.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.DB`. DB returns the depreciation of an asset with a fixed declining balance method for a specified amount of time.
///
/// Go signature: `func DB(cost, salvage, life, period, month float64) (float64, error)`
pub fn db(cost: f64, salvage: f64, life: f64, period: f64, month: f64) -> Result<f64> {
    Err(Error::not_ported("finance.DB"))
}

/// Go `finance.DDB`. DDB returns the depreciation of an asset with a double declining balance method or other factor specified for a specified time period.
///
/// Go signature: `func DDB(cost, salvage, life, period, factor float64) (float64, error)`
pub fn ddb(cost: f64, salvage: f64, life: f64, period: f64, factor: f64) -> Result<f64> {
    Err(Error::not_ported("finance.DDB"))
}
