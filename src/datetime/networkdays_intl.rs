//! Go `datetime/networkdays_intl.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.NetworkDaysIntl`. NetworkDaysIntl returns the number of working days between two dates, considering custom weekend definitions and holidays.
///
/// Go signature: `func NetworkDaysIntl(startDate, endDate time.Time, weekend string, holidays []time.Time) (float64, error)`
pub fn network_days_intl(
    start_date: i64,
    end_date: i64,
    weekend: &str,
    holidays: &[i64],
) -> Result<f64> {
    Err(Error::not_ported("datetime.NetworkDaysIntl"))
}
