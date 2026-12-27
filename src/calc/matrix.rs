//! Go `calc/matrix.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.MDeterm`. MDeterm returns the determinant using Gaussian elimination with partial pivoting.
///
/// Go signature: `func MDeterm(matrix [][]float64) (float64, error)`
pub fn m_determ(matrix: &[&[f64]]) -> Result<f64> {
    Err(Error::not_ported("calc.MDeterm"))
}

/// Go `calc.MInverse`. MatrixInverse calculates the inverse of a square matrix using Gaussian Elimination.
///
/// Go signature: `func MInverse(matrix [][]float64) ([][]float64, error)`
pub fn m_inverse(matrix: &[&[f64]]) -> Result<Vec<Vec<f64>>> {
    Err(Error::not_ported("calc.MInverse"))
}

/// Go `calc.MMinor`. MMinor Returns the matrix minor of an array.
///
/// Go signature: `func MMinor(matrix [][]float64, row, col int) ([][]float64, error)`
pub fn m_minor(matrix: &[&[f64]], row: i64, col: i64) -> Result<Vec<Vec<f64>>> {
    Err(Error::not_ported("calc.MMinor"))
}

/// Go `calc.MMult`. MMmult Returns the matrix product of two arrays.
///
/// Go signature: `func MMult(b, c [][]float64) ([][]float64, error)`
pub fn m_mult(b: &[&[f64]], c: &[&[f64]]) -> Result<Vec<Vec<f64>>> {
    Err(Error::not_ported("calc.MMult"))
}

/// Go `calc.MUnit`. MUnit Returns the unit matrix or the specified dimension.
///
/// Go signature: `func MUnit(dimension float64) ([][]float64, error)`
pub fn m_unit(dimension: f64) -> Result<Vec<Vec<f64>>> {
    Err(Error::not_ported("calc.MUnit"))
}
