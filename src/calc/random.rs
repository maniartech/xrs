//! Go `calc/random.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.Rand`. Rand returns a random number between 0 and 1
///
/// Go signature: `func Rand() float64`
pub fn rand() -> Result<f64> {
    Err(Error::not_ported("calc.Rand"))
}

/// Go `calc.RandArray`. RandArray returns an array of random numbers
///
/// Go signature: `func RandArray(rows, columns, min, max float64, wholeNumber bool) [][]float64`
pub fn rand_array(
    rows: f64,
    columns: f64,
    min: f64,
    max: f64,
    whole_number: bool,
) -> Result<Vec<Vec<f64>>> {
    Err(Error::not_ported("calc.RandArray"))
}

/// Go `calc.RandBetween`. RandBetween returns a random number between min and max
///
/// Go signature: `func RandBetween(min, max float64) float64`
pub fn rand_between(min: f64, max: f64) -> Result<f64> {
    Err(Error::not_ported("calc.RandBetween"))
}
