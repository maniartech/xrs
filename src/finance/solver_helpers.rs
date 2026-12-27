//! Go `finance/solver_helpers.go`: the day counts the security functions
//! share, and the Newton solver behind `Rate`, `Xirr` and the yields.

use crate::datetime::{days_t, days360_t, is_leap_year};
use crate::go::time::Time;
use crate::{Error, ErrorCode, Result};

pub(super) const SOLVER_TOLERANCE: f64 = 1e-12;
const SOLVER_MAX_ITER: i64 = 100;

/// The days in a year, `B`: the basis switch that `securityBasisDays`,
/// `Disc`, `PriceDisc`, `PriceMat` and `IntRate` each write out. Go's
/// `switch basis` compares floats, so only exactly 0–4 are valid.
#[allow(clippy::cast_precision_loss)] // Go's float64(t.Year())
pub(super) fn year_days(settlement: Time, maturity: Time, basis: f64) -> Result<f64> {
    if basis == 0.0 || basis == 2.0 || basis == 4.0 {
        Ok(360.0)
    } else if basis == 1.0 {
        if is_leap_year(settlement.year() as f64)? || is_leap_year(maturity.year() as f64)? {
            Ok(366.0)
        } else {
            Ok(365.0)
        }
    } else if basis == 3.0 {
        Ok(365.0)
    } else {
        Err(Error::invalid_input())
    }
}

/// Go's `securityBasisDays`: (`B`, days from settlement to maturity).
pub(super) fn security_basis_days(
    settlement: Time,
    maturity: Time,
    basis: f64,
) -> Result<(f64, f64)> {
    let b = year_days(settlement, maturity, basis)?;
    if settlement.is_zero() || maturity.is_zero() || !settlement.before(maturity) {
        return Err(Error::invalid_input());
    }
    let days = if basis == 0.0 || basis == 4.0 {
        days360_t(settlement, maturity)
    } else {
        days_t(maturity, settlement)
    };
    Ok((b, days))
}

/// Go's `securityBasisDaysWithIssue`: (`B`, days from issue to
/// settlement, days from issue to maturity).
pub(super) fn security_basis_days_with_issue(
    issue: Time,
    settlement: Time,
    maturity: Time,
    basis: f64,
) -> Result<(f64, f64, f64)> {
    let (b, _) = security_basis_days(settlement, maturity, basis)?;
    if issue.is_zero() || !issue.before(settlement) {
        return Err(Error::invalid_input());
    }
    Ok(if basis == 0.0 || basis == 4.0 {
        (b, days360_t(issue, settlement), days360_t(issue, maturity))
    } else {
        (b, days_t(settlement, issue), days_t(maturity, issue))
    })
}

/// Go's `newtonSolve`: up to 100 Newton steps from `initial` (0.1 when it
/// is -0.999999999 or less). `f` gives (f(x), f'(x)).
pub(super) fn newton_solve(
    initial: f64,
    mut f: impl FnMut(f64) -> Result<(f64, f64)>,
) -> Result<f64> {
    let mut x = initial;
    if x <= -0.999_999_999 {
        x = 0.1;
    }
    for _ in 0..SOLVER_MAX_ITER {
        let (fx, dfx) = f(x)?;
        if fx.abs() < SOLVER_TOLERANCE {
            return Ok(x);
        }
        if dfx == 0.0 || dfx.is_nan() || dfx.is_infinite() {
            break;
        }
        x -= fx / dfx;
    }
    Err(Error::new(
        ErrorCode::ConvergenceFailure,
        "convergence failure",
    ))
}
