//! Go `statistics/percentile.go`.

// Go's float64(len) and float64(int): lengths and counts.
#![allow(clippy::cast_precision_loss)]

use crate::go::int::go_int;
use crate::internal::utils;
use crate::{Error, Result};

/// Go `statistics.PercentileExc`. PercentileExc returns the kth percentile of values in a range, where k is in the range 0..1, exclusive.
///
/// Go signature: `func PercentileExc(v []float64, k float64) (float64, error)`
pub fn percentile_exc(v: &[f64], k: f64) -> Result<f64> {
    let n = v.len() as f64;
    if v.is_empty() || !(k >= 1.0 / (n + 1.0) && k <= n / (n + 1.0)) {
        return Err(Error::invalid_input());
    }
    let len = v.len();
    let v = sorted_copy(v);
    let at = |i: usize| v.get(i).copied().unwrap_or(0.0);
    let index = (k * (len + 1) as f64) - 1.0;
    let fractional_part = index - go_int(index) as f64;
    // index >= 0 up to rounding, and int() truncates toward 0.
    let i = usize::try_from(go_int(index)).unwrap_or(0);
    if i >= len - 1 {
        return Ok(at(len - 1));
    }
    Ok(at(i) + fractional_part * (at(i + 1) - at(i)))
}

/// Go `statistics.PercentileInc`. PercentileInc returns the kth percentile of values in a range, where k is in the range 0..1, inclusive.
///
/// Go signature: `func PercentileInc(v []float64, k float64) (float64, error)`
///
/// A NaN `k` gets past xlib's check and indexes at `int(NaN)`, which panics
/// in Go; that is returned as [`ErrorCode::Panic`](crate::ErrorCode::Panic).
pub fn percentile_inc(v: &[f64], k: f64) -> Result<f64> {
    let n = v.len();
    if k < 0.0 || k > 1.0 || n == 0 {
        return Err(Error::invalid_input());
    }
    let v = sorted_copy(v);
    let at = |i: usize| v.get(i).copied().unwrap_or(0.0);
    if n == 1 {
        return Ok(at(0));
    }
    let pos = k * (n - 1) as f64;
    let integer_part = go_int(pos);
    let fraction = pos - integer_part as f64;
    let Ok(i) = usize::try_from(integer_part) else {
        return Err(Error::go_panic(&format!(
            "runtime error: index out of range [{integer_part}]"
        )));
    };
    if i >= n - 1 {
        return Ok(at(n - 1));
    }
    Ok(at(i) + fraction * (at(i + 1) - at(i)))
}

/// xlib's `if !sorted { v = utils.Sort(v) }`, on a copy.
fn sorted_copy(v: &[f64]) -> Vec<f64> {
    let mut v = v.to_vec();
    if v.windows(2).any(|w| w.first() > w.get(1)) {
        utils::sort(&mut v);
    }
    v
}
