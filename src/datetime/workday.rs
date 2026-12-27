//! Go `datetime/workday.go`.

use super::date_value::{day_zero, serial};
use crate::go::int::go_int;
use crate::go::time::{
    FRIDAY, HOUR, MONDAY, SATURDAY, SUNDAY, THURSDAY, TUESDAY, Time, WEDNESDAY, Weekday,
};
use crate::{Error, Result};

/// Go `datetime.NetWorkDaysIntl`.
///
/// Go signature: `func NetWorkDaysIntl(startDate, endDate time.Time, weekend string, holidays []time.Time) (float64, error)`
pub fn net_work_days_intl(
    start_date: i64,
    end_date: i64,
    weekend: &str,
    holidays: &[i64],
) -> Result<f64> {
    network_days(start_date, end_date, weekend, holidays)
}

/// Go `datetime.NetWorkdays`.
///
/// Go signature: `func NetWorkdays(startDate, endDate time.Time, holidays []time.Time) (float64, error)`
///
/// [`net_work_days_intl`] with Saturday and Sunday as the weekend.
pub fn net_workdays(start_date: i64, end_date: i64, holidays: &[i64]) -> Result<f64> {
    network_days(start_date, end_date, "1", holidays)
}

/// Go `datetime.WorkDay`. WorkDay returns the date of the workday that is a specified number of working days before or after a date.
///
/// Go signature: `func WorkDay(startDate time.Time, days float64, holidays []time.Time) (time.Time, error)`
///
/// Steps forward over Saturdays, Sundays and holidays. Only forward: a
/// negative `days` returns `start_date`'s day. xlib's holiday check drops the
/// *first* holiday of the list (not the one matched) each time a holiday is
/// skipped, which is copied as is.
pub fn work_day(start_date: i64, days: f64, holidays: &[i64]) -> Result<i64> {
    let start = Time::from_ms(start_date);
    let mut final_serial = serial(start);
    let mut week_day = start.weekday();
    #[allow(clippy::cast_precision_loss)] // Go's float64(int(days))
    let mut days = go_int(days) as f64;
    let holidays: Vec<f64> = holidays.iter().map(|&h| serial(Time::from_ms(h))).collect();
    let mut rest: &[f64] = &holidays;
    while days > 0.0 {
        final_serial += 1.0;
        week_day = (week_day + 1) % 7;
        if week_day == SATURDAY || week_day == SUNDAY {
            continue;
        }
        if rest.contains(&final_serial) {
            rest = rest.get(1..).unwrap_or_default();
        } else {
            days -= 1.0;
        }
    }
    let offset = go_int(final_serial - 2.0)
        .wrapping_mul(24)
        .wrapping_mul(HOUR);
    Ok(day_zero().add(offset).unix_milli())
}

/// Go's `networkDaysIntl`. `weekend` is a code (`1`–`7` for two days, `11`–
/// `17` for one) or seven `0`/`1` characters from Monday; anything else is
/// `invalid-input`. Days are counted inclusively, negative when
/// `end_date` is before `start_date`.
pub(crate) fn network_days(
    start_date: i64,
    end_date: i64,
    weekend: &str,
    holidays: &[i64],
) -> Result<f64> {
    let weekend_days: Vec<Weekday> = match weekend {
        "1" => vec![SATURDAY, SUNDAY],
        "2" => vec![SUNDAY, MONDAY],
        "3" => vec![MONDAY, TUESDAY],
        "4" => vec![TUESDAY, WEDNESDAY],
        "5" => vec![WEDNESDAY, THURSDAY],
        "6" => vec![THURSDAY, FRIDAY],
        "7" => vec![FRIDAY, SATURDAY],
        "11" => vec![SUNDAY],
        "12" => vec![MONDAY],
        "13" => vec![TUESDAY],
        "14" => vec![WEDNESDAY],
        "15" => vec![THURSDAY],
        "16" => vec![FRIDAY],
        "17" => vec![SATURDAY],
        _ => {
            if weekend.len() != 7 {
                return Err(Error::invalid_input());
            }
            // Go's `for i, char := range weekend`: i is a byte offset.
            weekend
                .char_indices()
                .filter(|&(_, c)| c == '1')
                .map(|(i, _)| i64::try_from(i + 1).unwrap_or(0) % 7)
                .collect()
        }
    };
    let (mut start, mut end) = (Time::from_ms(start_date), Time::from_ms(end_date));
    let mut reverse = 1;
    if end.before(start) {
        (start, end) = (end, start);
        reverse = -1;
    }
    let holidays: Vec<f64> = holidays.iter().map(|&h| serial(Time::from_ms(h))).collect();
    let mut week_day = start.weekday();
    let mut day_counter = serial(start);
    let end_serial = serial(end);
    let mut days: i64 = 0;
    while day_counter <= end_serial {
        let skip = weekend_days.contains(&week_day) || holidays.contains(&day_counter);
        day_counter += 1.0;
        week_day = (week_day + 1) % 7;
        if !skip {
            days += 1;
        }
    }
    #[allow(clippy::cast_precision_loss)] // a day count
    Ok((days * reverse) as f64)
}
