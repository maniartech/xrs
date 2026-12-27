//! Go `finance/digit_to_word.go`.

use super::compute::{DIGIT, index};
use crate::go::fmt::float_f_shortest;
use crate::{Error, Result};

/// Go `finance.Digit2Word`. Digit2Word convert the indiviual digits to their word form.
///
/// Go signature: `func Digit2Word(input float64) (string, error)`
///
/// Reads Go's shortest `'f'` formatting digit by digit, stopping two digits
/// after the point.
pub fn digit2word(input: f64) -> Result<String> {
    if input.is_nan() || input.is_infinite() {
        return Err(Error::invalid_input());
    }
    let value = float_f_shortest(input);
    let mut word = String::new();
    let mut point = false;
    let mut counter = 0;
    for v in value.chars() {
        if v == '-' {
            word.push_str("minus ");
        } else if v == '.' {
            point = true;
            word.push_str("point ");
        } else {
            word.push_str(index(&DIGIT, i64::from(u32::from(v)) - 48)?);
            word.push(' ');
            if point {
                counter += 1;
            }
        }
        if counter == 2 && point {
            break;
        }
    }
    // Go's final[:len(final)-1]: the last space.
    word.pop();
    Ok(word)
}
