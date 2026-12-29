//! Go `statistics/mode.go`.
//!
//! xlib counts with a Go `map[float64]int`. Its keys compare with `==`, so
//! `-0` and `0` are one key (holding the sign of the last one stored), and
//! every NaN is a key of its own that no lookup finds.

use std::collections::HashMap;

use crate::go::sort::sort_floats;
use crate::{Error, Result};

/// Go `statistics.ModeMult`. ModeMult function returns all the most frequently occurring (modal) values in an array or range of data.
///
/// Go signature: `func ModeMult(array []float64) ([]float64, error)`
///
/// All the values that occur most often, ascending; `invalid-input` when none occurs twice.
pub fn mode_mult(array: &[f64]) -> Result<Vec<f64>> {
    // key -> (the key as stored, count). Every NaN is a key of its own with
    // a count of 1; since the modes need a count of at least 2, NaNs can
    // only make the map non-empty, which `has_keys` records.
    let mut unique: HashMap<u64, (f64, usize)> = HashMap::with_capacity(array.len());
    let has_keys = !array.is_empty();
    for &value in array.iter().filter(|v| !v.is_nan()) {
        let entry = unique.entry(key(value)).or_insert((value, 0));
        // Go stores the key again on every update: the last zero's sign.
        *entry = (value, entry.1 + 1);
    }
    if !has_keys {
        return Err(Error::invalid_input());
    }
    let max_count = unique.values().map(|e| e.1).max().unwrap_or(1);
    if max_count <= 1 {
        return Err(Error::invalid_input());
    }
    // Distinct, non-NaN values with at most one zero: any order sorts the
    // same, so the map's order doesn't show.
    let mut modes: Vec<f64> = unique
        .values()
        .filter(|e| e.1 == max_count)
        .map(|e| e.0)
        .collect();
    sort_floats(&mut modes);
    Ok(modes)
}

/// A `map[float64]` key for a non-NaN value: `-0` and `0` are one key.
fn key(value: f64) -> u64 {
    if value == 0.0 { 0 } else { value.to_bits() }
}

/// Go `statistics.ModeSngl`. ModeSngl function returns the most frequently occurring, or repetitive, value in an array or range of data.
///
/// Go signature: `func ModeSngl(array []float64) (float64, error)`
///
/// The first value (in order) of those that occur most often; `invalid-input` when none occurs twice.
pub fn mode_sngl(array: &[f64]) -> Result<f64> {
    // Go's `counts[NaN]` finds nothing, so a NaN counts 0 and never wins.
    let mut counts: HashMap<u64, usize> = HashMap::with_capacity(array.len());
    for &value in array.iter().filter(|v| !v.is_nan()) {
        *counts.entry(key(value)).or_insert(0) += 1;
    }
    // Walk the input, as Go does: ties go to the first value.
    let (mut max_count, mut mode) = (0, 0.0);
    for &value in array.iter().filter(|v| !v.is_nan()) {
        let c = counts.get(&key(value)).copied().unwrap_or(0);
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
