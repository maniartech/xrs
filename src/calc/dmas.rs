//! Go `calc/DMAS.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.Divide`. Divide function divides the first number by a second one.
///
/// Go signature: `func Divide(num1, num2 float64) (float64, error)`
pub fn divide(num1: f64, num2: f64) -> Result<f64> {
    Err(Error::not_ported("calc.Divide"))
}

/// Go `calc.Minus`. Minus subtracts second number from the first one.
///
/// Go signature: `func Minus(num1, num2 float64) float64`
pub fn minus(num1: f64, num2: f64) -> Result<f64> {
    Err(Error::not_ported("calc.Minus"))
}

/// Go `calc.Product`. Product returns the product of all input numbers supplied in the argument.
///
/// Go signature: `func Product(v []float64) float64`
pub fn product(v: &[f64]) -> Result<f64> {
    Err(Error::not_ported("calc.Product"))
}

/// Go `calc.Sum`. Sum returns the sum of the total numbers supplied in the input argument.
///
/// Go signature: `func Sum(v []float64) float64`
pub fn sum(v: &[f64]) -> Result<f64> {
    Err(Error::not_ported("calc.Sum"))
}
