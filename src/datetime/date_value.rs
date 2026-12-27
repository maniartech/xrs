//! Go `datetime/date_value.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `datetime.DateValue`. DateValue converts a date and then converts itto a serial number.
///
/// Go signature: `func DateValue(date any) (float64, error)`
pub fn date_value(date: &Value) -> Result<f64> {
    Err(Error::not_ported("datetime.DateValue"))
}
