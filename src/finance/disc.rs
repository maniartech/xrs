//! Go `finance/disc.go`.

use super::solver_helpers::year_days;
use crate::datetime::{days_t, days360_t, serial};
use crate::go::time::Time;
use crate::{Error, Result};

/// Go `finance.Disc`. Disc returns discount percentage for a security.
///
/// Go signature: `func Disc(settlement, maturity time.Time, pr, redemption float64, basis float64) (float64, error)`
///
/// For an actual basis (1–3) the day count is settlement minus maturity,
/// which is negative, so the rate is too.
pub fn disc(settlement: i64, maturity: i64, pr: f64, redemption: f64, basis: f64) -> Result<f64> {
    let (settlement, maturity) = (Time::from_ms(settlement), Time::from_ms(maturity));
    let b = year_days(settlement, maturity, basis)?;
    if pr <= 0.0 || redemption <= 0.0 {
        return Err(Error::invalid_input());
    }
    if serial(settlement) >= serial(maturity) {
        return Err(Error::invalid_input());
    }
    let dsm = if basis == 0.0 || basis == 4.0 {
        days360_t(settlement, maturity)
    } else {
        days_t(settlement, maturity)
    };
    Ok(((redemption - pr) / redemption) * (b / dsm))
}

/// Go `finance.PriceDisc`. PriceDisc returns the price of a discounted security per $100 face value.
///
/// Go signature: `func PriceDisc(settlement, maturity time.Time, discount, redemption float64, basis float64) (float64, error)`
pub fn price_disc(
    settlement: i64,
    maturity: i64,
    discount: f64,
    redemption: f64,
    basis: f64,
) -> Result<f64> {
    let (settlement, maturity) = (Time::from_ms(settlement), Time::from_ms(maturity));
    let b = year_days(settlement, maturity, basis)?;
    if serial(settlement) >= serial(maturity) {
        return Err(Error::invalid_input());
    }
    if discount <= 0.0 || redemption <= 0.0 {
        return Err(Error::invalid_input());
    }
    // year_days leaves only exactly 0-4.
    let dsm = if basis == 0.0 || basis == 4.0 {
        days360_t(settlement, maturity)
    } else {
        days_t(maturity, settlement)
    };
    Ok(redemption - (discount * redemption) * (dsm / b))
}
