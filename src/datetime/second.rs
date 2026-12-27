//! Go `datetime/second.go`.

// Go's float64(int): calendar numbers, far below 2^53.
#![allow(clippy::cast_precision_loss)]

use crate::Result;
use crate::go::time::Time;

/// Go `datetime.Second`. Second returns the second component of a time value.
///
/// Go signature: `func Second(date time.Time) float64`
pub fn second(date: i64) -> Result<f64> {
    Ok(Time::from_ms(date).clock().2 as f64)
}
