//! Go `text/shorts.go`.
//!
//! xlib mixes three ways of counting: Go's byte offsets (`input[:n]`),
//! UTF-16 units (`Len`), and characters. Where a byte offset cuts a
//! character, the stray bytes become U+FFFD (Go's `utils.ToUTF16String`,
//! here [`lossy`]). These are copied as they are, quirks included.

use crate::go::int::{go_int, go_int32};
use crate::go::strings::{lossy, rune_string, to_lower, to_upper};
use crate::internal::utils::to_string;
use crate::{Error, Result, Value};

/// Go `text.Char`.
///
/// Go signature: `func Char(input float64) string`
///
/// Go's `rune(input)` converts the float straight to 32 bits: NaN, ±Inf and
/// anything outside the `int32` range become `MinInt32`, then U+FFFD.
pub fn char(input: f64) -> Result<String> {
    Ok(rune_string(go_int32(input)))
}

/// Go `text.Code`. Code returns the Unicode code point of the first character in a text string.
///
/// Go signature: `func Code(input string) float64`
pub fn code(input: &str) -> Result<f64> {
    Ok(input
        .chars()
        .next()
        .map_or(0.0, |c| f64::from(u32::from(c))))
}

/// Go `text.Dollar`.
///
/// Go signature: `func Dollar(input, decimals float64) string`
pub fn dollar(input: f64, decimals: f64) -> Result<String> {
    let rounded = crate::calc::round(input, decimals)?;
    Ok(format!("${}", to_string(&Value::Number(rounded))))
}

/// Go `text.Exact`.
///
/// Go signature: `func Exact(input, input2 string) bool`
pub fn exact(input: &str, input2: &str) -> Result<bool> {
    Ok(input == input2)
}

/// Go `text.Fixed`.
///
/// Go signature: `func Fixed(input, decimals float64) string`
///
/// Rounds with [`calc::round`](crate::calc::round) and prints the result as
/// Go's `%v`.
pub fn fixed(input: f64, decimals: f64) -> Result<String> {
    let rounded = crate::calc::round(input, decimals)?;
    Ok(to_string(&Value::Number(rounded)))
}

/// Go `text.Left`. Left returns the specified number of characters from the start of a text string.
///
/// Go signature: `func Left(input string, num float64) string`
///
/// `num` counts bytes.
pub fn left(input: &str, num: f64) -> Result<String> {
    let n = go_int(num);
    if n <= 0 {
        return Ok(String::new());
    }
    let bytes = input.as_bytes();
    match usize::try_from(n).ok().and_then(|n| bytes.get(..n)) {
        Some(head) if head.len() < bytes.len() => Ok(lossy(head)),
        _ => Ok(input.to_owned()),
    }
}

/// Go `text.Len`.
///
/// Go signature: `func Len(input string) float64`
///
/// In UTF-16 units, as Excel counts: an emoji is 2.
pub fn len(input: &str) -> Result<f64> {
    #[allow(clippy::cast_precision_loss)] // a string's length
    Ok(input.encode_utf16().count() as f64)
}

/// Go `text.Lower`.
///
/// Go signature: `func Lower(input string) string`
///
/// Go's `strings.ToLower`: the simple case mapping, character by character
/// (`İ` lowers to `i`, and `Σ` is always `σ`, never a final `ς`).
pub fn lower(input: &str) -> Result<String> {
    Ok(to_lower(input))
}

/// Go `text.Mid`.
///
/// Go signature: `func Mid(input string, start, num_chars float64) (string, error)`
///
/// `start` is a byte offset from 0 and `num_chars` a byte count, though the
/// end is compared with the UTF-16 length too.
pub fn mid(input: &str, start: f64, num_chars: f64) -> Result<String> {
    #[allow(clippy::cast_precision_loss)] // a string's length
    let (length, bytes_len) = (len_utf16(input), input.len() as f64);
    if !(start >= 0.0 && num_chars >= 0.0) {
        return Err(Error::invalid_input());
    }
    if start >= bytes_len {
        return Ok(String::new());
    }
    let bytes = input.as_bytes();
    let from = usize::try_from(go_int(start)).unwrap_or(0);
    let end = start + num_chars;
    let piece = if end > length || end > bytes_len {
        bytes.get(from..)
    } else {
        let to = usize::try_from(go_int(end)).unwrap_or(0);
        bytes.get(from..to)
    };
    Ok(piece.map(lossy).unwrap_or_default())
}

/// Go `text.Proper`. // TODO: Make the Proper func lower other character other than the first
///
/// Go signature: `func Proper(input string) string`
///
/// Each space-separated word gets its first *byte* upper-cased and the rest
/// lower-cased. A word that starts with a non-ASCII letter loses it: its
/// bytes, split apart, become U+FFFDs (`élan` is `��lan`).
pub fn proper(input: &str) -> Result<String> {
    let words: Vec<String> = input
        .split(' ')
        .map(|word| match word.as_bytes().split_first() {
            Some((first, rest)) => {
                to_upper(&lossy(std::slice::from_ref(first))) + &to_lower(&lossy(rest))
            }
            None => String::new(),
        })
        .collect();
    Ok(words.join(" "))
}

/// Go `text.Replace`.
///
/// Go signature: `func Replace(input string, start, end float64, new string) string`
///
/// `start` (from 1) and `end` (a count) are in UTF-16 units. Splitting a
/// surrogate pair leaves U+FFFD for each half.
pub fn replace(input: &str, start: f64, end: f64, new: &str) -> Result<String> {
    if !(start >= 1.0 && end >= 0.0) {
        return Ok(input.to_owned());
    }
    let units: Vec<u16> = input.encode_utf16().collect();
    #[allow(clippy::cast_precision_loss)] // a string's length
    let n = units.len() as f64;
    let from = if start - 1.0 < n {
        usize::try_from(go_int(start) - 1).unwrap_or(0)
    } else {
        units.len()
    };
    #[allow(clippy::cast_precision_loss)] // an index into the string
    let to = if from as f64 + end < n {
        from + usize::try_from(go_int(end)).unwrap_or(0)
    } else {
        units.len()
    };
    let head = String::from_utf16_lossy(units.get(..from).unwrap_or_default());
    let tail = String::from_utf16_lossy(units.get(to..).unwrap_or_default());
    Ok(head + new + &tail)
}

/// Go `text.Rept`.
///
/// Go signature: `func Rept(input string, mul float64) string`
///
/// Empty when `mul` is below 1 or the result would pass 32,767 UTF-16 units
/// (Excel's cell limit). An empty `input` with `mul` of 2^63 or more (or +Inf)
/// panics in Go (`int(mul)` is negative), returned as
/// [`ErrorCode::Panic`](crate::ErrorCode::Panic).
pub fn rept(input: &str, mul: f64) -> Result<String> {
    // Go's `!(mul >= 1)`: NaN counts as below 1.
    if mul.is_nan() || mul < 1.0 || len_utf16(input) * mul.trunc() > 32_767.0 {
        return Ok(String::new());
    }
    let count = usize::try_from(go_int(mul))
        .map_err(|_| Error::go_panic("strings: negative Repeat count"))?;
    Ok(input.repeat(count))
}

/// Go `text.Right`.
///
/// Go signature: `func Right(input string, num float64) string`
///
/// The start is the UTF-16 length minus `num`, used as a byte offset. When
/// that is negative (`right("👍", 3)`: 2 units, 4 bytes), Go panics, returned
/// as [`ErrorCode::Panic`](crate::ErrorCode::Panic) with Go's message.
pub fn right(input: &str, num: f64) -> Result<String> {
    // Go's `!(num > 0)`: NaN counts too.
    if num.is_nan() || num <= 0.0 {
        return Ok(String::new());
    }
    let bytes = input.as_bytes();
    #[allow(clippy::cast_precision_loss)] // a string's length
    if num >= bytes.len() as f64 {
        return Ok(input.to_owned());
    }
    let start = go_int(len_utf16(input)) - go_int(num);
    let tail = usize::try_from(start)
        .ok()
        .and_then(|s| bytes.get(s..))
        .ok_or_else(|| {
            Error::go_panic(&format!(
                "runtime error: slice bounds out of range [{start}:]"
            ))
        })?;
    Ok(lossy(tail))
}

/// Go `text.Search`.
///
/// Go signature: `func Search(find, within string, sPos float64) float64`
///
/// `s_pos` is a byte offset, and the result a byte position in the
/// (repaired) rest of the string, plus `1 + s_pos`; -1 when not found.
pub fn search(find: &str, within: &str, s_pos: f64) -> Result<f64> {
    #[allow(clippy::cast_precision_loss)] // a string's length
    if !(s_pos >= 0.0 && s_pos <= within.len() as f64) {
        return Ok(-1.0);
    }
    let from = usize::try_from(go_int(s_pos)).unwrap_or(0);
    let rest = lossy(within.as_bytes().get(from..).unwrap_or_default());
    #[allow(clippy::cast_precision_loss)] // a byte position
    Ok(rest.find(find).map_or(-1.0, |pos| pos as f64 + 1.0 + s_pos))
}

/// Go `text.Substitute`.
///
/// Go signature: `func Substitute(input, old, new string) string`
///
/// Go's `strings.ReplaceAll`. An empty `old` matches before and after every
/// character, as Rust's `str::replace` does too.
pub fn substitute(input: &str, old: &str, new: &str) -> Result<String> {
    Ok(input.replace(old, new))
}

/// Go `text.Upper`.
///
/// Go signature: `func Upper(input string) string`
///
/// Go's `strings.ToUpper`: the simple case mapping, character by character
/// (`ß` stays `ß`; `ᾳ` becomes `ᾼ`).
pub fn upper(input: &str) -> Result<String> {
    Ok(to_upper(input))
}

/// [`len`]'s count as an `f64`.
fn len_utf16(s: &str) -> f64 {
    #[allow(clippy::cast_precision_loss)] // a string's length
    let n = s.encode_utf16().count() as f64;
    n
}
