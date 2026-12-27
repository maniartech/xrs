//! Go `datetime/workday_intl.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.WorkDayIntl`. WorkDayIntl returns a date that is a specified number of working days before or after a start date, considering weekends and holidays.
///
/// Go signature: `func WorkDayIntl(startDate time.Time, days float64, weekend string, holidays []time.Time) (float64, error)`
pub fn work_day_intl(start_date: i64, days: f64, weekend: &str, holidays: &[i64]) -> Result<f64> {
    Err(Error::not_ported("datetime.WorkDayIntl"))
}
