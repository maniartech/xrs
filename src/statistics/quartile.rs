//! Go `statistics/quartile.go`.

// Go's float64(len) and float64(int): lengths and counts.
#![allow(clippy::cast_precision_loss)]

use crate::go::int::go_int;
use crate::go::sort::sort_floats;
use crate::{Error, Result};

/// Go `statistics.QuartileExc`. QuartileExc returns the specified quartile of the given array
///
/// Go signature: `func QuartileExc(array []float64, quartile float64) (float64, error)`
pub fn quartile_exc(array: &[f64], quartile: f64) -> Result<f64> {
    quartile_function(array, quartile, true)
}

/// Go `statistics.QuartileInc`. QuartileInc returns the specified quartile of the given array
///
/// Go signature: `func QuartileInc(array []float64, quartile float64) (float64, error)`
pub fn quartile_inc(array: &[f64], quartile: f64) -> Result<f64> {
    quartile_function(array, quartile, false)
}

/// Go's `quartileFunction`. A NaN `quartile` gets past its checks and
/// indexes at `int(NaN)`, a Go panic, returned as
/// [`ErrorCode::Panic`](crate::ErrorCode::Panic).
fn quartile_function(array: &[f64], quartile: f64, exclusive: bool) -> Result<f64> {
    let l = array.len();
    if quartile < 0.0 || quartile > 4.0 || l == 0 {
        return Err(Error::invalid_input());
    }
    if exclusive && (quartile == 0.0 || quartile == 4.0) {
        return Err(Error::invalid_input());
    }
    let mut array = array.to_vec();
    if l == 1 {
        return Ok(array.first().copied().unwrap_or(0.0));
    }
    if array.windows(2).any(|w| w.first() > w.get(1)) {
        sort_floats(&mut array);
    }
    let index = |i: i64| -> Result<f64> {
        usize::try_from(i)
            .ok()
            .and_then(|u| array.get(u))
            .copied()
            .ok_or_else(|| {
                Error::go_panic(&if i < 0 {
                    format!("runtime error: index out of range [{i}]")
                } else {
                    format!("runtime error: index out of range [{i}] with length {l}")
                })
            })
    };
    if exclusive {
        let pos = quartile * (l + 1) as f64 / 4.0;
        if pos <= 1.0 || pos >= l as f64 {
            return Err(Error::invalid_input());
        }
        let lower = go_int(pos);
        let frac = pos - lower as f64;
        let below = index(lower.wrapping_sub(1))?;
        return Ok(below + (index(lower)? - below) * frac);
    }
    let n = l as f64;
    let k = quartile / 4.0;
    let pos = k * (n - 1.0);
    let lower_index = go_int(pos.floor());
    let upper_index = go_int(pos.ceil());
    if lower_index == upper_index {
        return index(lower_index);
    }
    let lower_value = index(lower_index)?;
    let upper_value = index(upper_index)?;
    let weight = pos - lower_index as f64;
    Ok(lower_value + weight * (upper_value - lower_value))
}
