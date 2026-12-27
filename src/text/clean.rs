//! Go `text/clean.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `text.Clean`. Clean removes all non-printable characters from text.
///
/// Go signature: `func Clean(text string) string`
pub fn clean(text: &str) -> Result<String> {
    Err(Error::not_ported("text.Clean"))
}
