//! Go's `time.Time` as xlib sees it: Unix milliseconds, in UTC.
//!
//! The `xlib` API passes every `time.Time` as `i64` Unix milliseconds, and the
//! Go side turns them into `time.UnixMilli(ms).UTC()`. This module converts
//! those to calendar dates and back, and prints them as Go's `String()`.

use std::fmt::Write as _;

const MS_PER_DAY: i64 = 86_400_000;

/// A date and time of day in the proleptic Gregorian calendar, UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Civil {
    pub year: i64,
    /// 1–12.
    pub month: u32,
    /// 1–31.
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    /// 0–999.
    pub milli: u32,
}

/// Splits Unix milliseconds into a UTC date and time.
pub(crate) fn civil(ms: i64) -> Civil {
    let days = ms.div_euclid(MS_PER_DAY);
    let rem = ms.rem_euclid(MS_PER_DAY); // 0..MS_PER_DAY, so the casts below are exact
    let (year, month, day) = civil_from_days(days);
    let rem = u32::try_from(rem).unwrap_or(0);
    Civil {
        year,
        month,
        day,
        hour: rem / 3_600_000,
        minute: rem / 60_000 % 60,
        second: rem / 1000 % 60,
        milli: rem % 1000,
    }
}

/// Days since 1970-01-01 → (year, month, day). Howard Hinnant's algorithm
/// (<https://howardhinnant.github.io/date_algorithms.html>), exact for every
/// `i64` day count that fits the arithmetic.
pub(crate) fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097); // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365; // [0, 399]
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let day = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let month = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = yoe + era * 400 + i64::from(month <= 2);
    (
        year,
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
}

/// (year, month, day) → days since 1970-01-01; the inverse of
/// [`civil_from_days`].
pub(crate) fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400); // [0, 399]
    let m = i64::from(month);
    let mp = if m > 2 { m - 3 } else { m + 9 }; // [0, 11]
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + doe - 719_468
}

/// Go's `appendInt(b, x, width)` from the time package: an optional `-`,
/// then the absolute value zero-padded to `width` digits.
fn push_int(out: &mut String, x: i64, width: usize) {
    if x < 0 {
        out.push('-');
    }
    let _ = write!(out, "{:0width$}", x.unsigned_abs());
}

/// Go's `time.UnixMilli(ms).UTC().String()`, the format `%v` uses:
/// `2006-01-02 15:04:05.999999999 -0700 MST` with trailing zeros of the
/// fraction dropped, e.g. `2024-01-01 00:00:00.5 +0000 UTC`.
pub(crate) fn write_time_string(out: &mut String, ms: i64) {
    let c = civil(ms);
    push_int(out, c.year, 4);
    let _ = write!(
        out,
        "-{:02}-{:02} {:02}:{:02}:{:02}",
        c.month, c.day, c.hour, c.minute, c.second
    );
    if c.milli != 0 {
        let frac = format!("{:03}", c.milli);
        out.push('.');
        out.push_str(frac.trim_end_matches('0'));
    }
    out.push_str(" +0000 UTC");
}

/// [`write_time_string`] into a new `String`.
pub(crate) fn time_string(ms: i64) -> String {
    let mut s = String::new();
    write_time_string(&mut s, ms);
    s
}
