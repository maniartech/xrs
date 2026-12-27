//! Go `statistics/median.go`.

use crate::{Error, Result};

/// Go `statistics.Median`. Median calculates the median value of a slice of float64 numbers.
///
/// Go signature: `func Median(v []float64) (float64, error)`
///
/// Sorted with xlib's own exchange sort (unless already in order), so NaNs
/// end up wherever its swaps leave them.
pub fn median(v: &[f64]) -> Result<f64> {
    let l = v.len();
    if l == 0 {
        return Err(Error::invalid_input());
    }
    let mut v = v.to_vec();
    let sorted = !v.windows(2).any(|w| w.first() > w.get(1));
    if !sorted {
        for i in 0..l {
            for j in i + 1..l {
                if v.get(i) > v.get(j) {
                    v.swap(i, j);
                }
            }
        }
    }
    let at = |i: usize| v.get(i).copied().unwrap_or(0.0);
    if l % 2 == 0 {
        return Ok((at(l / 2) + at(l / 2 - 1)) / 2.0);
    }
    Ok(at(l / 2))
}
