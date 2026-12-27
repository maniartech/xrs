//! Go `finance/db.go`.

use crate::calc::round;
use crate::go::math::pow;
use crate::{Error, Result};

/// Go `finance.DB`. DB returns the depreciation of an asset with a fixed declining balance method for a specified amount of time.
///
/// Go signature: `func DB(cost, salvage, life, period, month float64) (float64, error)`
pub fn db(cost: f64, salvage: f64, life: f64, period: f64, month: f64) -> Result<f64> {
    if month < 1.0 || month > 12.0 {
        return Err(Error::invalid_input());
    }
    if cost < 0.0 || salvage < 0.0 || life < 0.0 || period < 0.0 {
        return Err(Error::invalid_input());
    }
    if period > life {
        return Err(Error::invalid_input());
    }
    if salvage >= cost {
        return Err(Error::invalid_input());
    }
    let rate = round(1.0 - pow(salvage / cost, 1.0 / life), 3.0)?;
    let initial = cost * rate * (month / 12.0);
    let mut total = initial;
    let mut current = 0.0;
    let ceiling = if period == life { life - 1.0 } else { period };
    let mut i = 2.0;
    while i <= ceiling {
        current = (cost - total) * rate;
        total += current;
        i += 1.0;
    }
    Ok(if period == 1.0 {
        initial
    } else if period == life {
        (cost - total) * rate
    } else {
        current
    })
}

/// Go `finance.DDB`. DDB returns the depreciation of an asset with a double declining balance method or other factor specified for a specified time period.
///
/// Go signature: `func DDB(cost, salvage, life, period, factor float64) (float64, error)`
pub fn ddb(cost: f64, salvage: f64, life: f64, period: f64, factor: f64) -> Result<f64> {
    if cost < 0.0 || salvage < 0.0 || life < 0.0 || period < 0.0 || factor <= 0.0 {
        return Err(Error::invalid_input());
    }
    if period > life {
        return Err(Error::invalid_input());
    }
    if salvage >= cost {
        return Ok(0.0);
    }
    let mut total = 0.0;
    let mut formula1 = 0.0;
    let mut formula2 = 0.0;
    let mut i = 1.0;
    while i <= period {
        formula1 = (cost - total) * (factor / life);
        formula2 = cost - salvage - total;
        total += if formula1 > formula2 {
            formula2
        } else {
            formula1
        };
        i += 1.0;
    }
    Ok(if formula1 > formula2 {
        formula2
    } else {
        formula1
    })
}
