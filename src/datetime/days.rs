//! Go `datetime/days.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.Days`. Days finds the difference between the two dates.
///
/// Go signature: `func Days(date1 time.Time, date2 time.Time) float64`
pub fn days(date1: i64, date2: i64) -> Result<f64> {
    Err(Error::not_ported("datetime.Days"))
}

/// Go `datetime.Days360`. Days360 finds the difference between two dates according to a 360 day year calendar.
///
/// Go signature: `func Days360(startDate, endDate time.Time) float64`
pub fn days360(start_date: i64, end_date: i64) -> Result<f64> {
    Err(Error::not_ported("datetime.Days360"))
}
