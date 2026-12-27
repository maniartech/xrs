//! Go `calc/list_funcs.go`.

use crate::{Error, Result};

/// Go `calc.SUMXMY2`. SUMXMY2 returns the sum of the squares of differences between corresponding values in two slices.
///
/// Go signature: `func SUMXMY2(x, y []int) (float64, error)`
///
/// Go sums in `int`, which wraps silently on overflow; so does this.
pub fn sumxmy2(x: &[i64], y: &[i64]) -> Result<f64> {
    if x.len() != y.len() {
        return Err(Error::invalid_input());
    }
    let val = x.iter().zip(y).fold(0_i64, |acc, (&a, &b)| {
        let d = a.wrapping_sub(b);
        acc.wrapping_add(d.wrapping_mul(d))
    });
    #[allow(clippy::cast_precision_loss)] // Go's float64(int)
    Ok(val as f64)
}

/// Go `calc.SumX2MY2`. SumX2MY2 returns the sum of the sum of squares of the values in two slices.
///
/// Go signature: `func SumX2MY2(x, y []int) (float64, error)`
///
/// Go sums in `int`, which wraps silently on overflow; so does this.
pub fn sum_x2my2(x: &[i64], y: &[i64]) -> Result<f64> {
    let (xs, ys) = sums_of_squares(x, y)?;
    #[allow(clippy::cast_precision_loss)] // Go's float64(int)
    Ok(xs.wrapping_sub(ys) as f64)
}

/// Go `calc.SumX2PY2`. SumX2PY2 returns the sum of the squares of the values in two slices.
///
/// Go signature: `func SumX2PY2(x, y []int) (float64, error)`
///
/// Go sums in `int`, which wraps silently on overflow; so does this.
pub fn sum_x2py2(x: &[i64], y: &[i64]) -> Result<f64> {
    let (xs, ys) = sums_of_squares(x, y)?;
    #[allow(clippy::cast_precision_loss)] // Go's float64(int)
    Ok(xs.wrapping_add(ys) as f64)
}

/// The sums of squares of `x` and of `y`, in wrapping `int` arithmetic.
fn sums_of_squares(x: &[i64], y: &[i64]) -> Result<(i64, i64)> {
    if x.len() != y.len() {
        return Err(Error::invalid_input());
    }
    Ok(x.iter().zip(y).fold((0_i64, 0_i64), |(xs, ys), (&a, &b)| {
        (
            xs.wrapping_add(a.wrapping_mul(a)),
            ys.wrapping_add(b.wrapping_mul(b)),
        )
    }))
}
