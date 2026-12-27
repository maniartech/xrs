//! Go `datetime/timevalue.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.TimeValue`. TimeValue converts a text string that represents a time to a time.Time value.
///
/// Go signature: `func TimeValue(timeText string) (time.Time, error)`
pub fn time_value(time_text: &str) -> Result<i64> {
    Err(Error::not_ported("datetime.TimeValue"))
}
