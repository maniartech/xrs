//! Go `calc/factorial.go`.

use crate::go::int::go_int;
use crate::{Error, Result};

/// Go `calc.Fact`. Fact returns n! with O(1) lookup using a precomputed table for 0&lt;=n&lt;=170.
///
/// Go signature: `func Fact(input float64) (float64, error)`
pub fn fact(input: f64) -> Result<f64> {
    let num = go_int(input);
    if num < 0 || input > 170.0 {
        return Err(Error::invalid_input());
    }
    // 0 <= num <= 170 here, so the lookup always succeeds.
    usize::try_from(num)
        .ok()
        .and_then(|i| FACTORIALS.get(i).copied())
        .ok_or_else(Error::invalid_input)
}

/// Go `calc.FactDouble`. FactDouble function calculates the double factorial of the number.
///
/// Go signature: `func FactDouble(input float64) (float64, error)`
///
/// Go loops `n/2` times; once the product is +Inf it can't change, so xrs
/// stops there (the answer, an error, is the same).
pub fn fact_double(input: f64) -> Result<f64> {
    let num = go_int(input);
    if num < 0 {
        return Err(Error::invalid_input());
    }
    if num == 0 || num == 1 {
        return Ok(1.0);
    }
    let mut res = 1.0;
    let mut i = num;
    while i > 0 {
        #[allow(clippy::cast_precision_loss)] // Go's float64(int)
        let f = i as f64;
        res *= f;
        if res.is_infinite() {
            break;
        }
        i -= 2;
    }
    if res > f64::MAX {
        return Err(Error::invalid_input());
    }
    Ok(res)
}

/// 0! to 170!, each the previous times `i` in `f64`, as Go's `factTable`
/// builds them (170! is the largest below `f64::MAX`).
#[allow(clippy::indexing_slicing)] // const code: i stays in 1..=170
const FACTORIALS: [f64; 171] = {
    let mut t = [0.0; 171];
    t[0] = 1.0;
    let mut i = 1;
    while i <= 170 {
        #[allow(clippy::cast_precision_loss)] // i <= 170
        let f = i as f64;
        t[i] = t[i - 1] * f;
        i += 1;
    }
    t
};
