//! Go `datetime/networkdays_intl.go`.

use super::workday::network_days;
use crate::Result;

/// Go `datetime.NetworkDaysIntl`. NetworkDaysIntl returns the number of working days between two dates, considering custom weekend definitions and holidays.
///
/// Go signature: `func NetworkDaysIntl(startDate, endDate time.Time, weekend string, holidays []time.Time) (float64, error)`
///
/// The same as [`super::net_work_days_intl`].
pub fn network_days_intl(
    start_date: i64,
    end_date: i64,
    weekend: &str,
    holidays: &[i64],
) -> Result<f64> {
    network_days(start_date, end_date, weekend, holidays)
}
