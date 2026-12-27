//! Go `datetime/timevalue.go`.

use crate::go::time::{Time, parse_clock};
use crate::{Error, Result};

/// Go `datetime.TimeValue`. TimeValue converts a text string that represents a time to a time.Time value.
///
/// Go signature: `func TimeValue(timeText string) (time.Time, error)`
///
/// Tries Go's layouts `15:04:05`, `15:04`, `3:04:05 PM`, `3:04 PM`,
/// `03:04:05 PM` and `03:04 PM` in turn, with Go's `time.Parse` rules: a
/// fraction after the seconds is dropped, a space matches any run of spaces,
/// and `AM`/`PM` must be upper case. The time is on January 1, 1900.
pub fn time_value(time_text: &str) -> Result<i64> {
    let time_text = time_text.trim();
    const LAYOUTS: [&str; 6] = [
        "15:04:05",
        "15:04",
        "3:04:05 PM",
        "3:04 PM",
        "03:04:05 PM",
        "03:04 PM",
    ];
    for layout in LAYOUTS {
        if let Some((h, m, s)) = parse_clock(layout, time_text) {
            return Ok(Time::date(1900, 1, 1, h, m, s, 0).unix_milli());
        }
    }
    Err(Error::plain(format!(
        "timevalue: invalid time format: {time_text}"
    )))
}
