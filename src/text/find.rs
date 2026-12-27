//! Go `text/find.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `text.Find`. Find returns the starting position of one text string within another (case-sensitive).
///
/// Go signature: `func Find(findText, withinText string, startNum ...float64) (float64, error)`
pub fn find(find_text: &str, within_text: &str, start_num: &[f64]) -> Result<f64> {
    Err(Error::not_ported("text.Find"))
}
