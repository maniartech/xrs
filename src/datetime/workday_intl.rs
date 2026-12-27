//! Go `datetime/workday_intl.go`.

use super::date_value::day_zero;
use crate::go::int::go_int;
use crate::go::time::{
    FRIDAY, MONDAY, SATURDAY, SUNDAY, THURSDAY, TUESDAY, Time, WEDNESDAY, Weekday, hours,
};
use crate::{Error, Result};

/// Go `datetime.WorkDayIntl`. WorkDayIntl returns a date that is a specified number of working days before or after a start date, considering weekends and holidays.
///
/// Go signature: `func WorkDayIntl(startDate time.Time, days float64, weekend string, holidays []time.Time) (float64, error)`
///
/// Steps `days` working days (back when negative) from `start_date`, over
/// the weekend `weekend` names (`1`–`7`, or `11`, which xlib treats as `1`;
/// `12`–`17` are "unsupported" and anything else "invalid") and the
/// holidays. Returns days since 1900-01-01 (not a serial number: one less
/// from March 1900 on), with any time of day as a fraction.
pub fn work_day_intl(start_date: i64, days: f64, weekend: &str, holidays: &[i64]) -> Result<f64> {
    let weekend_days: [Weekday; 2] = match weekend {
        "1" | "11" => [SATURDAY, SUNDAY],
        "2" => [SUNDAY, MONDAY],
        "3" => [MONDAY, TUESDAY],
        "4" => [TUESDAY, WEDNESDAY],
        "5" => [WEDNESDAY, THURSDAY],
        "6" => [THURSDAY, FRIDAY],
        "7" => [FRIDAY, SATURDAY],
        "12" | "13" | "14" | "15" | "16" | "17" => {
            return Err(Error::plain(format!(
                "workday.intl: unsupported weekend code: {weekend}"
            )));
        }
        _ => {
            return Err(Error::plain(format!(
                "workday.intl: invalid weekend code: {weekend}"
            )));
        }
    };
    let midnight = |t: Time| {
        let (y, m, d) = t.ymd();
        Time::date(y, m, d, 0, 0, 0, 0)
    };
    let holiday_set: std::collections::HashSet<Time> = holidays
        .iter()
        .map(|&h| midnight(Time::from_ms(h)))
        .collect();
    let is_work_day =
        |t: Time| !weekend_days.contains(&t.weekday()) && !holiday_set.contains(&midnight(t));
    let mut current = Time::from_ms(start_date);
    let mut days_to_go = go_int(days);
    while days_to_go > 0 {
        current = current.add_date(0, 0, 1);
        if is_work_day(current) {
            days_to_go -= 1;
        }
    }
    while days_to_go < 0 {
        current = current.add_date(0, 0, -1);
        if is_work_day(current) {
            days_to_go += 1;
        }
    }
    Ok(hours(current.sub(day_zero())) / 24.0)
}
