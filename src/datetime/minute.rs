//! Go `datetime/minute.go`.

// Go's float64(int): calendar numbers, far below 2^53.
#![allow(clippy::cast_precision_loss)]

use crate::Result;
use crate::go::time::Time;

/// Go `datetime.Minute`. Minute returns the minute component of a time value.
///
/// Go signature: `func Minute(date time.Time) float64`
pub fn minute(date: i64) -> Result<f64> {
    Ok(Time::from_ms(date).clock().1 as f64)
}
