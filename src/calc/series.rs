//! Go `calc/series.go`.

use super::limits::{MAX_CELLS, MAX_COLUMNS, MAX_ROWS};
use crate::Result;
use crate::go::int::go_int;
use crate::go::math::pow;

/// Go `calc.Sequence`. Sequence returns a series of numbers based on the given rows, columns and initial value and step.
///
/// Go signature: `func Sequence(rows, columns, initial, step float64) [][]float64`
///
/// Sizes are truncated. Below 1, NaN, or beyond an Excel worksheet (1,048,576
/// rows, 16,384 columns, 16,777,216 cells), the result is empty. Each value is
/// the previous plus `step`, accumulated as Go does.
pub fn sequence(rows: f64, columns: f64, initial: f64, step: f64) -> Result<Vec<Vec<f64>>> {
    if !(rows >= 1.0 && columns >= 1.0) {
        return Ok(Vec::new());
    }
    let (r, c) = (rows.trunc(), columns.trunc());
    if r > MAX_ROWS || c > MAX_COLUMNS || r * c > MAX_CELLS {
        return Ok(Vec::new());
    }
    let r = usize::try_from(go_int(rows)).unwrap_or(0);
    let c = usize::try_from(go_int(columns)).unwrap_or(0);
    let mut value = initial;
    Ok((0..r)
        .map(|_| {
            (0..c)
                .map(|_| {
                    let v = value;
                    value += step;
                    v
                })
                .collect()
        })
        .collect())
}

/// Go `calc.SeriesSum`. SeriesSum returns the sum of a series of based on the given start, step and cofficients of the series.
///
/// Go signature: `func SeriesSum(x, N, M float64, C []float64) float64`
pub fn series_sum(x: f64, n: f64, m: f64, c: &[f64]) -> Result<f64> {
    let mut sum = 0.0;
    for (i, &coefficient) in c.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // Go's float64(i)
        let power = n + i as f64 * m;
        sum += coefficient * pow(x, power);
    }
    Ok(sum)
}
