//! Go `statistics/growth.go`.

// Go's float64(len) and float64(int): lengths and counts.
#![allow(clippy::cast_precision_loss)]

use crate::go::math::{exp, log};
use crate::{Error, Result};

/// Go `statistics.Growth`.
///
/// Go signature: `func Growth(knownY, knownX, newX []float64) ([]float64, error)`
///
/// Fits `y = a·e^(bx)` by least squares on `ln y` and predicts each `new_x`
/// (or each `known_x` when `new_x` is empty), *rounded to an integer* as
/// xlib does.
pub fn growth(known_y: &[f64], known_x: &[f64], new_x: &[f64]) -> Result<Vec<f64>> {
    if known_x.len() != known_y.len() {
        return Err(Error::invalid_input());
    }
    if known_y.iter().any(|&v| v <= 0.0) {
        return Err(Error::invalid_input());
    }
    let new_x = if new_x.is_empty() { known_x } else { new_x };
    let n = known_x.len() as f64;
    let (mut sum_x, mut sum_y, mut sum_xy, mut sum_x2) = (0.0, 0.0, 0.0, 0.0);
    for (x, y) in known_x.iter().zip(known_y) {
        sum_x += x;
        sum_y += log(*y);
        sum_xy += x * log(*y);
        sum_x2 += x * x;
    }
    let b = (n * sum_xy - sum_x * sum_y) / (n * sum_x2 - sum_x * sum_x);
    let a = exp((sum_y - b * sum_x) / n);
    Ok(new_x.iter().map(|x| (a * exp(b * x)).round()).collect())
}
