//! Go `text/trim.go`.

use crate::Result;

/// Go `text.Trim`. Trim removes all leading and trailing spaces from text and reduces multiple internal spaces to a single space.
///
/// Go signature: `func Trim(text string) string`
///
/// Go's `strings.Fields` splits on `unicode.IsSpace`, the same characters as
/// Rust's `char::is_whitespace` (checked against Go for every code point), and
/// the fields are joined with single spaces.
pub fn trim(text: &str) -> Result<String> {
    Ok(text.split_whitespace().collect::<Vec<_>>().join(" "))
}
