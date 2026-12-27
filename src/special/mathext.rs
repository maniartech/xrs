//! gonum `mathext`: the exported wrappers xlib reaches (`betainc.go`,
//! `gamma_inc.go`, `gamma_inc_inv.go`) and `Beta`/`Lbeta`
//! (`mathext/internal/gonum/beta.go`).

use super::MACH_EP;
use super::igam::igam;
use super::igami::igam_i;
use super::incbeta::incbet;
use super::incbi::incbi;
use super::roots::{Solve, false_position};
use crate::go::math::{exp, inf, lgamma, nan};
use crate::{Error, Result};

/// `mathext.RegIncBeta(a, b, x)`.
pub(super) fn reg_inc_beta(a: f64, b: f64, x: f64) -> Result<f64> {
    incbet(a, b, x)
}

/// `mathext.InvRegIncBeta(a, b, y)`.
pub(super) fn inv_reg_inc_beta(a: f64, b: f64, y: f64) -> Result<f64> {
    if y < 0.0 || 1.0 < y {
        return Err(Error::go_panic("mathext: parameter out of range"));
    }
    incbi(a, b, y)
}

/// `mathext.GammaIncReg(a, x)`.
pub(super) fn gamma_inc_reg(a: f64, x: f64) -> Result<f64> {
    igam(a, x)
}

/// `mathext.GammaIncRegInv(a, y)`: the `x` with `GammaIncReg(a, x) = y`.
/// Small `y` would lose precision as `IgamI(a, 1 - y)`, so below 0.25 it's
/// solved by false position on `Igam` instead.
pub(super) fn gamma_inc_reg_inv(a: f64, y: f64) -> Result<f64> {
    const ALLOWED_ATOL: f64 = 1e-306;
    const ALLOWED_RTOL: f64 = 1e-6;
    if a <= 0.0 || y <= 0.0 || y >= 0.25 {
        return igam_i(a, 1.0 - y);
    }
    let lo = 0.0;
    let flo = -y;
    let hi = igam_i(a, 0.75)?;
    let fhi = 0.25 - y;
    let (result, mut best_x, _, err_est) = false_position(
        lo,
        hi,
        flo,
        fhi,
        2.0 * MACH_EP,
        2.0 * MACH_EP,
        1e-2 * a,
        |x| Ok(igam(a, x)? - y),
    )?;
    if result == Solve::MaxIterations && err_est > ALLOWED_ATOL + ALLOWED_RTOL * best_x.abs() {
        best_x = nan();
    }
    Ok(best_x)
}

/// gonum `Beta(a, b)`: `exp(Lbeta(a, b))`.
pub(super) fn beta(a: f64, b: f64) -> f64 {
    exp(lbeta(a, b))
}

/// gonum `Lbeta(a, b)`: `log|B(a, b)|`.
pub(super) fn lbeta(a: f64, b: f64) -> f64 {
    // gonum's switch: the first four cases are all NaN.
    if a == f64::INFINITY
        || b == f64::INFINITY
        || (a == 0.0 && b == 0.0)
        || a < 0.0
        || b < 0.0
        || a.is_nan()
        || b.is_nan()
    {
        return nan();
    }
    if a == 0.0 || b == 0.0 {
        return inf(1);
    }
    let la = lgamma(a).0;
    let lb = lgamma(b).0;
    let lab = lgamma(a + b).0;
    la + lb - lab
}
