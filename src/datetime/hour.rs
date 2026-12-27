//! Go `datetime/hour.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.Hour`. Hour returns the hour component of a time value.
///
/// Go signature: `func Hour(date time.Time) float64`
pub fn hour(date: i64) -> Result<f64> {
    Err(Error::not_ported("datetime.Hour"))
}
