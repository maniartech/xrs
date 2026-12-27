//! Go `finance/compute.go`, with the word tables from `finance/init.go`.

use crate::{Error, Result};

/// Go's `singles`: element 0 is empty, as 101 reads "one hundred one".
pub(super) const SINGLES: [&str; 20] = [
    "",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];

/// Go's `tys`.
const TYS: [&str; 9] = [
    "ten", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

/// Go's `digit`.
pub(super) const DIGIT: [&str; 10] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
];

/// Go's `powerInternational`.
pub(super) const POWER_INTERNATIONAL: [&str; 6] = [
    "",
    " thousand ",
    " million ",
    " billion ",
    " trillion ",
    " quadrillion ",
];

/// Go's `table[i]`: out of range, Go panics with this message.
pub(super) fn index<'a>(table: &[&'a str], i: i64) -> Result<&'a str> {
    usize::try_from(i)
        .ok()
        .and_then(|u| table.get(u))
        .copied()
        .ok_or_else(|| {
            Error::go_panic(&if i < 0 {
                format!("runtime error: index out of range [{i}]")
            } else {
                format!(
                    "runtime error: index out of range [{i}] with length {}",
                    table.len()
                )
            })
        })
}

/// Go's `toWordTens`: 1–99 in words ("" otherwise). With `multiplier`,
/// 1–9 read as tens ("fifty" for 5): how a one-digit cent part reads.
pub(super) fn to_word_tens(input: i64, multiplier: bool) -> Result<String> {
    let mut output = String::new();
    if input > 0 && input < 20 {
        output = index(&SINGLES, input)?.to_owned();
        if multiplier {
            output = index(&TYS, input - 1)?.to_owned();
        }
    } else if (20..100).contains(&input) {
        if input % 10 == 0 {
            output = index(&TYS, (input / 10) - 1)?.to_owned();
        } else {
            output = format!(
                "{} {}",
                index(&TYS, (input / 10) - 1)?,
                index(&SINGLES, input % 10)?
            );
        }
    }
    Ok(output)
}

/// Go's `toWordHundreds`: 0–999 in words. Go first sets "zero" for 0, but
/// its last branch always overwrites that, so 0 gives "".
pub(super) fn to_word_hundreds(input: i64) -> Result<String> {
    if input / 100 != 0 {
        if input % 100 != 0 {
            Ok(format!(
                "{} hundred {}",
                to_word_tens(input / 100, false)?,
                to_word_tens(input % 100, false)?
            ))
        } else {
            Ok(format!("{} hundred", to_word_tens(input / 100, false)?))
        }
    } else {
        to_word_tens(input % 100, false)
    }
}
