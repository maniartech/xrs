//! Go `calc/series.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.Sequence`. Sequence returns a series of numbers based on the given rows, columns and initial value and step.
///
/// Go signature: `func Sequence(rows, columns, initial, step float64) [][]float64`
pub fn sequence(rows: f64, columns: f64, initial: f64, step: f64) -> Result<Vec<Vec<f64>>> {
    Err(Error::not_ported("calc.Sequence"))
}

/// Go `calc.SeriesSum`. SeriesSum returns the sum of a series of based on the given start, step and cofficients of the series.
///
/// Go signature: `func SeriesSum(x, N, M float64, C []float64) float64`
pub fn series_sum(x: f64, n: f64, m: f64, c: &[f64]) -> Result<f64> {
    Err(Error::not_ported("calc.SeriesSum"))
}
