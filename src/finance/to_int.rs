//! Go `finance/to_int.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.ConvertToInt`. ConvertToInt, converts inputs into integer type
///
/// Go signature: `func ConvertToInt(input string) (int, int, error)`
pub fn convert_to_int(input: &str) -> Result<(i64, i64)> {
    Err(Error::not_ported("finance.ConvertToInt"))
}

/// Go `finance.Split`.
///
/// Go signature: `func Split(input string) ([]string, error)`
pub fn split(input: &str) -> Result<Vec<String>> {
    Err(Error::not_ported("finance.Split"))
}
