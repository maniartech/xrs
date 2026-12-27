//! Go `datetime/shorts.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.Day`. Day returns the day of the date inputed
///
/// Go signature: `func Day(date time.Time) float64`
pub fn day(date: i64) -> Result<f64> {
    Err(Error::not_ported("datetime.Day"))
}

/// Go `datetime.EDate`. EDate Adds or subtract months from the inputed date.
///
/// Go signature: `func EDate(date time.Time, months int) time.Time`
pub fn e_date(date: i64, months: i64) -> Result<i64> {
    Err(Error::not_ported("datetime.EDate"))
}

/// Go `datetime.EOMonth`. EDate returns a last day of the of the month before or after the inputed date.
///
/// Go signature: `func EOMonth(date time.Time, months int) time.Time`
pub fn eo_month(date: i64, months: i64) -> Result<i64> {
    Err(Error::not_ported("datetime.EOMonth"))
}

/// Go `datetime.Month`. Month returns the month of the date inputed
///
/// Go signature: `func Month(date time.Time) float64`
pub fn month(date: i64) -> Result<f64> {
    Err(Error::not_ported("datetime.Month"))
}

/// Go `datetime.Today`. Today returns the current date on the computer
///
/// Go signature: `func Today() time.Time`
pub fn today() -> Result<i64> {
    Err(Error::not_ported("datetime.Today"))
}

/// Go `datetime.WeekDay`. WeekDay returns the day of the week of the date inputed based on the start of the week specified
///
/// Go signature: `func WeekDay(date time.Time, returnVal float64) (float64, error)`
pub fn week_day(date: i64, return_val: f64) -> Result<f64> {
    Err(Error::not_ported("datetime.WeekDay"))
}

/// Go `datetime.Year`. Year returns the year of the date inputed
///
/// Go signature: `func Year(date time.Time) float64`
pub fn year(date: i64) -> Result<f64> {
    Err(Error::not_ported("datetime.Year"))
}
