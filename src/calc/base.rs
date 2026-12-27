//! Go `calc/base.go`.

use crate::go::fmt::format_int;
use crate::go::int::go_int;
use crate::{Error, Result};

/// Go `calc.Base`. Base function returns the string representation of the provided number converted into a different base.
///
/// Go signature: `func Base(number int64, radix float64, minL float64) (string, error)`
///
/// Go pads with `fmt.Sprintf("%0*s", minL, value)`, which puts zeros before a
/// minus sign too: `base(-23, 2, 8)` is `"00-10111"`.
pub fn base(number: i64, radix: f64, min_l: f64) -> Result<String> {
    if !(2.0..37.0).contains(&radix) {
        return Err(Error::invalid_input());
    }
    // radix is in [2, 37), so int(radix) is a base from 2 to 36.
    let value = u32::try_from(go_int(radix))
        .ok()
        .and_then(|b| format_int(number, b))
        .ok_or_else(Error::invalid_input)?;
    if !(0.0..=255.0).contains(&min_l) {
        return Err(Error::invalid_input());
    }
    let width = usize::try_from(go_int(min_l)).unwrap_or(0);
    if width <= value.len() {
        return Ok(value);
    }
    // FormatInt's output is ASCII, so Go's width in runes is the width in bytes.
    Ok(format!("{value:0>width$}"))
}
