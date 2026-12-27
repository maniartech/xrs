//! Go `text/trim.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `text.Trim`. Trim removes all leading and trailing spaces from text and reduces multiple internal spaces to a single space.
///
/// Go signature: `func Trim(text string) string`
pub fn trim(text: &str) -> Result<String> {
    Err(Error::not_ported("text.Trim"))
}
