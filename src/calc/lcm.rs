//! Go `calc/lcm.go`.

use crate::go::int::go_int;
use crate::{Error, Result};

/// Go `calc.LCM`. LCM function returns the least common multiple of two or more integers.
///
/// Go signature: `func LCM(v []float64) (float64, error)`
///
/// Needs at least three values (two or fewer is `invalid-input`, an xlib
/// quirk). The products wrap in Go's `int`.
pub fn lcm(v: &[f64]) -> Result<f64> {
    let [first, second, rest @ ..] = v else {
        return Err(Error::invalid_input());
    };
    if rest.is_empty() {
        return Err(Error::invalid_input());
    }
    let (v0, v1) = (go_int(*first), go_int(*second));
    let Some(g) = gcd_or_zero(v0, v1) else {
        return Ok(0.0);
    };
    let mut result = v0.wrapping_mul(v1).wrapping_div(g);
    for &item in rest {
        let x = go_int(item);
        let Some(g) = gcd_or_zero(x, result) else {
            return Ok(0.0);
        };
        result = x.wrapping_mul(result).wrapping_div(g);
    }
    #[allow(clippy::cast_precision_loss)] // Go's float64(int)
    Ok(result as f64)
}

/// Go's `for a != 0 { a, b = b%a, a }`: the GCD left in `b`, or `None` when
/// it is 0 (both inputs 0), where Go returns 0 early.
fn gcd_or_zero(mut a: i64, mut b: i64) -> Option<i64> {
    while a != 0 {
        (a, b) = (b.wrapping_rem(a), a);
    }
    (b != 0).then_some(b)
}
