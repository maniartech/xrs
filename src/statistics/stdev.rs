//! Go `statistics/stdev.go`.

// Go's float64(len) and float64(int): lengths and counts.
#![allow(clippy::cast_precision_loss)]

use super::average::sum;
use crate::internal::utils::to_float64;
use crate::{Result, Value};

/// Go `statistics.StdevA`. StdevA returns the sample standard deviation of a slice of any values.
///
/// Go signature: `func StdevA(x []any) float64`
///
/// Text is 0 and `true` 1; anything else goes through Go's
/// `utils.ToFloat64`, and counts as 0 if that fails.
pub fn stdev_a(x: &[Value]) -> Result<f64> {
    let x_d = x.iter().fold(0.0, |s, v| s + value_of(v)) / x.len() as f64;
    let mut i = 0.0;
    let mut total = 0.0;
    for v in x {
        match v {
            Value::Str(_) => {}
            other => {
                let d = value_of(other) - x_d;
                total += d * d;
            }
        }
        i += 1.0;
    }
    Ok((total / (i - 1.0)).sqrt())
}

/// Go `statistics.StdevP`. StdevP returns the population standard deviation of a slice of float64 values.
///
/// Go signature: `func StdevP(x []float64) float64`
///
/// NaN for no numbers.
pub fn stdev_p(x: &[f64]) -> Result<f64> {
    let n = x.len() as f64;
    let x_d = sum(x) / n;
    Ok((squares(x, x_d) / n).sqrt())
}

/// Go `statistics.StdevPA`. StdevPA returns the population standard deviation of a slice of any values.
///
/// Go signature: `func StdevPA(x []any) float64`
///
/// Text is 0 and `true` 1; anything else goes through Go's
/// `utils.ToFloat64`, and counts as 0 if that fails.
pub fn stdev_pa(x: &[Value]) -> Result<f64> {
    let n = x.len() as f64;
    let x_d = x.iter().fold(0.0, |s, v| {
        s + match v {
            Value::Number(f) => *f,
            Value::Str(_) => 0.0,
            Value::Bool(b) => f64::from(u8::from(*b)),
            other => to_float64(other).unwrap_or(0.0),
        }
    }) / n;
    let total = x.iter().fold(0.0, |s, v| match v {
        Value::Str(_) => s,
        Value::Bool(b) => {
            let d = f64::from(u8::from(*b)) - x_d;
            s + d * d
        }
        other => {
            let d = to_float64(other).unwrap_or(0.0) - x_d;
            s + d * d
        }
    });
    Ok((total / n).sqrt())
}

/// Go `statistics.StdevS`. StdevS returns the sample standard deviation of a slice of float64 values.
///
/// Go signature: `func StdevS(x []float64) float64`
///
/// NaN for fewer than two numbers.
pub fn stdev_s(x: &[f64]) -> Result<f64> {
    let n = x.len() as f64;
    let x_d = sum(x) / n;
    Ok((squares(x, x_d) / (n - 1.0)).sqrt())
}

/// `Σ (x - mean)²`, from +0.
fn squares(x: &[f64], mean: f64) -> f64 {
    x.iter().fold(0.0, |s, v| s + (v - mean) * (v - mean))
}

/// `StdevA`'s value of an `any`.
fn value_of(v: &Value) -> f64 {
    match v {
        Value::Str(_) => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Number(f) => *f,
        #[allow(clippy::cast_precision_loss)] // Go's float64(int)
        Value::Int(i) => *i as f64,
        other => to_float64(other).unwrap_or(0.0),
    }
}
