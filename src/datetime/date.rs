//! Go `datetime/date.go`.

use crate::Result;
use crate::go::int::go_int;
use crate::go::time::Time;

/// Go `datetime.Date`. Date returns a date in go's time.Time form.
///
/// Go signature: `func Date(year, month, day float64) time.Time`
///
/// Go's `time.Date` in UTC: out-of-range fields roll over (month 13 is
/// January of the next year, day 0 the last day of the previous month), and
/// fields that overflow wrap as Go's `int` does.
pub fn date(year: f64, month: f64, day: f64) -> Result<i64> {
    Ok(Time::date(go_int(year), go_int(month), go_int(day), 0, 0, 0, 0).unix_milli())
}
