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

// ----- Go's time.Time arithmetic -----
//
// xlib builds times with `time.Date` and `AddDate`, and measures them with
// `Sub`, `Year`, `Weekday`, `ISOWeek`, …. Go does all of that in wrapping
// 64-bit integer arithmetic, so huge or NaN inputs give wrapped (but exact)
// results: `Date(int(1e9), int(NaN), 10)` is a valid `time.Time` whose
// `UnixMilli()` is -5336598316549471232. [`Time`] ports Go 1.27's
// `src/time/time.go` (BSD-3, see NOTICE) line by line, in UTC and without
// a monotonic reading (every time xlib sees has none: they come from
// `time.UnixMilli` or `time.Date`).

/// `absoluteYears`: the absolute zero instant is March 1 of this year BC.
const ABSOLUTE_YEARS: u64 = 292_277_022_400;
const SECONDS_PER_DAY: i64 = 86_400;
const SECONDS_PER_HOUR: i64 = 3_600;
const SECONDS_PER_MINUTE: i64 = 60;
/// Days from March 1 to December 31.
const MARCH_THRU_DECEMBER: u32 = 306;
const UNIX_TO_INTERNAL: i64 = 62_135_596_800;
const INTERNAL_TO_UNIX: i64 = -UNIX_TO_INTERNAL;
/// `unixToInternal + internalToAbsolute`.
const UNIX_TO_ABSOLUTE: i64 = 9_223_372_028_741_760_000;
const ABSOLUTE_TO_UNIX: i64 = -UNIX_TO_ABSOLUTE;
const NANOS_PER_SECOND: i64 = 1_000_000_000;

/// Go's `time.Duration` in nanoseconds; these are its saturated limits.
pub(crate) const MIN_DURATION: i64 = i64::MIN;
pub(crate) const MAX_DURATION: i64 = i64::MAX;
/// `time.Hour`.
pub(crate) const HOUR: i64 = 3_600 * NANOS_PER_SECOND;

/// Go's `time.Weekday`: Sunday is 0.
pub(crate) type Weekday = i64;
pub(crate) const SUNDAY: Weekday = 0;
pub(crate) const MONDAY: Weekday = 1;
pub(crate) const TUESDAY: Weekday = 2;
pub(crate) const WEDNESDAY: Weekday = 3;
pub(crate) const THURSDAY: Weekday = 4;
pub(crate) const FRIDAY: Weekday = 5;
pub(crate) const SATURDAY: Weekday = 6;

/// A Go `time.Time` in UTC, with no monotonic reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Time {
    /// Seconds since January 1, year 1 (Go's `ext`).
    ext: i64,
    /// Nanoseconds, 0 to 999,999,999 (Go's `wall` without its flags).
    nsec: i32,
}

/// Go's `norm`: moves whole multiples of `base` from `lo` into `hi`, so that
/// `0 <= lo < base`, in wrapping arithmetic.
fn norm(mut hi: i64, mut lo: i64, base: i64) -> (i64, i64) {
    if lo < 0 {
        let n = lo.wrapping_neg().wrapping_sub(1) / base + 1;
        hi = hi.wrapping_sub(n);
        lo = lo.wrapping_add(n.wrapping_mul(base));
    }
    if lo >= base {
        let n = lo / base;
        hi = hi.wrapping_add(n);
        lo = lo.wrapping_sub(n.wrapping_mul(base));
    }
    (hi, lo)
}

/// Go's `dateToAbsDays` (month already 1–12).
#[allow(
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap
)]
fn date_to_abs_days(year: i64, month: i64, day: i64) -> u64 {
    let mut amonth = month as u32;
    let jan_feb = u32::from(amonth < 3);
    amonth += 12 * jan_feb;
    let y = (year as u64)
        .wrapping_sub(u64::from(jan_feb))
        .wrapping_add(ABSOLUTE_YEARS);
    let ayday = (979 * amonth - 2919) >> 5;
    let century = y / 100;
    let cyear = (y % 100) as u32;
    let cday = 1461 * cyear / 4;
    let centurydays = 146_097_u64.wrapping_mul(century) / 4;
    centurydays.wrapping_add(i64::from(cday + ayday).wrapping_add(day).wrapping_sub(1) as u64)
}

/// Go's `absDays.split`: (century, year in the century, day in the
/// March-based year).
#[allow(clippy::cast_possible_truncation)]
fn split_days(days: u64) -> (u64, i64, u32) {
    let d = days.wrapping_mul(4).wrapping_add(3);
    let century = d / 146_097;
    let cd = (d % 146_097) as u32 | 3;
    let p = 2_939_745_u64 * u64::from(cd);
    let (hi, lo) = ((p >> 32) as u32, p as u32);
    (century, i64::from(hi), lo / 2_939_745 / 4)
}

/// Go's `absYday.split`: (March-based month, day of the month).
fn split_yday(ayday: u32) -> (i64, i64) {
    let d = 2141_u32.wrapping_mul(ayday).wrapping_add(197_913);
    (i64::from(d >> 16), 1 + i64::from((d & 0xFFFF) / 2141))
}

#[allow(clippy::cast_possible_wrap)]
fn abs_year(century: u64, cyear: i64, jan_feb: i64) -> i64 {
    (century.wrapping_mul(100).wrapping_sub(ABSOLUTE_YEARS) as i64)
        .wrapping_add(cyear)
        .wrapping_add(jan_feb)
}

/// Go's `absDays.yearYday`.
fn year_yday(days: u64) -> (i64, i64) {
    let (century, cyear, ayday) = split_days(days);
    let jan_feb = i64::from(ayday >= MARCH_THRU_DECEMBER);
    let leap = i64::from(cyear % 4 == 0 && (cyear != 0 || century % 4 == 0));
    let yday = i64::from(ayday) + (1 + 31 + 28) + (leap & !jan_feb) - 365 * jan_feb;
    (abs_year(century, cyear, jan_feb), yday)
}

/// Go's `absDays.weekday`: March 1 of the absolute year was a Wednesday.
#[allow(clippy::cast_possible_wrap)]
fn abs_weekday(days: u64) -> Weekday {
    (days.wrapping_add(WEDNESDAY as u64) % 7) as i64
}

impl Time {
    /// Go's `unixTime(sec, nsec)`.
    fn unix_time(sec: i64, nsec: i32) -> Self {
        Self {
            ext: sec.wrapping_add(UNIX_TO_INTERNAL),
            nsec,
        }
    }

    /// `time.Unix(sec, nsec)`.
    #[allow(clippy::cast_possible_truncation)]
    pub(crate) fn unix(mut sec: i64, mut nsec: i64) -> Self {
        if !(0..NANOS_PER_SECOND).contains(&nsec) {
            let n = nsec / NANOS_PER_SECOND;
            sec = sec.wrapping_add(n);
            nsec -= n * NANOS_PER_SECOND;
            if nsec < 0 {
                nsec += NANOS_PER_SECOND;
                sec = sec.wrapping_sub(1);
            }
        }
        Self::unix_time(sec, nsec as i32)
    }

    /// `time.UnixMilli(ms).UTC()`: how a time comes in from the API.
    pub(crate) fn from_ms(ms: i64) -> Self {
        Self::unix(ms / 1000, (ms % 1000) * 1_000_000)
    }

    /// `t.UnixMilli()`: how a time goes back out (wrapping, as Go's).
    pub(crate) fn unix_milli(self) -> i64 {
        self.unix_sec()
            .wrapping_mul(1000)
            .wrapping_add(i64::from(self.nsec) / 1_000_000)
    }

    fn unix_sec(self) -> i64 {
        self.ext.wrapping_add(INTERNAL_TO_UNIX)
    }

    /// `time.Date(year, month, day, hour, min, sec, nsec, time.UTC)`, every
    /// field normalized as Go does (month 13 is January of the next year).
    #[allow(
        clippy::cast_possible_wrap,
        clippy::cast_possible_truncation,
        clippy::many_single_char_names
    )]
    pub(crate) fn date(
        year: i64,
        month: i64,
        day: i64,
        hour: i64,
        min: i64,
        sec: i64,
        nsec: i64,
    ) -> Self {
        let (year, m) = norm(year, month.wrapping_sub(1), 12);
        let month = m + 1;
        let (sec, nsec) = norm(sec, nsec, NANOS_PER_SECOND);
        let (min, sec) = norm(min, sec, 60);
        let (hour, min) = norm(hour, min, 60);
        let (day, hour) = norm(day, hour, 24);
        let unix = (date_to_abs_days(year, month, day) as i64)
            .wrapping_mul(SECONDS_PER_DAY)
            .wrapping_add(
                hour.wrapping_mul(SECONDS_PER_HOUR)
                    .wrapping_add(min.wrapping_mul(SECONDS_PER_MINUTE))
                    .wrapping_add(sec),
            )
            .wrapping_add(ABSOLUTE_TO_UNIX);
        Self::unix_time(unix, nsec as i32)
    }

    /// Go's `absSec` (in UTC).
    #[allow(clippy::cast_sign_loss)]
    fn abs_sec(self) -> u64 {
        self.unix_sec().wrapping_add(UNIX_TO_ABSOLUTE) as u64
    }

    #[allow(clippy::cast_sign_loss)]
    fn abs_days(self) -> u64 {
        self.abs_sec() / SECONDS_PER_DAY as u64
    }

    /// `t.Date()`: (year, month 1–12, day).
    pub(crate) fn ymd(self) -> (i64, i64, i64) {
        let (century, cyear, ayday) = split_days(self.abs_days());
        let (amonth, day) = split_yday(ayday);
        let jan_feb = i64::from(ayday >= MARCH_THRU_DECEMBER);
        (
            abs_year(century, cyear, jan_feb),
            amonth - jan_feb * 12,
            day,
        )
    }

    pub(crate) fn year(self) -> i64 {
        self.ymd().0
    }

    pub(crate) fn month(self) -> i64 {
        self.ymd().1
    }

    pub(crate) fn day(self) -> i64 {
        self.ymd().2
    }

    /// `t.Clock()`: (hour, minute, second).
    #[allow(clippy::cast_possible_wrap, clippy::cast_sign_loss)]
    pub(crate) fn clock(self) -> (i64, i64, i64) {
        let sec = (self.abs_sec() % SECONDS_PER_DAY as u64) as i64;
        let hour = sec / SECONDS_PER_HOUR;
        let sec = sec - hour * SECONDS_PER_HOUR;
        let min = sec / SECONDS_PER_MINUTE;
        (hour, min, sec - min * SECONDS_PER_MINUTE)
    }

    pub(crate) fn nanosecond(self) -> i64 {
        i64::from(self.nsec)
    }

    pub(crate) fn weekday(self) -> Weekday {
        abs_weekday(self.abs_days())
    }

    pub(crate) fn year_day(self) -> i64 {
        year_yday(self.abs_days()).1
    }

    /// `t.ISOWeek()`: (ISO year, week 1–53).
    #[allow(clippy::cast_sign_loss)]
    pub(crate) fn iso_week(self) -> (i64, i64) {
        let days = self.abs_days();
        let shift = THURSDAY - (abs_weekday(days.wrapping_sub(1)) + 1);
        let thu = days.wrapping_add(shift as u64);
        let (year, yday) = year_yday(thu);
        (year, (yday - 1) / 7 + 1)
    }

    /// `t.AddDate(years, months, days)`.
    pub(crate) fn add_date(self, years: i64, months: i64, days: i64) -> Self {
        let (year, month, day) = self.ymd();
        let (hour, min, sec) = self.clock();
        Self::date(
            year.wrapping_add(years),
            month.wrapping_add(months),
            day.wrapping_add(days),
            hour,
            min,
            sec,
            self.nanosecond(),
        )
    }

    /// `t.Add(d)`: seconds saturate at Go's limits rather than wrap.
    #[allow(clippy::cast_possible_truncation)]
    pub(crate) fn add(mut self, d: i64) -> Self {
        let mut dsec = d / NANOS_PER_SECOND;
        let mut nsec = self.nsec + (d % NANOS_PER_SECOND) as i32;
        if i64::from(nsec) >= NANOS_PER_SECOND {
            dsec += 1;
            nsec -= NANOS_PER_SECOND as i32;
        } else if nsec < 0 {
            dsec -= 1;
            nsec += NANOS_PER_SECOND as i32;
        }
        self.nsec = nsec;
        let sum = self.ext.wrapping_add(dsec);
        self.ext = if (sum > self.ext) == (dsec > 0) {
            sum
        } else if dsec > 0 {
            i64::MAX
        } else {
            -i64::MAX
        };
        self
    }

    /// `t.Sub(u)`, saturating at the `Duration` limits.
    pub(crate) fn sub(self, u: Self) -> i64 {
        let d = self
            .ext
            .wrapping_sub(u.ext)
            .wrapping_mul(NANOS_PER_SECOND)
            .wrapping_add(i64::from(self.nsec - u.nsec));
        if u.add(d) == self {
            d
        } else if self.before(u) {
            MIN_DURATION
        } else {
            MAX_DURATION
        }
    }

    pub(crate) fn before(self, u: Self) -> bool {
        self.ext < u.ext || self.ext == u.ext && self.nsec < u.nsec
    }

    pub(crate) fn after(self, u: Self) -> bool {
        self.ext > u.ext || self.ext == u.ext && self.nsec > u.nsec
    }

    /// `t.IsZero()`: January 1, year 1, 00:00:00 UTC.
    pub(crate) fn is_zero(self) -> bool {
        self.ext == 0 && self.nsec == 0
    }
}

/// `d.Hours()` for a `Duration` in nanoseconds.
#[allow(clippy::cast_precision_loss)]
pub(crate) fn hours(d: i64) -> f64 {
    let hour = d / HOUR;
    let nsec = d % HOUR;
    hour as f64 + nsec as f64 / (60.0 * 60.0 * 1e9)
}

/// The layout elements `time.Parse` needs for xlib's `TimeValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Clock {
    /// `15`
    Hour,
    /// `3`
    Hour12,
    /// `03`
    ZeroHour12,
    /// `04`
    ZeroMinute,
    /// `05`
    ZeroSecond,
    /// `PM`
    Pm,
}

/// Splits a layout into literal text and [`Clock`] elements; `None` for an
/// element this port doesn't support.
fn clock_layout(layout: &str) -> Option<Vec<Result<Clock, u8>>> {
    let b = layout.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&c) = b.get(i) {
        let two = b.get(i..i + 2);
        let (elem, n) = match (c, two) {
            (_, Some(b"15")) => (Ok(Clock::Hour), 2),
            (_, Some(b"03")) => (Ok(Clock::ZeroHour12), 2),
            (_, Some(b"04")) => (Ok(Clock::ZeroMinute), 2),
            (_, Some(b"05")) => (Ok(Clock::ZeroSecond), 2),
            (_, Some(b"PM")) => (Ok(Clock::Pm), 2),
            (b'3', _) => (Ok(Clock::Hour12), 1),
            (
                b'0'..=b'9' | b'_' | b'-' | b'+' | b'.' | b',' | b'Z' | b'J' | b'M' | b'P' | b'p',
                _,
            ) => return None,
            (lit, _) => (Err(lit), 1),
        };
        out.push(elem);
        i += n;
    }
    Some(out)
}

fn is_digit(s: &[u8], i: usize) -> bool {
    s.get(i).is_some_and(u8::is_ascii_digit)
}

/// Go's `getnum`: one or two digits (exactly two when `fixed`).
fn getnum(s: &[u8], fixed: bool) -> Option<(i64, &[u8])> {
    let d = |i: usize| s.get(i).map_or(0, |&c| i64::from(c - b'0'));
    if !is_digit(s, 0) {
        return None;
    }
    if !is_digit(s, 1) {
        return if fixed {
            None
        } else {
            Some((d(0), s.get(1..)?))
        };
    }
    Some((d(0) * 10 + d(1), s.get(2..)?))
}

fn cutspace(s: &[u8]) -> &[u8] {
    let n = s.iter().take_while(|&&c| c == b' ').count();
    s.get(n..).unwrap_or_default()
}

/// Go's `skip` for one literal byte of the layout: a space matches any run
/// of spaces (or the end of the value); anything else must match exactly.
fn skip(value: &[u8], lit: u8) -> Option<&[u8]> {
    if lit == b' ' {
        if value.first().is_some_and(|&c| c != b' ') {
            return None;
        }
        return Some(cutspace(value));
    }
    match value.split_first() {
        Some((&c, rest)) if c == lit => Some(rest),
        _ => None,
    }
}

/// `time.Parse(layout, value)` for layouts built from `15`, `3`, `03`, `04`,
/// `05`, `PM` and literal text; the parsed (hour, minute, second), or `None`
/// where Go returns an error. As in Go, a fraction after the seconds is
/// accepted (and dropped) even though the layout has none, and a space in
/// the layout matches any number of spaces.
pub(crate) fn parse_clock(layout: &str, value: &str) -> Option<(i64, i64, i64)> {
    let elems = clock_layout(layout)?;
    let mut value = value.as_bytes();
    let (mut hour, mut min, mut sec) = (0, 0, 0);
    let (mut pm, mut am) = (false, false);
    for elem in elems {
        match elem {
            Err(lit) => value = skip(value, lit)?,
            Ok(Clock::Hour) => {
                (hour, value) = getnum(value, false)?;
                if !(0..24).contains(&hour) {
                    return None;
                }
            }
            Ok(e @ (Clock::Hour12 | Clock::ZeroHour12)) => {
                (hour, value) = getnum(value, e == Clock::ZeroHour12)?;
                if !(0..=12).contains(&hour) {
                    return None;
                }
            }
            Ok(Clock::ZeroMinute) => {
                (min, value) = getnum(value, true)?;
                if !(0..60).contains(&min) {
                    return None;
                }
            }
            Ok(Clock::ZeroSecond) => {
                (sec, value) = getnum(value, true)?;
                if !(0..60).contains(&sec) {
                    return None;
                }
                // A fraction the layout doesn't have: skipped.
                if value.len() >= 2
                    && matches!(value.first(), Some(b'.' | b','))
                    && is_digit(value, 1)
                {
                    let n = 2 + value
                        .iter()
                        .skip(2)
                        .take_while(|c| c.is_ascii_digit())
                        .count();
                    value = value.get(n..)?;
                }
            }
            Ok(Clock::Pm) => {
                match value.get(..2)? {
                    b"PM" => pm = true,
                    b"AM" => am = true,
                    _ => return None,
                }
                value = value.get(2..)?;
            }
        }
    }
    if !value.is_empty() {
        return None;
    }
    if pm && hour < 12 {
        hour += 12;
    } else if am && hour == 12 {
        hour = 0;
    }
    Some((hour, min, sec))
}
