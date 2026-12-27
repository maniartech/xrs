//! Go `finance/bonds.go`.

// Go's float64(freq): 1, 2 or 4.
#![allow(clippy::cast_precision_loss)]

use crate::datetime::days_t;
use crate::go::int::go_int;
use crate::go::math::pow;
use crate::go::time::Time;
use crate::{Error, Result};

/// Go `finance.Amordegrc`. Amordegrc calculates depreciation for each accounting period using the French declining-balance method.
///
/// Go signature: `func Amordegrc(cost, purchaseDate, firstPeriodEnd, salvage, period, rate, basis float64) (float64, error)`
///
/// xlib ignores both dates and the basis past its check: this is plain
/// declining balance at `rate`, stopping at `salvage`.
pub fn amordegrc(
    cost: f64,
    purchase_date: f64,
    first_period_end: f64,
    salvage: f64,
    period: f64,
    rate: f64,
    basis: f64,
) -> Result<f64> {
    let _ = (purchase_date, first_period_end);
    if cost <= 0.0 || salvage < 0.0 || period <= 0.0 || rate <= 0.0 {
        return Err(Error::invalid_input());
    }
    if basis < 0.0 || basis > 1.0 {
        return Err(Error::invalid_input());
    }
    let mut book_value = cost;
    let mut depreciation = 0.0;
    let mut p = 1.0;
    while p <= period {
        depreciation = book_value * rate;
        book_value -= depreciation;
        if book_value < salvage {
            book_value = salvage;
            depreciation = book_value - (cost - depreciation);
        }
        if p == period {
            return Ok(depreciation);
        }
        p += 1.0;
    }
    Ok(depreciation)
}

/// Go `finance.Duration`. Duration calculates the Macaulay duration of a security.
///
/// Go signature: `func Duration(settlement, maturity time.Time, coupon, yield, frequency, basis float64) (float64, error)`
///
/// xlib's own: actual days over `365 / freq` give the periods, and the par is
/// 100, whatever the basis.
pub fn duration(
    settlement: i64,
    maturity: i64,
    coupon: f64,
    yield_: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    if coupon < 0.0 || yield_ < 0.0 {
        return Err(Error::invalid_input());
    }
    let (settlement, maturity) = (Time::from_ms(settlement), Time::from_ms(maturity));
    if settlement.after(maturity) || settlement == maturity {
        return Err(Error::invalid_input());
    }
    let freq = go_int(frequency);
    if freq != 1 && freq != 2 && freq != 4 {
        return Err(Error::invalid_input());
    }
    if basis < 0.0 || basis > 4.0 {
        return Err(Error::invalid_input());
    }
    let freq = freq as f64;
    let days_to_maturity = days_t(maturity, settlement);
    let days_per_period = 365.0 / freq;
    let periods = days_to_maturity / days_per_period;
    let mut total_pv = 0.0;
    let mut weighted_sum = 0.0;
    let yield_per_period = yield_ / freq;
    let coupon_per_period = coupon / freq * PAR;
    let mut i = 1.0;
    while i <= periods.ceil() {
        let cash_flow = if i < periods {
            coupon_per_period
        } else {
            coupon_per_period + PAR
        };
        let pv = cash_flow / pow(1.0 + yield_per_period, i);
        total_pv += pv;
        weighted_sum += i * pv;
        i += 1.0;
    }
    let duration = weighted_sum / total_pv;
    Ok(duration / freq)
}

/// Go `finance.MDuration`. MDuration calculates the modified duration of a security.
///
/// Go signature: `func MDuration(settlement, maturity time.Time, coupon, yield, frequency, basis float64) (float64, error)`
pub fn m_duration(
    settlement: i64,
    maturity: i64,
    coupon: f64,
    yield_: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    let duration = duration(settlement, maturity, coupon, yield_, frequency, basis)?;
    let freq = go_int(frequency);
    if freq != 1 && freq != 2 && freq != 4 {
        return Err(Error::invalid_input());
    }
    Ok(duration / (1.0 + (yield_ / freq as f64)))
}

/// Go `finance.OddFPrice`. OddFPrice calculates the price of a security with an odd first period.
///
/// Go signature: `func OddFPrice(settlement, maturity, issue, firstCoupon time.Time, rate, yield, redemption, frequency, basis float64) (float64, error)`
///
/// xlib ignores `issue` and the odd first period: it counts the coupons from
/// `first_coupon` to maturity and discounts them as regular periods.
pub fn odd_f_price(
    settlement: i64,
    maturity: i64,
    issue: i64,
    first_coupon: i64,
    rate: f64,
    yield_: f64,
    redemption: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    let _ = issue;
    if rate < 0.0 || yield_ < 0.0 || redemption <= 0.0 {
        return Err(Error::invalid_input());
    }
    let (settlement, maturity) = (Time::from_ms(settlement), Time::from_ms(maturity));
    if settlement.after(maturity) || settlement == maturity {
        return Err(Error::invalid_input());
    }
    let freq = go_int(frequency);
    if freq != 1 && freq != 2 && freq != 4 {
        return Err(Error::invalid_input());
    }
    if basis < 0.0 || basis > 4.0 {
        return Err(Error::invalid_input());
    }
    let first_coupon = Time::from_ms(first_coupon);
    let months = 12 / freq;
    let mut coup_num = 0.0;
    let mut current_date = first_coupon;
    while !current_date.after(maturity) {
        coup_num += 1.0;
        current_date = current_date.add_date(0, months, 0);
    }
    let freq = freq as f64;
    let coupon_payment = redemption * (rate / freq);
    let discount_rate = yield_ / freq;
    let mut price = 0.0;
    let mut i = 1.0;
    while i <= coup_num {
        if i < coup_num {
            price += coupon_payment / pow(1.0 + discount_rate, i);
        } else {
            price += (coupon_payment + redemption) / pow(1.0 + discount_rate, i);
        }
        i += 1.0;
    }
    Ok(price)
}

/// `Duration`'s assumed par value.
const PAR: f64 = 100.0;
