//! Go `calc/shorts.go`.

use std::f64::consts::PI;

use crate::go::int::go_int;
use crate::go::math;
use crate::{Error, Result};

/// Go `calc.ACoth`.
///
/// Go signature: `func ACoth(input float64) float64`
pub fn a_coth(input: f64) -> Result<f64> {
    Ok(0.5 * math::log((input + 1.0) / (input - 1.0)))
}

/// Go `calc.Abs`. Math Functions
///
/// Go signature: `func Abs(input float64) float64`
pub fn abs(input: f64) -> Result<f64> {
    Ok(input.abs())
}

/// Go `calc.Acos`. Trignometric Functions
///
/// Go signature: `func Acos(input float64) float64`
pub fn acos(input: f64) -> Result<f64> {
    Ok(math::acos(input))
}

/// Go `calc.Acosh`. Acosh calculates the inverse hyperbolic cosine of a number and returns the angle in the radian.
///
/// Go signature: `func Acosh(input float64) float64`
pub fn acosh(input: f64) -> Result<f64> {
    Ok(math::acosh(input))
}

/// Go `calc.Asin`. Asin calculates the inverse sine of a number and returns an angle in the radians between -π/2 and π/2.
///
/// Go signature: `func Asin(input float64) float64`
pub fn asin(input: f64) -> Result<f64> {
    Ok(math::asin(input))
}

/// Go `calc.Asinh`. Asinh function returns the inverse hyperbolic sine of a number and returns the angle in the radian.
///
/// Go signature: `func Asinh(input float64) float64`
pub fn asinh(input: f64) -> Result<f64> {
    Ok(math::asinh(input))
}

/// Go `calc.Atan`. Atan calculates the inverse tangent of a number and returns an angle in the radians between -π/2 and π/2.
///
/// Go signature: `func Atan(input float64) float64`
pub fn atan(input: f64) -> Result<f64> {
    Ok(math::atan(input))
}

/// Go `calc.Atanh`. Atanh returns the inverse hyperbolic tangent of a number and returns the angle in radian.
///
/// Go signature: `func Atanh(input float64) float64`
pub fn atanh(input: f64) -> Result<f64> {
    Ok(math::atanh(input))
}

/// Go `calc.CSC`. CSC function calculates the cosecant of a number and returns the angle in the radian.
///
/// Go signature: `func CSC(input float64) float64`
pub fn csc(input: f64) -> Result<f64> {
    Ok(1.0 / math::sin(input))
}

/// Go `calc.Cos`. Cos function calculates the cosine of the given number and returns the angle in radian.
///
/// Go signature: `func Cos(input float64) float64`
pub fn cos(input: f64) -> Result<f64> {
    Ok(math::cos(input))
}

/// Go `calc.Cosh`. Cosh function calculates the hyperbolic cosine of a number and returns an angle in the radian.
///
/// Go signature: `func Cosh(input float64) float64`
pub fn cosh(input: f64) -> Result<f64> {
    Ok(math::cosh(input))
}

/// Go `calc.Deg2Rad`. Deg2Rad function converts degree to radian.
///
/// Go signature: `func Deg2Rad(input float64) float64`
///
/// Go folds `math.Pi / 180` exactly at compile time; Rust's `PI / 180.0`
/// rounds twice, but happens to give the same `f64` (checked).
pub fn deg2rad(input: f64) -> Result<f64> {
    Ok(input * (PI / 180.0))
}

/// Go `calc.Even`. Even function returns nearest even integer rounded up to the given input number.
///
/// Go signature: `func Even(input float64) float64`
///
/// Built on [`super::floor()`] and [`super::ceiling()`] with significance 2, so
/// `ceiling`'s rounding to 12 decimals applies to positive numbers.
pub fn even(input: f64) -> Result<f64> {
    if input < 0.0 {
        super::floor(input, 2.0)
    } else {
        super::ceiling(input, 2.0)
    }
}

/// Go `calc.Exp`. Exp function returns the result of a constant e raised to the power of a number.
///
/// Go signature: `func Exp(input float64) float64`
pub fn exp(input: f64) -> Result<f64> {
    Ok(math::exp(input))
}

/// Go `calc.Int`. Int function rounds down the given number to the nearest integer toward zero.
///
/// Go signature: `func Int(input float64) float64`
pub fn int(input: f64) -> Result<f64> {
    Ok(input.trunc())
}

/// Go `calc.LN`. LN function returns the natural logarithm of a number that is inverse of an exponential function.
///
/// Go signature: `func LN(input float64) float64`
pub fn ln(input: f64) -> Result<f64> {
    Ok(math::log(input))
}

/// Go `calc.Log10`. Log10 function returns the base 10 logarithm of an input number.
///
/// Go signature: `func Log10(input float64) float64`
pub fn log10(input: f64) -> Result<f64> {
    Ok(math::log10(input))
}

/// Go `calc.Odd`. Odd function returns the nearest odd integer after rounding up the input number.
///
/// Go signature: `func Odd(input float64) float64`
///
/// The parity check uses Go's `int(x)`, so NaN and ±Inf (`MinInt64`, even)
/// take the "add 1" branch.
pub fn odd(input: f64) -> Result<f64> {
    if input < 0.0 {
        let f = input.floor();
        return Ok(if go_int(f) % 2 == 0 { f - 1.0 } else { f });
    }
    let c = input.ceil();
    Ok(if go_int(c) % 2 == 0 { c + 1.0 } else { c })
}

/// Go `calc.Quotient`. Quotient function returns only the integer portion of the result for division operation and discards the remainder.
///
/// Go signature: `func Quotient(n float64, d float64) (float64, error)`
pub fn quotient(n: f64, d: f64) -> Result<f64> {
    if d == 0.0 {
        return Err(Error::divide_by_zero());
    }
    #[allow(clippy::cast_precision_loss)] // Go's float64(int(n / d))
    Ok(go_int(n / d) as f64)
}

/// Go `calc.Rad2Deg`. Rad2Deg function converts radian to degree.
///
/// Go signature: `func Rad2Deg(input float64) float64`
///
/// `180 / math.Pi` is folded exactly in Go; Rust's `180.0 / PI` gives the
/// same `f64` (checked).
pub fn rad2deg(input: f64) -> Result<f64> {
    Ok(input * (180.0 / PI))
}

/// Go `calc.Sign`. Sign Accepts a Number and returns the sign of the number.
///
/// Go signature: `func Sign(input float64) float64`
pub fn sign(input: f64) -> Result<f64> {
    Ok(if input > 0.0 {
        1.0
    } else if input < 0.0 {
        -1.0
    } else {
        0.0
    })
}

/// Go `calc.Sin`. Sin function calculates the sine of a given number and returns the angle in radian.
///
/// Go signature: `func Sin(input float64) float64`
pub fn sin(input: f64) -> Result<f64> {
    Ok(math::sin(input))
}

/// Go `calc.Sinh`. Sinh function calculates the hyperbolic sine of a number and returns the angle in radian.
///
/// Go signature: `func Sinh(input float64) float64`
pub fn sinh(input: f64) -> Result<f64> {
    Ok(math::sinh(input))
}

/// Go `calc.Sqrt`. Sqrt function returns a positive square root for an input value.
///
/// Go signature: `func Sqrt(input float64) (float64, error)`
pub fn sqrt(input: f64) -> Result<f64> {
    if input < 0.0 {
        return Err(Error::invalid_input());
    }
    Ok(input.sqrt())
}

/// Go `calc.SqrtPi`. SqrtPi function returns the value of number multiplied by Pi.
///
/// Go signature: `func SqrtPi(input float64) (float64, error)`
pub fn sqrt_pi(input: f64) -> Result<f64> {
    if input < 0.0 {
        return Err(Error::invalid_input());
    }
    Ok((input * PI).sqrt())
}

/// Go `calc.SumSQ`.
///
/// Go signature: `func SumSQ(input []float64) float64`
pub fn sum_sq(input: &[f64]) -> Result<f64> {
    Ok(input.iter().fold(0.0, |s, &v| s + v * v))
}

/// Go `calc.Tan`. Tan function calculates the tangent of a number and returns the angle in radian.
///
/// Go signature: `func Tan(input float64) float64`
pub fn tan(input: f64) -> Result<f64> {
    Ok(math::tan(input))
}

/// Go `calc.Tanh`. Tanh function calculates the hyperbolic tangent of a number and returns the angle in radian.
///
/// Go signature: `func Tanh(input float64) float64`
pub fn tanh(input: f64) -> Result<f64> {
    Ok(math::tanh(input))
}

/// Go `calc.Trunc`. Trunc function returns a truncated number to the given precision.
///
/// Go signature: `func Trunc(input float64) float64`
pub fn trunc(input: f64) -> Result<f64> {
    Ok(input.trunc())
}
