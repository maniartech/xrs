//! Go `datetime/isoweeknum.go`.

// Go's float64(int): calendar numbers, far below 2^53.
#![allow(clippy::cast_precision_loss)]

use crate::Result;
use crate::go::time::Time;

/// Go `datetime.IsoWeekNum`. IsoWeekNum returns the ISO 8601 week number of the year for a given date.
///
/// Go signature: `func IsoWeekNum(date time.Time) float64`
///
/// The ISO 8601 week, 1 to 53 (Go's `ISOWeek`).
pub fn iso_week_num(date: i64) -> Result<f64> {
    Ok(Time::from_ms(date).iso_week().1 as f64)
}
