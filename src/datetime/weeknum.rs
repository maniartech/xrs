//! Go `datetime/weeknum.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.WeekNum`. WeekNum calculates the week number of a given date based on the specified return type.
///
/// Go signature: `func WeekNum(date time.Time, returnType float64) float64`
pub fn week_num(date: i64, return_type: f64) -> Result<f64> {
    Err(Error::not_ported("datetime.WeekNum"))
}

/// Go `datetime.WeekNumIso`.
///
/// Go signature: `func WeekNumIso(date time.Time) float64`
pub fn week_num_iso(date: i64) -> Result<f64> {
    Err(Error::not_ported("datetime.WeekNumIso"))
}
