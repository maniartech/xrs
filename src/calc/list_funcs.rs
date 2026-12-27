//! Go `calc/list_funcs.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.SUMXMY2`. SUMXMY2 returns the sum of the squares of differences between corresponding values in two slices.
///
/// Go signature: `func SUMXMY2(x, y []int) (float64, error)`
pub fn sumxmy2(x: &[i64], y: &[i64]) -> Result<f64> {
    Err(Error::not_ported("calc.SUMXMY2"))
}

/// Go `calc.SumX2MY2`. SumX2MY2 returns the sum of the sum of squares of the values in two slices.
///
/// Go signature: `func SumX2MY2(x, y []int) (float64, error)`
pub fn sum_x2my2(x: &[i64], y: &[i64]) -> Result<f64> {
    Err(Error::not_ported("calc.SumX2MY2"))
}

/// Go `calc.SumX2PY2`. SumX2PY2 returns the sum of the squares of the values in two slices.
///
/// Go signature: `func SumX2PY2(x, y []int) (float64, error)`
pub fn sum_x2py2(x: &[i64], y: &[i64]) -> Result<f64> {
    Err(Error::not_ported("calc.SumX2PY2"))
}
