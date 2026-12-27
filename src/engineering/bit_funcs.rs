//! Go `engineering/bit_funcs.go`.
//!
//! Operands go through Go's `int64(x)`, so fractions truncate and NaN or
//! ±Inf (`MinInt64`) are out of range.

use crate::go::int::go_int;
use crate::{Error, Result};

/// Go `engineering.BitAnd`. BitAnd returns bitwise AND ( & ) operation between two operands.
///
/// Go signature: `func BitAnd(num1, num2 float64) (float64, error)`
pub fn bit_and(num1: f64, num2: f64) -> Result<f64> {
    let (a, b) = operands(num1, num2)?;
    #[allow(clippy::cast_precision_loss)] // below 2^48
    Ok((a & b) as f64)
}

/// Go `engineering.BitLShift`. BitLShift returns number with its bits shifted to left by a specified amount.
///
/// Go signature: `func BitLShift(num1, shift float64) (float64, error)`
///
/// A negative `shift` shifts right. Bits shifted past bit 63 are lost, as
/// in Go, so the result can be negative.
pub fn bit_l_shift(num1: f64, shift: f64) -> Result<f64> {
    if !shift_in_range(shift) {
        return Err(Error::invalid_input());
    }
    if shift < 0.0 {
        return bit_r_shift(num1, -shift);
    }
    let (n, s) = (go_int(num1), go_int(shift));
    if !(0..LIMIT).contains(&n) || s >= SHIFT_LIMIT {
        return Err(Error::invalid_input());
    }
    // 0 <= s < 53 here.
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    Ok(n.wrapping_shl(s as u32) as f64)
}

/// Go `engineering.BitOr`. BitOr returns bitwise OR ( | ) operation between two operands.
///
/// Go signature: `func BitOr(num1, num2 float64) (float64, error)`
pub fn bit_or(num1: f64, num2: f64) -> Result<f64> {
    let (a, b) = operands(num1, num2)?;
    #[allow(clippy::cast_precision_loss)] // below 2^48
    Ok((a | b) as f64)
}

/// Go `engineering.BitRShift`. BitXOR returns bitwise Exclusive OR ( ^ ) operation between two operands.
///
/// Go signature: `func BitRShift(num1, shift float64) (float64, error)`
///
/// A negative `shift` shifts left.
pub fn bit_r_shift(num1: f64, shift: f64) -> Result<f64> {
    if !shift_in_range(shift) {
        return Err(Error::invalid_input());
    }
    if shift < 0.0 {
        return bit_l_shift(num1, -shift);
    }
    let (n, s) = (go_int(num1), go_int(shift));
    if !(0..LIMIT).contains(&n) || !(0..SHIFT_LIMIT).contains(&s) {
        return Err(Error::invalid_input());
    }
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    Ok((n >> s as u32) as f64)
}

/// Go `engineering.BitXOR`. BitXOR returns bitwise Exclusive OR ( ^ ) operation between two operands.
///
/// Go signature: `func BitXOR(num1, num2 float64) (float64, error)`
pub fn bit_xor(num1: f64, num2: f64) -> Result<f64> {
    let (a, b) = operands(num1, num2)?;
    #[allow(clippy::cast_precision_loss)] // below 2^48
    Ok((a ^ b) as f64)
}

/// Operands must be below 2^48 (Excel's limit).
const LIMIT: i64 = 1 << 48;
/// Shifts must be below 53.
const SHIFT_LIMIT: i64 = 53;

fn operands(num1: f64, num2: f64) -> Result<(i64, i64)> {
    let (a, b) = (go_int(num1), go_int(num2));
    if (0..LIMIT).contains(&a) && (0..LIMIT).contains(&b) {
        Ok((a, b))
    } else {
        Err(Error::invalid_input())
    }
}

/// Go's `math.Abs(shift) < 53`: false for NaN.
fn shift_in_range(shift: f64) -> bool {
    #[allow(clippy::cast_precision_loss)]
    let limit = SHIFT_LIMIT as f64;
    shift.abs() < limit
}
