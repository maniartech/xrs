//! Go `finance/issue.go`.

use super::solver_helpers::year_days;
use crate::datetime::{days_t, days360_t, serial};
use crate::go::time::Time;
use crate::{Error, Result};

/// Go `finance.PriceMat`.
///
/// Go signature: `func PriceMat(settlement, maturity, issue time.Time, rate, yield float64, basis float64) (float64, error)`
///
/// For an actual basis (1–3) the three day counts are earlier minus later
/// date, so all are negative.
pub fn price_mat(
    settlement: i64,
    maturity: i64,
    issue: i64,
    rate: f64,
    yield_: f64,
    basis: f64,
) -> Result<f64> {
    let (settlement, maturity) = (Time::from_ms(settlement), Time::from_ms(maturity));
    let issue = Time::from_ms(issue);
    let b = year_days(settlement, maturity, basis)?;
    if serial(settlement) >= serial(maturity) {
        return Err(Error::invalid_input());
    }
    if rate < 0.0 || yield_ <= 0.0 {
        return Err(Error::invalid_input());
    }
    let (dsm, dim, a) = if basis == 0.0 || basis == 4.0 {
        (
            days360_t(settlement, maturity),
            days360_t(issue, maturity),
            days360_t(issue, settlement),
        )
    } else {
        (
            days_t(settlement, maturity),
            days_t(issue, maturity),
            days_t(issue, settlement),
        )
    };
    let n = 100.0 + (dim / b) * rate * 100.0;
    let d = 1.0 + (dsm / b) * yield_;
    Ok((n / d) - (a / b) * rate * 100.0)
}
