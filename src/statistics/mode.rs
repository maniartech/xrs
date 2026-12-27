//! Go `statistics/mode.go`.
//!
//! xlib counts with a Go `map[float64]int`. Its keys compare with `==`, so
//! `-0` and `0` are one key (holding the sign of the last one stored), and
//! every NaN is a key of its own that no lookup finds.

use crate::go::sort::sort_floats;
use crate::{Error, Result};

/// Go `statistics.ModeMult`. ModeMult function returns all the most frequently occurring (modal) values in an array or range of data.
///
/// Go signature: `func ModeMult(array []float64) ([]float64, error)`
///
/// All the values that occur most often, ascending; `invalid-input` when none occurs twice.
pub fn mode_mult(array: &[f64]) -> Result<Vec<f64>> {
    // (key, count), with Go's map semantics.
    let mut unique: Vec<(f64, usize)> = Vec::new();
    for &value in array {
        match unique.iter_mut().find(|(k, _)| *k == value) {
            Some(entry) => *entry = (value, entry.1 + 1),
            None => unique.push((value, 1)),
        }
    }
    if unique.is_empty() {
        return Err(Error::invalid_input());
    }
    let max_count = unique.iter().map(|e| e.1).max().unwrap_or(0);
    if max_count <= 1 {
        return Err(Error::invalid_input());
    }
    let mut modes: Vec<f64> = unique
        .iter()
        .filter(|e| e.1 == max_count)
        .map(|e| e.0)
        .collect();
    sort_floats(&mut modes);
    Ok(modes)
}

/// Go `statistics.ModeSngl`. ModeSngl function returns the most frequently occurring, or repetitive, value in an array or range of data.
///
/// Go signature: `func ModeSngl(array []float64) (float64, error)`
///
/// The first value (in order) of those that occur most often; `invalid-input` when none occurs twice.
pub fn mode_sngl(array: &[f64]) -> Result<f64> {
    let count = |value: f64| array.iter().filter(|&&x| x == value).count();
    let (mut max_count, mut mode) = (0, 0.0);
    for &value in array {
        let c = count(value);
        if c > max_count {
            max_count = c;
            mode = value;
        }
    }
    if max_count < 2 {
        return Err(Error::invalid_input());
    }
    Ok(mode)
}
