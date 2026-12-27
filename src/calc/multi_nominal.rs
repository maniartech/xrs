//! Go `calc/multi_nominal.go`.

use crate::go::int::go_int;
use crate::{Error, Result};

/// Go `calc.MultiNomial`. MultiNomial returns the multinomial coefficient of a set of values.
///
/// Go signature: `func MultiNomial(a []float64) (float64, error)`
///
/// Go computes the factorials in `int`, which wraps: from 21! on the result
/// is wrong, and from 66! on a product can wrap to 0, where Go panics with an
/// integer division by zero, returned here as
/// [`ErrorCode::Panic`](crate::ErrorCode::Panic).
pub fn multi_nomial(a: &[f64]) -> Result<f64> {
    let mut n: i64 = 0;
    let mut d: i64 = 1;
    for &v in a {
        let k = go_int(v);
        n = n.wrapping_add(k);
        if !(0..=256).contains(&n) {
            return Err(Error::invalid_input());
        }
        // n stayed in 0..=256, so k <= 256.
        for i in 1..=k {
            d = d.wrapping_mul(i);
        }
    }
    let mut f: i64 = 1;
    for i in 1..=n {
        f = f.wrapping_mul(i);
    }
    if d == 0 {
        return Err(Error::go_panic("runtime error: integer divide by zero"));
    }
    #[allow(clippy::cast_precision_loss)] // Go's float64(int)
    Ok(f.wrapping_div(d) as f64)
}
