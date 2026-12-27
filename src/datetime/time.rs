//! Go `datetime/time.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.Time`. Time creates a time value from hour, minute, and second components.
///
/// Go signature: `func Time(hour, minute, second int) time.Time`
pub fn time(hour: i64, minute: i64, second: i64) -> Result<i64> {
    Err(Error::not_ported("datetime.Time"))
}
