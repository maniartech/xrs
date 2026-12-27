//! Go `datetime/date.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.Date`. Date returns a date in go's time.Time form.
///
/// Go signature: `func Date(year, month, day float64) time.Time`
pub fn date(year: f64, month: f64, day: f64) -> Result<i64> {
    Err(Error::not_ported("datetime.Date"))
}
