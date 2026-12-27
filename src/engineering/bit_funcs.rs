//! Go `engineering/bit_funcs.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `engineering.BitAnd`. BitAnd returns bitwise AND ( & ) operation between two operands.
///
/// Go signature: `func BitAnd(num1, num2 float64) (float64, error)`
pub fn bit_and(num1: f64, num2: f64) -> Result<f64> {
    Err(Error::not_ported("engineering.BitAnd"))
}

/// Go `engineering.BitLShift`. BitLShift returns number with its bits shifted to left by a specified amount.
///
/// Go signature: `func BitLShift(num1, shift float64) (float64, error)`
pub fn bit_l_shift(num1: f64, shift: f64) -> Result<f64> {
    Err(Error::not_ported("engineering.BitLShift"))
}

/// Go `engineering.BitOr`. BitOr returns bitwise OR ( | ) operation between two operands.
///
/// Go signature: `func BitOr(num1, num2 float64) (float64, error)`
pub fn bit_or(num1: f64, num2: f64) -> Result<f64> {
    Err(Error::not_ported("engineering.BitOr"))
}

/// Go `engineering.BitRShift`. BitXOR returns bitwise Exclusive OR ( ^ ) operation between two operands.
///
/// Go signature: `func BitRShift(num1, shift float64) (float64, error)`
pub fn bit_r_shift(num1: f64, shift: f64) -> Result<f64> {
    Err(Error::not_ported("engineering.BitRShift"))
}

/// Go `engineering.BitXOR`. BitXOR returns bitwise Exclusive OR ( ^ ) operation between two operands.
///
/// Go signature: `func BitXOR(num1, num2 float64) (float64, error)`
pub fn bit_xor(num1: f64, num2: f64) -> Result<f64> {
    Err(Error::not_ported("engineering.BitXOR"))
}
