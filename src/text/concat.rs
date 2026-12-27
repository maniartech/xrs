//! Go `text/concat.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `text.Concat`. Concat concatenates a list of text strings into one string.
///
/// Go signature: `func Concat(texts ...string) string`
pub fn concat(texts: &[&str]) -> Result<String> {
    Err(Error::not_ported("text.Concat"))
}

/// Go `text.Concatenate`. Concatenate is an alias for Concat, provided for Excel compatibility.
///
/// Go signature: `func Concatenate(texts ...string) string`
pub fn concatenate(texts: &[&str]) -> Result<String> {
    Err(Error::not_ported("text.Concatenate"))
}
