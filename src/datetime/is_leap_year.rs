//! Go `datetime/is_leap_year.go`.

use crate::Result;
use crate::go::int::go_int;

/// Go `datetime.IsLeapYear`. IsLeapYear finds out of the year inputed is a leap year or not in boolean form.
///
/// Go signature: `func IsLeapYear(year float64) bool`
///
/// `year` goes through Go's `int(year)` (NaN and ±Inf become `MinInt64`, a leap year).
pub fn is_leap_year(year: f64) -> Result<bool> {
    let y = go_int(year);
    Ok(y % 4 == 0 && (y % 100 != 0 || y % 400 == 0))
}
