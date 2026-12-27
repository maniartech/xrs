//! Go `statistics/average.go`.

// Go's float64(len) and float64(int): lengths and counts.
#![allow(clippy::cast_precision_loss)]

use crate::{Error, Result};

/// Go `statistics.Average`. Average returns the average of the provided numbers.
///
/// Go signature: `func Average(v []float64) float64`
///
/// 0 for no numbers.
pub fn average(v: &[f64]) -> Result<f64> {
    if v.is_empty() {
        return Ok(0.0);
    }
    Ok(sum(v) / v.len() as f64)
}

/// Go's `for _, x := range v { sum += x }`, from +0.
pub(crate) fn sum(v: &[f64]) -> f64 {
    v.iter().fold(0.0, |s, x| s + x)
}

/// Go `statistics.AverageIf`, an xrs extra (PORT-PLAN.md §4.5): the mean of
/// the `average_range` entries (or of `v` itself, when `None`) where
/// `criteria` holds for `v`'s entry. `divide-by-zero` when none does, and
/// `invalid-input` when the ranges differ in length.
pub fn average_if(
    v: &[f64],
    criteria: impl Fn(f64) -> bool,
    average_range: Option<&[f64]>,
) -> Result<f64> {
    let actual = match average_range {
        Some(r) if r.len() != v.len() => return Err(Error::invalid_input()),
        Some(r) => r,
        None => v,
    };
    let (mut total, mut count) = (0.0, 0_usize);
    for (val, a) in v.iter().zip(actual) {
        if criteria(*val) {
            total += a;
            count += 1;
        }
    }
    if count == 0 {
        return Err(Error::divide_by_zero());
    }
    Ok(total / count as f64)
}
