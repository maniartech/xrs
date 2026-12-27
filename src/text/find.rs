//! Go `text/find.go`.

use crate::go::int::go_int;
use crate::{Error, ErrorCode, Result};

/// Go `text.Find`. Find returns the starting position of one text string within another (case-sensitive).
///
/// Go signature: `func Find(findText, withinText string, startNum ...float64) (float64, error)`
///
/// Positions count characters (runes). Only the first `start_num` is used, and
/// one below 1 (or NaN) means 1; +Inf truncates to `MinInt64` and is out of
/// range.
pub fn find(find_text: &str, within_text: &str, start_num: &[f64]) -> Result<f64> {
    if find_text.is_empty() {
        return Err(Error::new(
            ErrorCode::InvalidInput,
            "find_text cannot be empty",
        ));
    }
    let mut start: i64 = 1;
    if let Some(&s) = start_num.first()
        && s >= 1.0
    {
        start = go_int(s);
    }
    let within: Vec<char> = within_text.chars().collect();
    let count = i64::try_from(within.len()).unwrap_or(i64::MAX);
    if start < 1 || start > count {
        return Err(Error::new(
            ErrorCode::InvalidInput,
            "start_num out of range",
        ));
    }
    // 1 <= start <= count, so the slice is in range.
    let from = usize::try_from(start - 1).unwrap_or(0);
    let search: String = within.get(from..).unwrap_or_default().iter().collect();
    let Some(index) = search.find(find_text) else {
        return Err(Error::new(ErrorCode::InvalidInput, "find_text not found"));
    };
    let before = search.get(..index).map_or(0, |s| s.chars().count());
    #[allow(clippy::cast_precision_loss)] // Go's float64(int)
    Ok((start + i64::try_from(before).unwrap_or(0)) as f64)
}
