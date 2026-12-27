//! Go `statistics/trim_mean.go`.

// Go's float64(len) and float64(int): lengths and counts.
#![allow(clippy::cast_precision_loss)]

use crate::go::int::go_int;
use crate::internal::utils;
use crate::{Error, Result};

/// Go `statistics.TrimMean`. TrimMean returns the mean of the given data set after trimming a proportion of the highest and lowest values.
///
/// Go signature: `func TrimMean(array []float64, percent float64) (float64, error)`
///
/// Drops `int(int(percent·n) / 2)` values from each end after xlib's sort. A
/// NaN `percent` gets past the check, and Go's slice bounds panic, returned
/// as [`ErrorCode::Panic`](crate::ErrorCode::Panic).
pub fn trim_mean(array: &[f64], percent: f64) -> Result<f64> {
    if percent < 0.0 || percent > 1.0 {
        return Err(Error::invalid_input());
    }
    let len = array.len();
    if len == 0 {
        return Ok(0.0);
    }
    if len == 1 {
        return Ok(array.first().copied().unwrap_or(0.0));
    }
    let mut sorted = array.to_vec();
    utils::sort(&mut sorted);
    let trim = go_int(percent * len as f64) / 2;
    let n = i64::try_from(len).unwrap_or(i64::MAX);
    let high = n.wrapping_sub(trim);
    let kept = usize::try_from(trim)
        .ok()
        .zip(usize::try_from(high).ok())
        .and_then(|(lo, hi)| sorted.get(lo..hi));
    let Some(kept) = kept else {
        return Err(Error::go_panic(&format!(
            "runtime error: slice bounds out of range [:{high}] with capacity {len}"
        )));
    };
    Ok(kept.iter().fold(0.0, |s, v| s + v) / (len as f64 - 2.0 * trim as f64))
}
