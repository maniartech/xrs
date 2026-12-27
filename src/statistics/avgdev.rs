//! Go `statistics/avgdev.go`.

// Go's float64(len) and float64(int): lengths and counts.
#![allow(clippy::cast_precision_loss)]

use super::average::sum;
use crate::Result;

/// Go `statistics.AveDev`. AveDev calculates the average absolute deviation from the mean for a dataset.
///
/// Go signature: `func AveDev(v []float64) float64`
///
/// 0 for no numbers.
pub fn ave_dev(v: &[f64]) -> Result<f64> {
    let n = v.len() as f64;
    if n == 0.0 {
        return Ok(0.0);
    }
    let mean = sum(v) / n;
    let d = v.iter().fold(0.0, |d, val| {
        if val - mean < 0.0 {
            d + -(val - mean)
        } else {
            d + (val - mean)
        }
    });
    Ok(d / n)
}
