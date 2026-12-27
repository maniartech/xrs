//! Go `text/textjoin.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `text.TextJoin`. TextJoin combines text from multiple strings with a delimiter between each value.
///
/// Go signature: `func TextJoin(delimiter string, ignoreEmpty bool, texts ...string) string`
pub fn text_join(delimiter: &str, ignore_empty: bool, texts: &[&str]) -> Result<String> {
    Err(Error::not_ported("text.TextJoin"))
}
