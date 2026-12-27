//! Go `datetime/days.go`.

// Go's float64(int): calendar numbers, far below 2^53.
#![allow(clippy::cast_precision_loss)]

use super::date_value::serial;
use crate::Result;
use crate::go::time::Time;

/// Go `datetime.Days`. Days finds the difference between the two dates.
///
/// Go signature: `func Days(date1 time.Time, date2 time.Time) float64`
///
/// The difference of the two dates' serial numbers.
pub fn days(date1: i64, date2: i64) -> Result<f64> {
    Ok(serial(Time::from_ms(date1)) - serial(Time::from_ms(date2)))
}

/// Go `datetime.Days360`. Days360 finds the difference between two dates according to a 360 day year calendar.
///
/// Go signature: `func Days360(startDate, endDate time.Time) float64`
///
/// xlib's 30/360 count: a 31st start day becomes 30, and a 31st end day
/// becomes 30 only when the start day is 30 (now).
pub fn days360(start_date: i64, end_date: i64) -> Result<f64> {
    let (s, e) = (Time::from_ms(start_date), Time::from_ms(end_date));
    let mut start_day = s.day();
    let mut end_day = e.day();
    if start_day == 31 {
        start_day = 30;
    }
    if end_day == 31 && start_day == 30 {
        end_day = 30;
    }
    let years = e.year() - s.year();
    let months = e.month() - s.month();
    let days = end_day - start_day;
    Ok((years * 360 + months * 30 + days) as f64)
}
