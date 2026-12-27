//! Go `statistics/skew.go`.

// Go's float64(len) and float64(int): lengths and counts.
#![allow(clippy::cast_precision_loss)]

use super::average::sum;
use super::stdev::{stdev_p, stdev_s};
use crate::{Error, Result};

/// Go `statistics.Skew`.
///
/// Go signature: `func Skew(x []float64) (float64, error)`
///
/// `divide-by-zero` for fewer than 3 values (equal values give NaN, not an error).
pub fn skew(x: &[f64]) -> Result<f64> {
    if x.len() < 3 {
        return Err(Error::divide_by_zero());
    }
    let n = x.len() as f64;
    let x_d = sum(x) / n;
    let s = stdev_s(x)?;
    let total = x.iter().fold(0.0, |t, xi| {
        let num = (xi - x_d) / s;
        t + num * num * num
    });
    Ok((n * total) / ((n - 1.0) * (n - 2.0)))
}

/// Go `statistics.SkewP`.
///
/// Go signature: `func SkewP(x []float64) (float64, error)`
///
/// `divide-by-zero` for fewer than 3 values, or a deviation of 0.
pub fn skew_p(x: &[f64]) -> Result<f64> {
    if x.len() < 3 {
        return Err(Error::divide_by_zero());
    }
    let s = stdev_p(x)?;
    if s == 0.0 {
        return Err(Error::divide_by_zero());
    }
    let n = x.len() as f64;
    let x_d = sum(x) / n;
    let total = x.iter().fold(0.0, |t, xi| {
        let num = (xi - x_d) / s;
        t + num * num * num
    });
    Ok(total / n)
}
