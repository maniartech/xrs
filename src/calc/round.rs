//! Go `calc/round.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.MRound`. MRound function
///
/// Go signature: `func MRound(number, multiple float64) (float64, error)`
pub fn m_round(number: f64, multiple: f64) -> Result<f64> {
    Err(Error::not_ported("calc.MRound"))
}

/// Go `calc.Round`. Round function rounds a number to a specified number of digits.
///
/// Go signature: `func Round(value, roundTo float64) float64`
pub fn round(value: f64, round_to: f64) -> Result<f64> {
    Err(Error::not_ported("calc.Round"))
}
