//! Go `finance/xirr.go`.

use super::solver_helpers::newton_solve;
use crate::datetime::days_t;
use crate::go::math::pow;
use crate::go::time::Time;
use crate::{Error, Result};

/// Go `finance.Xirr`. Xirr returns the internal rate of return for irregular cash flows.
///
/// Go signature: `func Xirr(values []float64, dates []time.Time, guess float64) (float64, error)`
///
/// Dates must be in order (equal is fine); years are actual days over 365
/// from the first date.
pub fn xirr(values: &[f64], dates: &[i64], guess: f64) -> Result<f64> {
    if values.is_empty() || values.len() != dates.len() || values.len() < 2 {
        return Err(Error::invalid_input());
    }
    let dates: Vec<Time> = dates.iter().map(|&d| Time::from_ms(d)).collect();
    let mut has_positive = false;
    let mut has_negative = false;
    let mut previous: Option<Time> = None;
    for (&value, &date) in values.iter().zip(&dates) {
        if date.is_zero() {
            return Err(Error::invalid_input());
        }
        if previous.is_some_and(|p| date.before(p)) {
            return Err(Error::invalid_input());
        }
        previous = Some(date);
        if value > 0.0 {
            has_positive = true;
        } else if value < 0.0 {
            has_negative = true;
        }
    }
    if !has_positive || !has_negative {
        return Err(Error::divide_by_zero());
    }
    let Some(&base) = dates.first() else {
        return Err(Error::invalid_input());
    };
    newton_solve(guess, |rate| {
        let mut fx = 0.0;
        let mut dfx = 0.0;
        for (&value, &date) in values.iter().zip(&dates) {
            let years = days_t(date, base) / 365.0;
            let pow_y = pow(1.0 + rate, years);
            fx += value / pow_y;
            if years != 0.0 {
                dfx += -(years * value) / (pow_y * (1.0 + rate));
            }
        }
        Ok((fx, dfx))
    })
}
