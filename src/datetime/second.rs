//! Go `datetime/second.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.Second`. Second returns the second component of a time value.
///
/// Go signature: `func Second(date time.Time) float64`
pub fn second(date: i64) -> Result<f64> {
    Err(Error::not_ported("datetime.Second"))
}
