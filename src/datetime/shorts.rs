//! Go `datetime/shorts.go`.

// Go's float64(int): calendar numbers, far below 2^53.
#![allow(clippy::cast_precision_loss)]

use crate::go::time::{FRIDAY, MONDAY, SATURDAY, SUNDAY, THURSDAY, TUESDAY, Time, WEDNESDAY};
use crate::{Error, Result};

/// Go `datetime.Day`. Day returns the day of the date inputed
///
/// Go signature: `func Day(date time.Time) float64`
pub fn day(date: i64) -> Result<f64> {
    Ok(Time::from_ms(date).day() as f64)
}

/// Go `datetime.EDate`. EDate Adds or subtract months from the inputed date.
///
/// Go signature: `func EDate(date time.Time, months int) time.Time`
///
/// The same day `months` months later, or the month's last day when it is
/// shorter; the time of day is kept.
pub fn e_date(date: i64, months: i64) -> Result<i64> {
    let t = Time::from_ms(date);
    let (y, m, d) = t.ymd();
    let (ty, tm) = add_months(y, m, months);
    let d = d.min(days_in_month(ty, tm));
    let (hour, min, sec) = t.clock();
    Ok(Time::date(ty, tm, d, hour, min, sec, t.nanosecond()).unix_milli())
}

/// Go `datetime.EOMonth`. EDate returns a last day of the of the month before or after the inputed date.
///
/// Go signature: `func EOMonth(date time.Time, months int) time.Time`
///
/// The last day of the month `months` months later, at midnight.
pub fn eo_month(date: i64, months: i64) -> Result<i64> {
    let t = Time::from_ms(date);
    let (ty, tm) = add_months(t.year(), t.month(), months);
    Ok(Time::date(ty, tm, days_in_month(ty, tm), 0, 0, 0, 0).unix_milli())
}

/// Go `datetime.Month`. Month returns the month of the date inputed
///
/// Go signature: `func Month(date time.Time) float64`
pub fn month(date: i64) -> Result<f64> {
    Ok(Time::from_ms(date).month() as f64)
}

/// Go `datetime.Today`. Today returns the current date on the computer
///
/// Go signature: `func Today() time.Time`
///
/// The current time, not just the date (as xlib does).
pub fn today() -> Result<i64> {
    crate::host::now_ms()
}

/// Go `datetime.WeekDay`. WeekDay returns the day of the week of the date inputed based on the start of the week specified
///
/// Go signature: `func WeekDay(date time.Time, returnVal float64) (float64, error)`
///
/// 1–7 from the day `return_val` names (1 or 17 Sunday, 2 or 11 Monday, 12–16
/// Tuesday to Saturday), or 0–6 from Monday for 3; anything else is
/// `invalid-input`.
pub fn week_day(date: i64, return_val: f64) -> Result<f64> {
    let first = if return_val == 1.0 || return_val == 17.0 {
        SUNDAY
    } else if return_val == 2.0 || return_val == 3.0 || return_val == 11.0 {
        MONDAY
    } else if return_val == 12.0 {
        TUESDAY
    } else if return_val == 13.0 {
        WEDNESDAY
    } else if return_val == 14.0 {
        THURSDAY
    } else if return_val == 15.0 {
        FRIDAY
    } else if return_val == 16.0 {
        SATURDAY
    } else {
        return Err(Error::invalid_input());
    };
    let day = ((Time::from_ms(date).weekday() - first + 7) % 7 + 1) as f64;
    Ok(if return_val == 3.0 { day - 1.0 } else { day })
}

/// Go `datetime.Year`. Year returns the year of the date inputed
///
/// Go signature: `func Year(date time.Time) float64`
pub fn year(date: i64) -> Result<f64> {
    Ok(Time::from_ms(date).year() as f64)
}

/// Go's `addMonths`: the year and month `months` after (`y`, `m`).
fn add_months(y: i64, m: i64, months: i64) -> (i64, i64) {
    let t = Time::date(y, m.wrapping_add(months), 1, 0, 0, 0, 0);
    (t.year(), t.month())
}

/// Go's `daysInMonth`: day 0 of the next month is this month's last.
fn days_in_month(y: i64, m: i64) -> i64 {
    Time::date(y, m.wrapping_add(1), 0, 0, 0, 0, 0).day()
}
