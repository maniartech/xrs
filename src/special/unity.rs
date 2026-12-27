//! gonum `cephes/unity.go`: functions accurate near 0 or 1. (Cephes's
//! `log1p` and `expm1` are its own, not Go's `math.Log1p`/`Expm1`.)

use std::f64::consts::SQRT_2;

use super::zeta::zeta;
use super::{MACH_EP, MAX_ITER, p1evl, polevl};
use crate::Result;
use crate::go::math::{exp, lgamma, log};

const INV_SQRT2: f64 = std::f64::consts::FRAC_1_SQRT_2;
const EULER: f64 = 0.577215664901532860606512090082402431;

const LP: [f64; 7] = [
    4.5270000862445199635215e-5,
    4.9854102823193375972212e-1,
    6.5787325942061044846969e0,
    2.9911919328553073277375e1,
    6.0949667980987787057556e1,
    5.7112963590585538103336e1,
    2.0039553499201281259648e1,
];

const LQ: [f64; 6] = [
    1.5062909083469192043167e1,
    8.3047565967967209469434e1,
    2.2176239823732856465394e2,
    3.0909872225312059774938e2,
    2.1642788614495947685003e2,
    6.0118660497603843919306e1,
];

/// Cephes `log1p`.
pub(super) fn log1p(x: f64) -> f64 {
    let z = 1.0 + x;
    if z < INV_SQRT2 || z > SQRT_2 {
        return log(z);
    }
    let z = x * x;
    let z = -0.5 * z + x * (z * polevl(x, &LP) / p1evl(x, &LQ));
    x + z
}

/// Cephes `log1pmx`: `log(1 + x) - x`.
pub(super) fn log1pmx(x: f64) -> f64 {
    if x.abs() < 0.5 {
        let mut xfac = x;
        let mut res = 0.0;
        for n in 2..MAX_ITER {
            xfac *= -x;
            let term = xfac / f64::from(n);
            res += term;
            if term.abs() < MACH_EP * res.abs() {
                break;
            }
        }
        return res;
    }
    log1p(x) - x
}

const EP: [f64; 3] = [
    1.2617719307481059087798e-4,
    3.0299440770744196129956e-2,
    9.9999999999999999991025e-1,
];

const EQ: [f64; 4] = [
    3.0019850513866445504159e-6,
    2.5244834034968410419224e-3,
    2.2726554820815502876593e-1,
    2.0000000000000000000897e0,
];

/// Cephes `expm1`.
pub(super) fn expm1(x: f64) -> f64 {
    if x.is_infinite() {
        if x > 0.0 {
            return x;
        }
        return -1.0;
    }
    if x < -0.5 || x > 0.5 {
        return exp(x) - 1.0;
    }
    let xx = x * x;
    let r = x * polevl(xx, &EP);
    let r = r / (polevl(xx, &EQ) - r);
    r + r
}

/// Cephes `lgam1pTaylor`: `lgam(1 + x)` by its Taylor series at 0.
fn lgam1p_taylor(x: f64) -> Result<f64> {
    if x == 0.0 {
        return Ok(0.0);
    }
    let mut res = -EULER * x;
    let mut xfac = -x;
    for n in 2..42 {
        let nf = f64::from(n);
        xfac *= -x;
        let coeff = zeta(nf, 1.0)? * xfac / nf;
        res += coeff;
        if coeff.abs() < MACH_EP * res.abs() {
            break;
        }
    }
    Ok(res)
}

/// Cephes `lgam1p`: `lgam(1 + x)`, accurate near 0 and 1.
pub(super) fn lgam1p(x: f64) -> Result<f64> {
    if x.abs() <= 0.5 {
        return lgam1p_taylor(x);
    } else if (x - 1.0).abs() < 0.5 {
        return Ok(log(x) + lgam1p_taylor(x - 1.0)?);
    }
    Ok(lgam(x + 1.0))
}

/// Cephes `lgam` (incbi.go): `math.Lgamma` without the sign.
pub(super) fn lgam(a: f64) -> f64 {
    lgamma(a).0
}
