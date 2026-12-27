//! Go `calc/factorial.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.Fact`. Fact returns n! with O(1) lookup using a precomputed table for 0&lt;=n&lt;=170.
///
/// Go signature: `func Fact(input float64) (float64, error)`
pub fn fact(input: f64) -> Result<f64> {
    Err(Error::not_ported("calc.Fact"))
}

/// Go `calc.FactDouble`. FactDouble function calculates the double factorial of the number.
///
/// Go signature: `func FactDouble(input float64) (float64, error)`
pub fn fact_double(input: f64) -> Result<f64> {
    Err(Error::not_ported("calc.FactDouble"))
}
