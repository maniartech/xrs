//! Go `text/contains.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `text.Contains`.
///
/// Go signature: `func Contains(a []string, x string) bool`
pub fn contains(a: &[&str], x: &str) -> Result<bool> {
    Err(Error::not_ported("text.Contains"))
}
