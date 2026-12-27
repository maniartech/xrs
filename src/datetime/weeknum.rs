//! Go `datetime/weeknum.go`.

use super::date_value::serial;
use crate::Result;
use crate::go::int::go_int;
use crate::go::time::{
    FRIDAY, MONDAY, SATURDAY, SUNDAY, THURSDAY, TUESDAY, Time, WEDNESDAY, Weekday,
};

/// Go `datetime.WeekNum`. WeekNum calculates the week number of a given date based on the specified return type.
///
/// Go signature: `func WeekNum(date time.Time, returnType float64) float64`
///
/// Weeks start on the day `return_type` names (1 or 17 Sunday, 2 or 11 or 21
/// Monday, 12–16 Tuesday to Saturday, anything else Sunday), counted from
/// the year's first such day.
pub fn week_num(date: i64, return_type: f64) -> Result<f64> {
    let week_start = if return_type == 2.0 || return_type == 21.0 || return_type == 11.0 {
        MONDAY
    } else if return_type == 12.0 {
        TUESDAY
    } else if return_type == 13.0 {
        WEDNESDAY
    } else if return_type == 14.0 {
        THURSDAY
    } else if return_type == 15.0 {
        FRIDAY
    } else if return_type == 16.0 {
        SATURDAY
    } else {
        SUNDAY
    };
    Ok(week_from(date, week_start))
}

/// Go `datetime.WeekNumIso`.
///
/// Go signature: `func WeekNumIso(date time.Time) float64`
///
/// Counts weeks from the year's first Monday (not ISO 8601's rule, despite
/// the name): days before it are in week 0.
pub fn week_num_iso(date: i64) -> Result<f64> {
    Ok(week_from(date, MONDAY))
}

/// `int((serial - first + 1) / 7 + 1)`, where `first` is the serial of the
/// year's first `week_start` day.
fn week_from(date: i64, week_start: Weekday) -> f64 {
    let t = Time::from_ms(date);
    let date_serial = serial(t);
    let mut first = Time::date(t.year(), 1, 1, 0, 0, 0, 0);
    while first.weekday() != week_start {
        first = first.add_date(0, 0, 1);
    }
    let week_num = (date_serial - serial(first) + 1.0) / 7.0;
    #[allow(clippy::cast_precision_loss)] // Go's float64(int(...))
    let n = go_int(week_num + 1.0) as f64;
    n
}
