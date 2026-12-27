//! Go `calc/base.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.Base`. Base function returns the string representation of the provided number converted into a different base.
///
/// Go signature: `func Base(number int64, radix float64, minL float64) (string, error)`
pub fn base(number: i64, radix: f64, min_l: f64) -> Result<String> {
    Err(Error::not_ported("calc.Base"))
}
