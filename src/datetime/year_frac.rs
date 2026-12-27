//! Go `datetime/year_frac.go`.

use super::date_value::serial;
use super::days::days360;
use super::is_leap_year::is_leap_year;
use super::shorts::year;
use crate::go::time::Time;
use crate::{Error, Result};

/// Go `datetime.YearFrac`. YearFrac finds the fraction of year between two dates
///
/// Go signature: `func YearFrac(date1 time.Time, date2 time.Time, basis float64) (float64, error)`
///
/// xlib's own formula, not Excel's: the day count (30/360 for basis 0,
/// actual for 1–3) over 360, 365 or 366 times the number of calendar years
/// the dates touch. Basis 1 uses 366 only when both years are leap years.
pub fn year_frac(date1: i64, date2: i64, basis: f64) -> Result<f64> {
    let date1_val = serial(Time::from_ms(date1));
    let date2_val = serial(Time::from_ms(date2));
    let year_diff = year(date2)? - year(date1)? + 1.0;
    let actual = (date1_val - date2_val).abs();
    Ok(if basis == 0.0 {
        days360(date1, date2)?.abs() / (360.0 * year_diff)
    } else if basis == 1.0 {
        if is_leap_year(year(date1)?)? && is_leap_year(year(date2)?)? {
            actual / (366.0 * year_diff)
        } else {
            actual / (365.0 * year_diff)
        }
    } else if basis == 2.0 {
        actual / (360.0 * year_diff)
    } else if basis == 3.0 {
        actual / (365.0 * year_diff)
    } else {
        return Err(Error::invalid_input());
    })
}
