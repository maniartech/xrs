//! Go `text/value.go`.

use crate::go::parse::parse_float;
use crate::{Error, ErrorCode, Result};

/// Go `text.NumberValue`. NumberValue converts text to a number in a locale-independent way.
///
/// Go signature: `func NumberValue(text string, separators ...string) (float64, error)`
///
/// `separators` are the decimal and group separators (default `.` and `,`;
/// an empty one means the default). Parsed with Go's `strconv.ParseFloat`.
pub fn number_value(text: &str, separators: &[&str]) -> Result<f64> {
    let decimal_sep = separators
        .first()
        .copied()
        .filter(|s| !s.is_empty())
        .unwrap_or(".");
    let group_sep = separators
        .get(1)
        .copied()
        .filter(|s| !s.is_empty())
        .unwrap_or(",");
    let mut text = text.trim();
    if text.is_empty() {
        return Err(empty());
    }
    let mut is_percent = false;
    if let Some(t) = text.strip_suffix('%') {
        is_percent = true;
        text = t.trim();
    }
    let mut text = text
        .trim_start_matches(CURRENCY)
        .trim()
        .replace(group_sep, "");
    if decimal_sep != "." {
        text = text.replace(decimal_sep, ".");
    }
    let val = parse(&text)?;
    Ok(if is_percent { val / 100.0 } else { val })
}

/// Go `text.Value`. Value converts a text string that represents a number to a number.
///
/// Go signature: `func Value(text string) (float64, error)`
///
/// Trims spaces, a trailing `%` divides by 100, leading currency signs
/// (`$€£¥`) and commas are dropped, and the rest is parsed with Go's
/// `strconv.ParseFloat` (so `0x1p-2`, `inf` and `1e400`'s range error behave as
/// in Go).
pub fn value(text: &str) -> Result<f64> {
    let text = text.trim();
    if text.is_empty() {
        return Err(empty());
    }
    if let Some(num) = text.strip_suffix('%') {
        return Ok(parse_numeric(num.trim())? / 100.0);
    }
    parse_numeric(text)
}

/// The characters `strings.TrimLeft(text, "$€£¥")` removes.
const CURRENCY: [char; 4] = ['$', '€', '£', '¥'];

fn empty() -> Error {
    Error::new(
        ErrorCode::InvalidInput,
        "empty string cannot be converted to number",
    )
}

/// Go's `parseNumericString`.
fn parse_numeric(text: &str) -> Result<f64> {
    parse(text.trim_start_matches(CURRENCY).replace(',', "").trim())
}

/// `strconv.ParseFloat`, with any error (syntax or range) as xlib's.
fn parse(text: &str) -> Result<f64> {
    match parse_float(text) {
        (val, None) => Ok(val),
        (_, Some(_)) => Err(Error::new(
            ErrorCode::InvalidInput,
            "cannot convert text to number",
        )),
    }
}
