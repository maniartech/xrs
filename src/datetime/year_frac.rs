//! Go `datetime/year_frac.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.YearFrac`. YearFrac finds the fraction of year between two dates
///
/// Go signature: `func YearFrac(date1 time.Time, date2 time.Time, basis float64) (float64, error)`
pub fn year_frac(date1: i64, date2: i64, basis: f64) -> Result<f64> {
    Err(Error::not_ported("datetime.YearFrac"))
}
