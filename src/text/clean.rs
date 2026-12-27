//! Go `text/clean.go`.

use crate::Result;

/// Go `text.Clean`. Clean removes all non-printable characters from text.
///
/// Go signature: `func Clean(text string) string`
///
/// Removes characters below U+0020 (Go's test `r >= 32 || r > 127` is just
/// `r >= 32`); DEL (U+007F) and the C1 controls stay.
pub fn clean(text: &str) -> Result<String> {
    Ok(text.chars().filter(|&c| u32::from(c) >= 32).collect())
}
