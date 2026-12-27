//! Go `calc/round.go`.

use crate::go::int::go_int;
use crate::go::math::{fmod, modf, pow10};
use crate::{Error, Result};

/// Go `calc.MRound`. MRound function
///
/// Go signature: `func MRound(number, multiple float64) (float64, error)`
///
/// xlib's formula for a non-multiple is `multiple * ((number + 1) / multiple)`,
/// which isn't Excel's; it is copied as is.
pub fn m_round(number: f64, multiple: f64) -> Result<f64> {
    if (number > 0.0 && multiple < 0.0) || (number < 0.0 && multiple > 0.0) {
        return Err(Error::invalid_input());
    }
    if multiple == 0.0 {
        return Ok(0.0);
    }
    if fmod(number, multiple) == 0.0 {
        return Ok(number);
    }
    Ok(multiple * ((number + 1.0) / multiple))
}

/// Go `calc.Round`. Round function rounds a number to a specified number of digits.
///
/// Go signature: `func Round(value, roundTo float64) float64`
///
/// Scales by Go's `math.Pow10(int(roundTo))`, rounds a fractional part of
/// 0.5 or more up (toward +Inf, also for negative numbers), and scales back.
pub fn round(value: f64, round_to: f64) -> Result<f64> {
    let pow = pow10(go_int(round_to));
    let digit = pow * value;
    let round = if modf(digit).1 >= 0.5 {
        digit.ceil()
    } else {
        digit.floor()
    };
    Ok(round / pow)
}
