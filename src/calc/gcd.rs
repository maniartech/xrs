//! Go `calc/gcd.go`.

use crate::Result;
use crate::go::int::go_int;

/// Go `calc.GCD`.
///
/// Go signature: `func GCD(v []float64) float64`
///
/// Any 0 makes the result 0. Values are truncated with Go's `int(x)`, and the
/// remainder wraps like Go's (`MinInt64 % -1` is 0, where Rust's `%` panics).
pub fn gcd(v: &[f64]) -> Result<f64> {
    let mut result: i64 = 0;
    for &x in v {
        if x == 0.0 {
            return Ok(0.0);
        }
        let mut number = go_int(x);
        while number != 0 {
            (result, number) = (number, result.wrapping_rem(number));
        }
    }
    #[allow(clippy::cast_precision_loss)] // Go's float64(int)
    Ok(result as f64)
}
