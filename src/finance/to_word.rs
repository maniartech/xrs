//! Go `finance/to_word.go`.

// Go's float64(cent): Atoi's int.
#![allow(clippy::cast_precision_loss)]

use super::compute::{POWER_INTERNATIONAL, index, to_word_hundreds, to_word_tens};
use super::to_int::convert_to_int;
use crate::calc::{number_of_digits, round};
use crate::go::int::go_int;
use crate::go::math::pow10;
use crate::{Error, Result};

/// Go `finance.Num2Word`. Num2Word convert the number string into international numbering word format.
///
/// Go signature: `func Num2Word(input string) (string, error)`
///
/// The cent part is Atoi's integer, so "1.05" has 5 cents, read as "fifty";
/// more than two digits round to two. Past 999 quadrillion, Go's
/// `powerInternational[6]` panics.
pub fn num2word(input: &str) -> Result<String> {
    let (number, mut cent) = convert_to_int(input)?;
    let digits = number_of_digits(cent as f64)?;
    let multiplier = digits == 1.0;
    let mut cent_v = String::new();
    if cent != 0 {
        if cent > 100 {
            let rounded_val = round(cent as f64, -(digits - 2.0))?;
            cent = go_int(rounded_val / pow10(go_int(digits) - 2));
        }
        if cent == 100 {
            return Err(Error::invalid_input());
        }
        cent_v = to_word_tens(cent, multiplier)?;
    }
    let word = if number == 0 {
        "zero".to_owned()
    } else if number > 0 && number < 20 {
        to_word_tens(number, false)?
    } else {
        let mut word = String::new();
        let mut temp = number;
        let mut power_counter = 0;
        while temp != 0 {
            let m = temp % 1000;
            let part = to_word_hundreds(m)?;
            if m != 0 {
                word = part + index(&POWER_INTERNATIONAL, power_counter)? + &word;
            } else {
                word = part + &word;
            }
            temp /= 1000;
            power_counter += 1;
        }
        word
    };
    if cent == 0 {
        return Ok(word);
    }
    Ok(word + " and " + &cent_v + " cent")
}
