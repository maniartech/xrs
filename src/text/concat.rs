//! Go `text/concat.go`.

use crate::Result;

/// Go `text.Concat`. Concat concatenates a list of text strings into one string.
///
/// Go signature: `func Concat(texts ...string) string`
pub fn concat(texts: &[&str]) -> Result<String> {
    Ok(texts.concat())
}

/// Go `text.Concatenate`. Concatenate is an alias for Concat, provided for Excel compatibility.
///
/// Go signature: `func Concatenate(texts ...string) string`
pub fn concatenate(texts: &[&str]) -> Result<String> {
    Ok(texts.concat())
}
