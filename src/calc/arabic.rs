//! Go `calc/arabic.go`.

use crate::{Error, Result};

/// Go `calc.Arabic`. Arabic converts Roman numerals to Arabic numerals.
///
/// Go signature: `func Arabic(roman string) (float64, error)`
///
/// Go upper-cases the text with `strings.ToUpper`, then reads it byte by byte
/// and fails on anything but `IVXLCDM`. The only non-ASCII character that
/// Go's simple case mapping turns into one of those letters is `ı` (U+0131,
/// dotless i), so the check is per character. (Rust's `to_uppercase` uses full
/// case mapping, where `ﬁ` becomes `FI`; it isn't needed here.)
pub fn arabic(roman: &str) -> Result<f64> {
    let mut upper = Vec::with_capacity(roman.len());
    for ch in roman.chars() {
        let u = if ch == '\u{131}' {
            'I'
        } else {
            ch.to_ascii_uppercase()
        };
        match u {
            'I' | 'V' | 'X' | 'L' | 'C' | 'D' | 'M' => upper.push(u),
            _ => return Err(Error::invalid_input()),
        }
    }
    let mut result = 0.0;
    for (i, &c) in upper.iter().enumerate() {
        let next = upper.get(i + 1).copied();
        // Go writes `result -= 1`; x - 1 and x + -1 are the same IEEE operation.
        result += match c {
            'I' if matches!(next, Some('V' | 'X')) => -1.0,
            'I' => 1.0,
            'V' => 5.0,
            'X' if matches!(next, Some('L' | 'C')) => -10.0,
            'X' => 10.0,
            'L' => 50.0,
            'C' if matches!(next, Some('D' | 'M')) => -100.0,
            'C' => 100.0,
            'D' => 500.0,
            _ => 1000.0,
        };
    }
    Ok(result)
}
