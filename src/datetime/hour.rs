//! Go `datetime/hour.go`.

// Go's float64(int): calendar numbers, far below 2^53.
#![allow(clippy::cast_precision_loss)]

use crate::Result;
use crate::go::time::Time;

/// Go `datetime.Hour`. Hour returns the hour component of a time value.
///
/// Go signature: `func Hour(date time.Time) float64`
pub fn hour(date: i64) -> Result<f64> {
    Ok(Time::from_ms(date).clock().0 as f64)
}
