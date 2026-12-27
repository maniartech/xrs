//! Go `text/unicode_funcs.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `text.T`. T converts a value to a text string.
///
/// Go signature: `func T(value interface{}) string`
pub fn t(value: &Value) -> Result<String> {
    Err(Error::not_ported("text.T"))
}

/// Go `text.Unichar`. Unichar returns a character from a Unicode code point number.
///
/// Go signature: `func Unichar(code float64) string`
pub fn unichar(code: f64) -> Result<String> {
    Err(Error::not_ported("text.Unichar"))
}

/// Go `text.Unicode`. Unicode returns the Unicode code point of the first character in a text string.
///
/// Go signature: `func Unicode(text string) float64`
pub fn unicode(text: &str) -> Result<f64> {
    Err(Error::not_ported("text.Unicode"))
}
