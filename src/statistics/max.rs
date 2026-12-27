//! Go `statistics/max.go`.

use crate::go::math::inf;
use crate::{Error, Result, Value};

/// Go `statistics.Max`. Max returns the maximum number from the list of numbers.
///
/// Go signature: `func Max(v []float64) float64`
///
/// 0 for no numbers. A NaN first stays the answer (nothing is greater than NaN).
pub fn max(v: &[f64]) -> Result<f64> {
    let Some(&first) = v.first() else {
        return Ok(0.0);
    };
    Ok(v.iter().fold(first, |m, &x| if x > m { x } else { m }))
}

/// Go `statistics.MaxA`. MaxA returns the maximum number from the list of numbers and other values (i.e., string or bool).
///
/// Go signature: `func MaxA(v []interface{}) (float64, error)`
///
/// Numbers count, `true` is 1, `false` and text are 0; anything else (`Null` included) is `invalid-input`, and so is no value at all.
pub fn max_a(v: &[Value]) -> Result<f64> {
    if v.is_empty() {
        return Err(Error::invalid_input());
    }
    let mut best = inf(-1);
    for x in v {
        let val = match x {
            Value::Number(f) => *f,
            #[allow(clippy::cast_precision_loss)] // Go's float64(int)
            Value::Int(i) => *i as f64,
            Value::Bool(b) => f64::from(u8::from(*b)),
            Value::Str(_) => 0.0,
            _ => return Err(Error::invalid_input()),
        };
        if val > best {
            best = val;
        }
    }
    Ok(best)
}

/// Go `statistics.MaxIf`, an xrs extra (PORT-PLAN.md §4.5): the largest of
/// the values `criteria` holds for, but starting from `v[0]` whether or not
/// it qualifies, as xlib does. No values at all is Go's index panic,
/// returned as [`ErrorCode::Panic`](crate::ErrorCode::Panic).
pub fn max_if(v: &[f64], criteria: impl Fn(f64) -> bool) -> Result<f64> {
    let Some(&first) = v.first() else {
        return Err(Error::go_panic(
            "runtime error: index out of range [0] with length 0",
        ));
    };
    Ok(v.iter()
        .fold(first, |m, &x| if criteria(x) && x > m { x } else { m }))
}
