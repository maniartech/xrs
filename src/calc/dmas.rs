//! Go `calc/DMAS.go`.

use crate::{Error, Result};

/// Go `calc.Divide`. Divide function divides the first number by a second one.
///
/// Go signature: `func Divide(num1, num2 float64) (float64, error)`
pub fn divide(num1: f64, num2: f64) -> Result<f64> {
    if num2 == 0.0 {
        return Err(Error::divide_by_zero());
    }
    Ok(num1 / num2)
}

/// Go `calc.Minus`. Minus subtracts second number from the first one.
///
/// Go signature: `func Minus(num1, num2 float64) float64`
pub fn minus(num1: f64, num2: f64) -> Result<f64> {
    Ok(num1 - num2)
}

/// Go `calc.Product`. Product returns the product of all input numbers supplied in the argument.
///
/// Go signature: `func Product(v []float64) float64`
pub fn product(v: &[f64]) -> Result<f64> {
    Ok(v.iter().fold(1.0, |p, &n| p * n))
}

/// Go `calc.Sum`. Sum returns the sum of the total numbers supplied in the input argument.
///
/// Go signature: `func Sum(v []float64) float64`
///
/// Added in order from +0. (Rust's `Iterator::sum` for floats starts from
/// -0, so an empty or all-negative-zero sum would print `-0`; Go's is `0`.)
pub fn sum(v: &[f64]) -> Result<f64> {
    Ok(v.iter().fold(0.0, |s, &n| s + n))
}

/// Go `calc.SumIf`, an xrs extra (PORT-PLAN.md §4.5): the sum of the
/// numbers `criteria` holds for, from +0.
///
/// Go signature: `func SumIf(v []float64, criteria func(float64) bool) float64`
pub fn sum_if(v: &[f64], criteria: impl Fn(f64) -> bool) -> Result<f64> {
    Ok(v.iter()
        .fold(0.0, |s, &n| if criteria(n) { s + n } else { s }))
}
