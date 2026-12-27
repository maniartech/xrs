//! Go `text/text.go`.

use crate::go::fmt::{float_f, float_f_shortest};
use crate::{Error, ErrorCode, Result};

/// Go `text.Text`. Text converts a number to text in a specified format.
///
/// Go signature: `func Text(value float64, formatCode string) (string, error)`
///
/// Supports `General`/`""`/`@` (shortest decimal, never an exponent), codes
/// with `%` (percent), with `,` (thousands separators), and codes starting
/// with `0` (fixed decimals); anything else is `invalid-input`. The decimals
/// come from where the first `.` is, in bytes, as xlib computes them.
pub fn text(value: f64, format_code: &str) -> Result<String> {
    let format_code = format_code.trim();
    if format_code.is_empty() || format_code == "General" || format_code == "@" {
        return Ok(float_f_shortest(value));
    }
    if let Some(percent) = format_code.find('%') {
        // decimals: the characters between the first '.' and the first '%'.
        let decimals = format_code
            .find('.')
            .filter(|&dot| percent > dot)
            .map_or(0, |dot| percent - dot - 1);
        return Ok(float_f(value * 100.0, decimals) + "%");
    }
    if format_code.contains(',') {
        // decimals: the run of '0's right after the first '.'.
        let decimals = format_code
            .find('.')
            .and_then(|dot| format_code.get(dot + 1..))
            .map_or(0, |rest| rest.bytes().take_while(|&b| b == b'0').count());
        return Ok(add_thousands_separators(&float_f(value, decimals)));
    }
    if format_code.starts_with('0') {
        let decimals = format_code
            .find('.')
            .map_or(0, |dot| format_code.len() - dot - 1);
        return Ok(float_f(value, decimals));
    }
    Err(Error::new(
        ErrorCode::InvalidInput,
        &format!("unsupported format code: {format_code}"),
    ))
}

/// Go's `addThousandsSeparators`: a comma before every third character from
/// the right of the part before the first `.`, after an optional `-`. The
/// input is `%.Nf` output, so ASCII; `NaN` and `+Inf` go through the same
/// logic (`+Inf` becomes `+,Inf`).
fn add_thousands_separators(s: &str) -> String {
    let mut parts = s.split('.');
    let int_part = parts.next().unwrap_or_default();
    let (negative, digits) = match int_part.strip_prefix('-') {
        Some(d) => (true, d),
        None => (false, int_part),
    };
    let mut out = String::with_capacity(s.len() + s.len() / 3 + 1);
    if negative {
        out.push('-');
    }
    let n = digits.len();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (n - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(frac) = parts.next() {
        out.push('.');
        out.push_str(frac);
    }
    out
}
