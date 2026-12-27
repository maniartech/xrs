//! Go `datetime/minute.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.Minute`. Minute returns the minute component of a time value.
///
/// Go signature: `func Minute(date time.Time) float64`
pub fn minute(date: i64) -> Result<f64> {
    Err(Error::not_ported("datetime.Minute"))
}
