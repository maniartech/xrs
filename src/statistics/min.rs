//! Go `statistics/min.go`.

use crate::go::math::inf;
use crate::{Error, Result, Value};

/// Go `statistics.Min`. Min returns the minimum number from the list of numbers.
///
/// Go signature: `func Min(v []float64) (float64, error)`
///
/// 0 for no numbers (no error, unlike `min_a`).
pub fn min(v: &[f64]) -> Result<f64> {
    let Some(&first) = v.first() else {
        return Ok(0.0);
    };
    Ok(v.iter().fold(first, |m, &x| if x < m { x } else { m }))
}

/// Go `statistics.MinA`. MinA returns the minimum number from the list of numbers and other values (i.e., string or bool).
///
/// Go signature: `func MinA(v []any) (float64, error)`
///
/// Numbers count, `true` is 1, `false` and text are 0; anything else (`Null` included) is `invalid-input`, and so is no value at all.
pub fn min_a(v: &[Value]) -> Result<f64> {
    if v.is_empty() {
        return Err(Error::invalid_input());
    }
    let mut best = inf(1);
    for x in v {
        let val = match x {
            Value::Number(f) => *f,
            #[allow(clippy::cast_precision_loss)] // Go's float64(int)
            Value::Int(i) => *i as f64,
            Value::Bool(b) => f64::from(u8::from(*b)),
            Value::Str(_) => 0.0,
            _ => return Err(Error::invalid_input()),
        };
        if val < best {
            best = val;
        }
    }
    Ok(best)
}
