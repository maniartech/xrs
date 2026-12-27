//! Go `text/text.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `text.Text`. Text converts a number to text in a specified format.
///
/// Go signature: `func Text(value float64, formatCode string) (string, error)`
pub fn text(value: f64, format_code: &str) -> Result<String> {
    Err(Error::not_ported("text.Text"))
}
