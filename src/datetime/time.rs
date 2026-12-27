//! Go `datetime/time.go`.

use crate::Result;
use crate::go::time::Time;

/// Go `datetime.Time`. Time creates a time value from hour, minute, and second components.
///
/// Go signature: `func Time(hour, minute, second int) time.Time`
///
/// On January 1, 1900; out-of-range fields roll over as in Go's `time.Date`.
pub fn time(hour: i64, minute: i64, second: i64) -> Result<i64> {
    Ok(Time::date(1900, 1, 1, hour, minute, second, 0).unix_milli())
}
