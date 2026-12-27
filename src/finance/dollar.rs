//! Go `finance/dollar.go`.

use crate::calc::{number_of_digits, round};
use crate::{Error, Result};

/// Go `finance.Dollarde`.
///
/// Go signature: `func Dollarde(dollar, fraction float64) (float64, error)`
///
/// xlib reads the fraction as cents: `floor(dollar) + round(100 * frac) /
/// floor(fraction)`.
pub fn dollarde(dollar: f64, fraction: f64) -> Result<f64> {
    let fraction = fraction.floor();
    if fraction <= 0.0 {
        return Err(Error::invalid_input());
    }
    let int_part = dollar.floor();
    let frac_part = dollar - int_part;
    let numerator = (frac_part * 100.0).round();
    Ok(int_part + numerator / fraction)
}

/// Go `finance.Dollarfr`.
///
/// Go signature: `func Dollarfr(dollar, fraction float64) (float64, error)`
pub fn dollarfr(dollar: f64, fraction: f64) -> Result<f64> {
    let fraction = fraction.floor();
    if dollar < 0.0 {
        return Err(Error::invalid_input());
    }
    if dollar == 0.0 {
        return Err(Error::divide_by_zero());
    }
    let digits = number_of_digits(dollar)?;
    let mut decimal = round(dollar - dollar.floor(), 15.0 - digits)?;
    decimal *= fraction;
    Ok(dollar.floor() + (0.01 * decimal))
}
