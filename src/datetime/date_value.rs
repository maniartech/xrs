//! Go `datetime/date_value.go`.

use crate::go::strings::{lossy, to_lower};
use crate::go::time::{Time, hours};
use crate::internal::utils::{not_digit, to_int};
use crate::{Error, Result, Value};

/// Go `datetime.DateValue`. DateValue converts a date and then converts itto a serial number.
///
/// Go signature: `func DateValue(date any) (float64, error)`
///
/// A `DateTime` gives its date's serial number (1 for 1900-01-01, then
/// Excel's numbering, which counts the nonexistent February 29, 1900). A
/// string is `year-month-day` or `day-month` (the current year), split on `/`
/// or `-`, the month a number or at least three letters of its English name.
/// Anything else is `invalid-input`.
pub fn date_value(date: &Value) -> Result<f64> {
    let val = match date {
        Value::Str(s) => {
            let sep = if s.contains('/') {
                '/'
            } else if s.contains('-') {
                '-'
            } else {
                return Err(Error::invalid_input());
            };
            let parts: Vec<&str> = s.split(sep).collect();
            let (first, mid, last) = match parts.as_slice() {
                [a, b] => (*a, *b, None),
                [a, b, c] => (*a, *b, Some(*c)),
                _ => return Err(Error::invalid_input()),
            };
            let month = if mid.chars().any(not_digit) {
                // Go slices the first three bytes, which can split a character.
                let Some(abbr) = mid.as_bytes().get(..3) else {
                    return Err(Error::invalid_input());
                };
                month_of(&to_lower(&lossy(abbr)))?
            } else {
                to_int(&Value::Str(mid.to_owned()))?
            };
            match last {
                None => {
                    let day = to_int(&Value::Str(first.to_owned()))?;
                    let year = Time::from_ms(crate::host::now_ms()?).year();
                    Time::date(year, month, day, 0, 0, 0, 0)
                }
                Some(last) => {
                    let year = to_int(&Value::Str(first.to_owned()))?;
                    let day = to_int(&Value::Str(last.to_owned()))?;
                    Time::date(year, month, day, 0, 0, 0, 0)
                }
            }
        }
        Value::DateTime(ms) => midnight(Time::from_ms(*ms)),
        _ => return Err(Error::invalid_input()),
    };
    Ok(serial_of(val))
}

const MONTHS_IN_YEAR: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

/// Go's `getMonth` for a name: 1–12.
fn month_of(abbr: &str) -> Result<i64> {
    MONTHS_IN_YEAR
        .iter()
        .zip(1..)
        .find_map(|(m, i)| (*m == abbr).then_some(i))
        .ok_or_else(Error::invalid_input)
}

/// `DayZero`: 1900-01-01.
pub(crate) fn day_zero() -> Time {
    Time::date(1900, 1, 1, 0, 0, 0, 0)
}

/// The start of `t`'s day.
fn midnight(t: Time) -> Time {
    let (y, m, d) = t.ymd();
    Time::date(y, m, d, 0, 0, 0, 0)
}

/// The serial number of a day that starts at `val`: 1 for 1900-01-01, else
/// days since then plus 2 (Go's `Sub` saturates at about 292 years).
fn serial_of(val: Time) -> f64 {
    if val == day_zero() {
        return 1.0;
    }
    hours(val.sub(day_zero())) / 24.0 + 2.0
}

/// Go's `DateValue(t)` for a `time.Time`, which can't fail.
pub(crate) fn serial(t: Time) -> f64 {
    serial_of(midnight(t))
}
