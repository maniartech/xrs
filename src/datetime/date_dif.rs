//! Go `datetime/date_dif.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.DateDif`. DateDif function calculates the number of days, months, or years between two dates.
///
/// Go signature: `func DateDif(startDate, endDate time.Time, unit string) (float64, error)`
pub fn date_dif(start_date: i64, end_date: i64, unit: &str) -> Result<f64> {
    Err(Error::not_ported("datetime.DateDif"))
}
