//! Go `calc/combin.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.Combin`. Combin returns C(n, k) using an allocation-free multiplicative formula with symmetry.
///
/// Go signature: `func Combin(num, choose float64) (float64, error)`
pub fn combin(num: f64, choose: f64) -> Result<f64> {
    Err(Error::not_ported("calc.Combin"))
}

/// Go `calc.CombinA`. CombinA returns combinations with repetition: C(n+m-1, m) for choosing m from n with replacement.
///
/// Go signature: `func CombinA(num, choose float64) (float64, error)`
pub fn combin_a(num: f64, choose: f64) -> Result<f64> {
    Err(Error::not_ported("calc.CombinA"))
}
