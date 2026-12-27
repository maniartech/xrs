//! Go `calc/roman.go` (with the table from `calc/init.go`).

use crate::go::int::go_int;
use crate::{Error, Result};

/// Go `calc.Roman`. Roman function accept an Arabic numeral and convert it to the roman numeral as a string.
///
/// Go signature: `func Roman(input float64) (string, error)`
pub fn roman(input: f64) -> Result<String> {
    let mut number = go_int(input);
    if number <= 0 || number > 3999 {
        return Err(Error::invalid_input());
    }
    let mut roman = String::with_capacity(15);
    for (numeral, value) in NUMERALS {
        while number >= value {
            number -= value;
            roman.push_str(numeral);
        }
    }
    Ok(roman)
}

/// Go's `romanNumeral` and `roman2Decimal`, paired.
const NUMERALS: [(&str, i64); 13] = [
    ("M", 1000),
    ("CM", 900),
    ("D", 500),
    ("CD", 400),
    ("C", 100),
    ("XC", 90),
    ("L", 50),
    ("XL", 40),
    ("X", 10),
    ("IX", 9),
    ("V", 5),
    ("IV", 4),
    ("I", 1),
];
