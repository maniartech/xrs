//! Go `finance/to_inr.go`.

// Go's float64(paise): Atoi's int.
#![allow(clippy::cast_precision_loss)]

use super::compute::{SINGLES, index, to_word_hundreds, to_word_tens};
use super::to_int::convert_to_int;
use crate::calc::{number_of_digits, round};
use crate::go::int::go_int;
use crate::go::math::pow10;
use crate::{Error, Result};

/// Go `finance.Num2WordInd`. Num2WordInd convert the number string into indian numbering word format.
///
/// Go signature: `func Num2WordInd(input string) (string, error)`
///
/// Indian grouping (thousand, lakh, crore, arab, kharab); past that, Go's
/// `power[6]` panics.
pub fn num2word_ind(input: &str) -> Result<String> {
    let power = ["", "thousand", "lakh", "crore", "arab", "kharab"];
    let (number, mut paise) = convert_to_int(input)?;
    let digits = number_of_digits(paise as f64)?;
    let multiplier = digits == 1.0;
    let mut paise_v = String::new();
    if paise != 0 {
        if paise > 100 {
            let rounded_val = round(paise as f64, -(digits - 2.0))?;
            paise = go_int(rounded_val / pow10(go_int(digits) - 2));
        }
        if paise == 100 {
            return Err(Error::invalid_input());
        }
        paise_v = to_word_tens(paise, multiplier)?;
    }
    let word = if number == 0 {
        "zero".to_owned()
    } else if number > 0 && number < 20 {
        index(&SINGLES, number)?.to_owned()
    } else {
        let mut word = String::new();
        let mut temp = number;
        let mut power_counter = 0;
        while temp != 0 {
            if power_counter == 0 {
                word = to_word_hundreds(temp % 1000)?;
                power_counter += 1;
                temp /= 1000;
            }
            let mod1 = temp % 100;
            if mod1 == 0 {
                power_counter += 1;
                temp /= 100;
                continue;
            }
            let part = to_word_tens(mod1, false)?;
            word = part + " " + index(&power, power_counter)? + " " + &word;
            power_counter += 1;
            temp /= 100;
        }
        word
    };
    if paise == 0 {
        return Ok(word);
    }
    Ok(word + " and " + &paise_v + " paise")
}
