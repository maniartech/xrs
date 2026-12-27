//! Go `datetime/workday.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.NetWorkDaysIntl`.
///
/// Go signature: `func NetWorkDaysIntl(startDate, endDate time.Time, weekend string, holidays []time.Time) (float64, error)`
pub fn net_work_days_intl(
    start_date: i64,
    end_date: i64,
    weekend: &str,
    holidays: &[i64],
) -> Result<f64> {
    Err(Error::not_ported("datetime.NetWorkDaysIntl"))
}

/// Go `datetime.NetWorkdays`.
///
/// Go signature: `func NetWorkdays(startDate, endDate time.Time, holidays []time.Time) (float64, error)`
pub fn net_workdays(start_date: i64, end_date: i64, holidays: &[i64]) -> Result<f64> {
    Err(Error::not_ported("datetime.NetWorkdays"))
}

/// Go `datetime.WorkDay`. WorkDay returns the date of the workday that is a specified number of working days before or after a date.
///
/// Go signature: `func WorkDay(startDate time.Time, days float64, holidays []time.Time) (time.Time, error)`
pub fn work_day(start_date: i64, days: f64, holidays: &[i64]) -> Result<i64> {
    Err(Error::not_ported("datetime.WorkDay"))
}
