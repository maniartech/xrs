//! Go `datetime/isoweeknum.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.IsoWeekNum`. IsoWeekNum returns the ISO 8601 week number of the year for a given date.
///
/// Go signature: `func IsoWeekNum(date time.Time) float64`
pub fn iso_week_num(date: i64) -> Result<f64> {
    Err(Error::not_ported("datetime.IsoWeekNum"))
}
