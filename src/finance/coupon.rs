//! Go `finance/coupon.go`.

use crate::datetime::{days_t, days360_t};
use crate::go::int::go_int;
use crate::go::time::Time;
use crate::{Error, Result};

/// Go `finance.AccRINT`. AccRINT calculates accrued interest for a security with periodic coupon payments.
///
/// Go signature: `func AccRINT(issue, settlement time.Time, rate, par, frequency, basis float64) (float64, error)`
///
/// Coupons are counted forward from `issue`, one `12 / int(frequency)`-month
/// step at a time; a basis that `int` doesn't take to 0–4 (NaN) leaves both
/// day counts at 0, and the answer NaN.
pub fn acc_rint(
    issue: i64,
    settlement: i64,
    rate: f64,
    par: f64,
    frequency: f64,
    basis: f64,
) -> Result<f64> {
    if rate < 0.0 || par <= 0.0 {
        return Err(Error::invalid_input());
    }
    let (issue, settlement) = (Time::from_ms(issue), Time::from_ms(settlement));
    if settlement.before(issue) || settlement == issue {
        return Err(Error::invalid_input());
    }
    let freq = go_int(frequency);
    if freq != 1 && freq != 2 && freq != 4 {
        return Err(Error::invalid_input());
    }
    if basis < 0.0 || basis > 4.0 {
        return Err(Error::invalid_input());
    }
    let months = 12 / freq;
    let mut prev_coupon_date = issue;
    loop {
        let next_check = prev_coupon_date.add_date(0, months, 0);
        if next_check.after(settlement) {
            break;
        }
        prev_coupon_date = next_check;
    }
    let next_coupon_date = prev_coupon_date.add_date(0, months, 0);
    let (accrued_days, days_in_coupon_period) = match go_int(basis) {
        0 | 4 => (
            days360_t(prev_coupon_date, settlement),
            days360_t(prev_coupon_date, next_coupon_date),
        ),
        1..=3 => (
            days_t(settlement, prev_coupon_date),
            days_t(next_coupon_date, prev_coupon_date),
        ),
        _ => (0.0, 0.0),
    };
    let coupon_rate = rate / frequency;
    Ok(par * coupon_rate * (accrued_days / days_in_coupon_period))
}

/// Go `finance.AccRINTM`. AccRINTM calculates the accrued interest for a security that pays interest at maturity.
///
/// Go signature: `func AccRINTM(issue, settlement time.Time, rate, par, basis float64) (float64, error)`
pub fn acc_rintm(issue: i64, settlement: i64, rate: f64, par: f64, basis: f64) -> Result<f64> {
    if rate < 0.0 || par <= 0.0 {
        return Err(Error::invalid_input());
    }
    let (issue, settlement) = (Time::from_ms(issue), Time::from_ms(settlement));
    if settlement.before(issue) || settlement == issue {
        return Err(Error::invalid_input());
    }
    if basis < 0.0 || basis > 4.0 {
        return Err(Error::invalid_input());
    }
    let (accrued_days, days_in_year) = match go_int(basis) {
        0 | 4 => (days360_t(issue, settlement), 360.0),
        1 | 3 => (days_t(settlement, issue), 365.0),
        2 => (days_t(settlement, issue), 360.0),
        _ => (0.0, 0.0),
    };
    Ok(par * rate * (accrued_days / days_in_year))
}

/// Go `finance.CoupDays`. CoupDays returns the number of days in the coupon period containing the settlement date.
///
/// Go signature: `func CoupDays(settlement, maturity time.Time, frequency, basis float64) (float64, error)`
pub fn coup_days(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<f64> {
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
    let b = go_int(basis);
    if b == 0 || b == 4 {
        return Ok(360.0 / frequency);
    }
    let prev_coupon = find_previous_coupon_date(settlement, maturity, frequency);
    let next_coupon = find_next_coupon_date(settlement, maturity, frequency);
    Ok(days_t(next_coupon, prev_coupon))
}

/// Go `finance.CoupDaysBS`. CoupDaysBS returns the number of days from the beginning of the coupon period to the settlement date.
///
/// Go signature: `func CoupDaysBS(settlement, maturity time.Time, frequency, basis float64) (float64, error)`
pub fn coup_days_bs(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<f64> {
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
    let prev_coupon = find_previous_coupon_date(settlement, maturity, frequency);
    let b = go_int(basis);
    Ok(if b == 0 || b == 4 {
        days360_t(prev_coupon, settlement)
    } else {
        days_t(settlement, prev_coupon)
    })
}

/// Go `finance.CoupDaysNC`. CoupDaysNC returns the number of days from the settlement date to the next coupon date.
///
/// Go signature: `func CoupDaysNC(settlement, maturity time.Time, frequency, basis float64) (float64, error)`
pub fn coup_days_nc(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<f64> {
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
    let next_coupon = find_next_coupon_date(settlement, maturity, frequency);
    let b = go_int(basis);
    Ok(if b == 0 || b == 4 {
        days360_t(settlement, next_coupon)
    } else {
        days_t(next_coupon, settlement)
    })
}

/// Go `finance.CoupNCD`. CoupNCD returns the next coupon date after the settlement date.
///
/// Go signature: `func CoupNCD(settlement, maturity time.Time, frequency, basis float64) (time.Time, error)`
pub fn coup_ncd(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<i64> {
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
    Ok(find_next_coupon_date(settlement, maturity, frequency).unix_milli())
}

/// Go `finance.CoupNum`. CoupNum returns the number of coupons payable between the settlement date and maturity date.
///
/// Go signature: `func CoupNum(settlement, maturity time.Time, frequency, basis float64) (float64, error)`
pub fn coup_num(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<f64> {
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
    let months = 12 / freq;
    let mut count = 0.0;
    let mut current_date = find_next_coupon_date(settlement, maturity, frequency);
    while !current_date.after(maturity) {
        count += 1.0;
        current_date = current_date.add_date(0, months, 0);
    }
    Ok(count)
}

/// Go `finance.CoupPCD`. CoupPCD returns the previous coupon date before the settlement date.
///
/// Go signature: `func CoupPCD(settlement, maturity time.Time, frequency, basis float64) (time.Time, error)`
pub fn coup_pcd(settlement: i64, maturity: i64, frequency: f64, basis: f64) -> Result<i64> {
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
    Ok(find_previous_coupon_date(settlement, maturity, frequency).unix_milli())
}

/// Go's `findNextCouponDate`: steps back from maturity, `12 / int(frequency)`
/// months at a time, to the last date after settlement.
pub(super) fn find_next_coupon_date(settlement: Time, maturity: Time, frequency: f64) -> Time {
    let months = 12 / go_int(frequency);
    let mut current_date = maturity;
    while current_date.after(settlement) {
        let next_date = current_date.add_date(0, -months, 0);
        if !next_date.after(settlement) {
            return current_date;
        }
        current_date = next_date;
    }
    current_date
}

/// Go's `findPreviousCouponDate`: one period before the next coupon.
pub(super) fn find_previous_coupon_date(settlement: Time, maturity: Time, frequency: f64) -> Time {
    let next_coupon = find_next_coupon_date(settlement, maturity, frequency);
    let months = 12 / go_int(frequency);
    next_coupon.add_date(0, -months, 0)
}
