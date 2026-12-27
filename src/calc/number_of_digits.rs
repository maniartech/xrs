//! Go `calc/number_of_digits.go`.

use crate::Result;
use crate::go::fmt::float_f_shortest;
use crate::go::int::go_int;

/// Go `calc.NumberOfDecimalDigits`. NumberOfDecimalDigits returns the number of decimal digits in a number.
///
/// Go signature: `func NumberOfDecimalDigits(input float64) float64`
///
/// Counts the bytes after the `.` in Go's `strconv.FormatFloat(input, 'f',
/// -1, 64)`: 0 for whole numbers, NaN and ±Inf.
pub fn number_of_decimal_digits(input: f64) -> Result<f64> {
    let s = float_f_shortest(input);
    #[allow(clippy::cast_precision_loss)] // a short length
    Ok(s.find('.').map_or(0.0, |i| (s.len() - i - 1) as f64))
}

/// Go `calc.NumberOfDigits`.
///
/// Go signature: `func NumberOfDigits(Number float64) float64`
///
/// The digits of Go's `int(number)`: 0 for 0, 19 for NaN and ±Inf (which
/// become `MinInt64`).
pub fn number_of_digits(number: f64) -> Result<f64> {
    let mut number = go_int(number);
    let mut count = 0_u32;
    while number != 0 {
        number /= 10;
        count += 1;
    }
    Ok(f64::from(count))
}
