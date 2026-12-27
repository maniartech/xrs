//! Go `information/n_na_type.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `information.ErrorType`. ErrorType maps core errors to Excel-like error codes where possible: 2 = divide by zero, 3 = value/type, 6 = numeric, 7 = N/A
///
/// Go signature: `func ErrorType(v any) float64`
pub fn error_type(v: &Value) -> Result<f64> {
    Err(Error::not_ported("information.ErrorType"))
}

/// Go `information.IsEven`. IsEven returns true if n is an even integer (0 is even).
///
/// Go signature: `func IsEven(n float64) bool`
pub fn is_even(n: f64) -> Result<bool> {
    Err(Error::not_ported("information.IsEven"))
}

/// Go `information.IsOdd`. IsOdd returns true if n is an odd integer.
///
/// Go signature: `func IsOdd(n float64) bool`
pub fn is_odd(n: f64) -> Result<bool> {
    Err(Error::not_ported("information.IsOdd"))
}

/// Go `information.N`. N converts supported primitive types to a number: - number: itself - bool: 1 for true, 0 for false - string and others: 0
///
/// Go signature: `func N(v any) float64`
pub fn n(v: &Value) -> Result<f64> {
    Err(Error::not_ported("information.N"))
}

/// Go `information.NA`. NA returns an error sentinel representing a missing/unknown value.
///
/// Go signature: `func NA() *core.Error`
pub fn na() -> Result<Option<Error>> {
    Err(Error::not_ported("information.NA"))
}

/// Go `information.Type`. Type returns a simplified type code similar to Excel TYPE: 1 = number, 2 = text, 4 = logical, 16 = error, 64 = array
///
/// Go signature: `func Type(v any) float64`
pub fn type_(v: &Value) -> Result<f64> {
    Err(Error::not_ported("information.Type"))
}
