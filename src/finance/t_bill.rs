//! Go `finance/t_bill.go`.

// Go's float64(days) and float64(dsm): small day counts.
#![allow(clippy::cast_precision_loss)]

use crate::go::int::go_int;
use crate::go::time::{Time, hours};
use crate::{Error, Result};

/// Go `finance.TBillEq`.
///
/// Go signature: `func TBillEq(settlement, maturity time.Time, discount float64) (float64, error)`
///
/// Days to maturity on a 30-day-month count: what's left of the settlement
/// month, 30 per month between, and the maturity day.
pub fn t_bill_eq(settlement: i64, maturity: i64, discount: f64) -> Result<f64> {
    let (settlement, maturity) = (Time::from_ms(settlement), Time::from_ms(maturity));
    if discount <= 0.0 || settlement.after(maturity) {
        return Err(Error::invalid_input());
    }
    let months =
        (maturity.month() - settlement.month()) + 12 * (maturity.year() - settlement.year());
    let mut dsm = 30 - settlement.day();
    // Go adds 30 once for each month after the first, in a loop.
    if months > 1 {
        dsm += 30 * (months - 1);
    }
    dsm += maturity.day();
    Ok((365.0 * discount) / (360.0 - (discount * dsm as f64)))
}

/// Go `finance.TBillPrice`.
///
/// Go signature: `func TBillPrice(settlement, maturity time.Time, discount float64) (float64, error)`
pub fn t_bill_price(settlement: i64, maturity: i64, discount: f64) -> Result<f64> {
    let (settlement, maturity) = (Time::from_ms(settlement), Time::from_ms(maturity));
    if discount <= 0.0 || settlement.after(maturity) {
        return Err(Error::invalid_input());
    }
    let midnight = |t: Time| {
        let (y, m, d) = t.ymd();
        Time::date(y, m, d, 0, 0, 0, 0)
    };
    let days = go_int(hours(midnight(maturity).sub(midnight(settlement))) / 24.0);
    Ok(100.0 * (1.0 - (discount * days as f64 / 360.0)))
}
