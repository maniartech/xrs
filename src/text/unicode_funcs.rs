//! Go `text/unicode_funcs.go`.

use crate::go::fmt::{float_g, value_v};
use crate::go::int::go_int;
use crate::go::strings::rune_string;
use crate::{Result, Value};

/// Go `text.T`. T converts a value to a text string.
///
/// Go signature: `func T(value interface{}) string`
///
/// A float prints as `%g`, an int as `%d`, a bool as `TRUE`/`FALSE`, nil as
/// `""`, and anything else as `%v`.
pub fn t(value: &Value) -> Result<String> {
    Ok(match value {
        Value::Null => String::new(),
        Value::Str(s) => s.clone(),
        Value::Bool(true) => "TRUE".to_owned(),
        Value::Bool(false) => "FALSE".to_owned(),
        Value::Number(f) => float_g(*f),
        Value::Int(i) => i.to_string(),
        other => value_v(other),
    })
}

/// Go `text.Unichar`. Unichar returns a character from a Unicode code point number.
///
/// Go signature: `func Unichar(code float64) string`
///
/// `code` goes through Go's `int64` (NaN and ±Inf become `MinInt64`), then
/// `rune` keeps the low 32 bits; anything that isn't a valid character is
/// U+FFFD.
pub fn unichar(code: f64) -> Result<String> {
    #[allow(clippy::cast_possible_truncation)] // Go's rune(int64): the low 32 bits
    Ok(rune_string(go_int(code) as i32))
}

/// Go `text.Unicode`. Unicode returns the Unicode code point of the first character in a text string.
///
/// Go signature: `func Unicode(text string) float64`
pub fn unicode(text: &str) -> Result<f64> {
    Ok(text.chars().next().map_or(0.0, |c| f64::from(u32::from(c))))
}
