//! Go `finance/vdb.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.VDB`. VDB returns depreciation using the variable declining-balance method.
///
/// Go signature: `func VDB(cost, salvage, life, startPeriod, endPeriod, factor, noSwitch float64) (float64, error)`
pub fn vdb(
    cost: f64,
    salvage: f64,
    life: f64,
    start_period: f64,
    end_period: f64,
    factor: f64,
    no_switch: f64,
) -> Result<f64> {
    Err(Error::not_ported("finance.VDB"))
}
