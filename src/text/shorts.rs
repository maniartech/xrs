//! Go `text/shorts.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `text.Char`.
///
/// Go signature: `func Char(input float64) string`
pub fn char(input: f64) -> Result<String> {
    Err(Error::not_ported("text.Char"))
}

/// Go `text.Code`. Code returns the Unicode code point of the first character in a text string.
///
/// Go signature: `func Code(input string) float64`
pub fn code(input: &str) -> Result<f64> {
    Err(Error::not_ported("text.Code"))
}

/// Go `text.Dollar`.
///
/// Go signature: `func Dollar(input, decimals float64) string`
pub fn dollar(input: f64, decimals: f64) -> Result<String> {
    Err(Error::not_ported("text.Dollar"))
}

/// Go `text.Exact`.
///
/// Go signature: `func Exact(input, input2 string) bool`
pub fn exact(input: &str, input2: &str) -> Result<bool> {
    Err(Error::not_ported("text.Exact"))
}

/// Go `text.Fixed`.
///
/// Go signature: `func Fixed(input, decimals float64) string`
pub fn fixed(input: f64, decimals: f64) -> Result<String> {
    Err(Error::not_ported("text.Fixed"))
}

/// Go `text.Left`. Left returns the specified number of characters from the start of a text string.
///
/// Go signature: `func Left(input string, num float64) string`
pub fn left(input: &str, num: f64) -> Result<String> {
    Err(Error::not_ported("text.Left"))
}

/// Go `text.Len`.
///
/// Go signature: `func Len(input string) float64`
pub fn len(input: &str) -> Result<f64> {
    Err(Error::not_ported("text.Len"))
}

/// Go `text.Lower`.
///
/// Go signature: `func Lower(input string) string`
pub fn lower(input: &str) -> Result<String> {
    Err(Error::not_ported("text.Lower"))
}

/// Go `text.Mid`.
///
/// Go signature: `func Mid(input string, start, num_chars float64) (string, error)`
pub fn mid(input: &str, start: f64, num_chars: f64) -> Result<String> {
    Err(Error::not_ported("text.Mid"))
}

/// Go `text.Proper`. // TODO: Make the Proper func lower other character other than the first
///
/// Go signature: `func Proper(input string) string`
pub fn proper(input: &str) -> Result<String> {
    Err(Error::not_ported("text.Proper"))
}

/// Go `text.Replace`.
///
/// Go signature: `func Replace(input string, start, end float64, new string) string`
pub fn replace(input: &str, start: f64, end: f64, new: &str) -> Result<String> {
    Err(Error::not_ported("text.Replace"))
}

/// Go `text.Rept`.
///
/// Go signature: `func Rept(input string, mul float64) string`
pub fn rept(input: &str, mul: f64) -> Result<String> {
    Err(Error::not_ported("text.Rept"))
}

/// Go `text.Right`.
///
/// Go signature: `func Right(input string, num float64) string`
pub fn right(input: &str, num: f64) -> Result<String> {
    Err(Error::not_ported("text.Right"))
}

/// Go `text.Search`.
///
/// Go signature: `func Search(find, within string, sPos float64) float64`
pub fn search(find: &str, within: &str, s_pos: f64) -> Result<f64> {
    Err(Error::not_ported("text.Search"))
}

/// Go `text.Substitute`.
///
/// Go signature: `func Substitute(input, old, new string) string`
pub fn substitute(input: &str, old: &str, new: &str) -> Result<String> {
    Err(Error::not_ported("text.Substitute"))
}

/// Go `text.Upper`.
///
/// Go signature: `func Upper(input string) string`
pub fn upper(input: &str) -> Result<String> {
    Err(Error::not_ported("text.Upper"))
}
