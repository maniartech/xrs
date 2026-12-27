//! Go `datetime/date_dif.go`.

// Go's float64(int): calendar numbers, far below 2^53.
#![allow(clippy::cast_precision_loss)]

use crate::go::time::{Time, hours};
use crate::{Error, Result};

/// Go `datetime.DateDif`. DateDif function calculates the number of days, months, or years between two dates.
///
/// Go signature: `func DateDif(startDate, endDate time.Time, unit string) (float64, error)`
///
/// Units `Y`, `M`, `D`, `MD`, `YM` and `YD`, as xlib computes them (which
/// is not always Excel's answer: `M` ignores the days, and `D` can be
/// fractional when the times of day differ). Any other unit is
/// `invalid-input`.
pub fn date_dif(start_date: i64, end_date: i64, unit: &str) -> Result<f64> {
    let (s, e) = (Time::from_ms(start_date), Time::from_ms(end_date));
    Ok(match unit {
        "Y" => (e.year() - s.year()) as f64,
        "M" => {
            let mut years = e.year() - s.year();
            let mut months = e.month() - s.month();
            if months < 0 {
                years -= 1;
                months += 12;
            }
            (years * 12 + months) as f64
        }
        "D" => hours(e.sub(s)) / 24.0,
        "MD" => hours(Time::date(s.year(), s.month(), e.day(), 0, 0, 0, 0).sub(s)) / 24.0,
        "YM" => (Time::date(s.year(), e.month(), s.day(), 0, 0, 0, 0).month() - s.month()) as f64,
        "YD" => {
            (Time::date(s.year(), e.month(), e.day(), 0, 0, 0, 0).year_day() - s.year_day()) as f64
        }
        _ => return Err(Error::invalid_input()),
    })
}
