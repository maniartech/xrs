//! Go `finance/mirr.go`.

// Go's float64(len(value)).
#![allow(clippy::cast_precision_loss)]

use super::pv::npv;
use crate::go::math::pow;
use crate::{Error, Result};

/// Go `finance.Mirr`.
///
/// Go signature: `func Mirr(financeRate, reinvestRate float64, value []float64) (float64, error)`
///
/// NaN values count as negative (Go's `xV >= 0` is false for them).
pub fn mirr(finance_rate: f64, reinvest_rate: f64, value: &[f64]) -> Result<f64> {
    let mut positive = Vec::new();
    let mut negative = Vec::new();
    let len = value.len() as f64;
    for &x in value {
        if x >= 0.0 {
            positive.push(x);
        } else {
            negative.push(x);
        }
    }
    if positive.is_empty() || negative.is_empty() {
        return Err(Error::divide_by_zero());
    }
    let n = -npv(reinvest_rate, &positive)? * pow(1.0 + reinvest_rate, len - 1.0);
    let d = npv(finance_rate, &negative)? * (1.0 + finance_rate);
    Ok(pow(n / d, 1.0 / (len - 1.0)) - 1.0)
}
