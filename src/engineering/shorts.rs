//! Go `engineering/shorts.go`.
//!
//! The base conversions take a float through Go's `int(x)` (NaN and ±Inf
//! become `MinInt64`). `bin2dec` and `oct2dec` read the decimal digits of
//! that integer as binary or octal and ignore Go's parse error: a digit
//! out of range (`bin2dec(12)`) gives 0.

use crate::Result;
use crate::calc::base;
use crate::go::int::go_int;
use crate::go::math::exp;
use crate::go::parse::parse_int;

/// Go `engineering.Bin2Dec`. Bin2Dec converts a binary number to decimal.
///
/// Go signature: `func Bin2Dec(x float64) int64`
pub fn bin2dec(x: f64) -> Result<i64> {
    Ok(parse_int(&go_int(x).to_string(), 2).0)
}

/// Go `engineering.Bin2Hex`. Bin2Hex converts a binary number to its hexadecimal representation.
///
/// Go signature: `func Bin2Hex(x float64) string`
pub fn bin2hex(x: f64) -> Result<String> {
    dec2hex(via_float(bin2dec(x)?))
}

/// Go `engineering.Bin2Oct`. Bin2Oct converts a binary number to its octal representation.
///
/// Go signature: `func Bin2Oct(x float64) string`
pub fn bin2oct(x: f64) -> Result<String> {
    dec2oct(via_float(bin2dec(x)?))
}

/// Go `engineering.Dec2Bin`. Dec2Bin converts a decimal number to binary.
///
/// Go signature: `func Dec2Bin(x float64) string`
///
/// Negative numbers get a `-` sign (no two's complement).
pub fn dec2bin(x: f64) -> Result<String> {
    Ok(to_base(x, 2.0))
}

/// Go `engineering.Dec2Hex`. Dec2Hex converts a decimal number to hexadecimal.
///
/// Go signature: `func Dec2Hex(x float64) string`
///
/// Negative numbers get a `-` sign (no two's complement).
pub fn dec2hex(x: f64) -> Result<String> {
    Ok(to_base(x, 16.0))
}

/// Go `engineering.Dec2Oct`. Dec2Oct converts a decimal number to octal.
///
/// Go signature: `func Dec2Oct(x float64) string`
///
/// Negative numbers get a `-` sign (no two's complement).
pub fn dec2oct(x: f64) -> Result<String> {
    Ok(to_base(x, 8.0))
}

/// Go `engineering.Delta`. Delta returns 1 if x equals y, otherwise returns 0.
///
/// Go signature: `func Delta(x, y float64) int`
pub fn delta(x: f64, y: f64) -> Result<i64> {
    Ok(i64::from(x == y))
}

/// Go `engineering.Erf`. Erf returns the error function value for x.
///
/// Go signature: `func Erf(x float64) float64`
///
/// Go's `math.Erf`.
pub fn erf(x: f64) -> Result<f64> {
    Ok(crate::go::math::erf(x))
}

/// Go `engineering.ErfPercise`. ErfPercise returns the error function value for x.
///
/// Go signature: `func ErfPercise(x float64) float64`
///
/// The same as [`erf_precise`] (xlib keeps the misspelt name too).
pub fn erf_percise(x: f64) -> Result<f64> {
    erf_precise(x)
}

/// Go `engineering.Erfc`. Erfc returns the complementary error function value for x.
///
/// Go signature: `func Erfc(x float64) float64`
///
/// Go's `math.Erfc`.
pub fn erfc(x: f64) -> Result<f64> {
    Ok(crate::go::math::erfc(x))
}

/// Go `engineering.GetStep`. GetStep returns 1 if |x| is less than or equal to |y|, otherwise returns 0.
///
/// Go signature: `func GetStep(x float64, y float64) int`
pub fn get_step(x: f64, y: f64) -> Result<i64> {
    Ok(i64::from(x.abs() <= y.abs()))
}

/// Go `engineering.Hex2Dec`. Hex2Dec converts a hexadecimal number to decimal.
///
/// Go signature: `func Hex2Dec(x string) float64`
///
/// Go's `strconv.ParseInt(x, 16, 64)`: a sign is allowed, `0x` is not. A
/// syntax error gives 0 and an overflow the nearest `int64` limit.
pub fn hex2dec(x: &str) -> Result<f64> {
    #[allow(clippy::cast_precision_loss)] // Go's float64(int64)
    Ok(parse_int(x, 16).0 as f64)
}

/// Go `engineering.Oct2Bin`. Oct2Bin converts an octal number to its binary representation.
///
/// Go signature: `func Oct2Bin(x float64) string`
pub fn oct2bin(x: f64) -> Result<String> {
    dec2bin(via_float(oct2dec(x)?))
}

/// Go `engineering.Oct2Dec`. Oct2Dec converts a octal number to decimal.
///
/// Go signature: `func Oct2Dec(x float64) int64`
pub fn oct2dec(x: f64) -> Result<i64> {
    Ok(parse_int(&go_int(x).to_string(), 8).0)
}

/// Go `engineering.Oct2Hex`. Oct2Hex converts an octal number to its hexadecimal representation.
///
/// Go signature: `func Oct2Hex(x float64) string`
pub fn oct2hex(x: f64) -> Result<String> {
    dec2hex(via_float(oct2dec(x)?))
}

/// Go `engineering.ErfPrecise`. ErfPrecise returns the error function value for x, like Excel's ERF.PRECISE.
///
/// Go signature: `func ErfPrecise(x float64) float64`
///
/// Not more precise than [`erf`]: the Abramowitz–Stegun approximation
/// 7.1.26, good to about 1.5e-7.
pub fn erf_precise(x: f64) -> Result<f64> {
    const A1: f64 = 0.254829592;
    const A2: f64 = -0.284496736;
    const A3: f64 = 1.421413741;
    const A4: f64 = -1.453152027;
    const A5: f64 = 1.061405429;
    const P: f64 = 0.3275911;
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + P * x);
    let y = 1.0 - (((((A5 * t + A4) * t) + A3) * t + A2) * t + A1) * t * exp(-x * x);
    Ok(sign * y)
}

/// `calc.Base(int64(x), radix, 0)`, whose error xlib ignores (it can't
/// fail for radix 2, 8 or 16).
fn to_base(x: f64, radix: f64) -> String {
    base(go_int(x), radix, 0.0).unwrap_or_default()
}

/// Go's `float64(i)`, which the chained conversions pass through.
#[allow(clippy::cast_precision_loss)]
fn via_float(i: i64) -> f64 {
    i as f64
}
