//! Go `text/value.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `text.NumberValue`. NumberValue converts text to a number in a locale-independent way.
///
/// Go signature: `func NumberValue(text string, separators ...string) (float64, error)`
pub fn number_value(text: &str, separators: &[&str]) -> Result<f64> {
    Err(Error::not_ported("text.NumberValue"))
}

/// Go `text.Value`. Value converts a text string that represents a number to a number.
///
/// Go signature: `func Value(text string) (float64, error)`
pub fn value(text: &str) -> Result<f64> {
    Err(Error::not_ported("text.Value"))
}
