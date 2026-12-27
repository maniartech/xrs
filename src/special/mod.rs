//! The special functions behind xlib's distributions: gonum v0.16.0's
//! `mathext` (its Cephes port in `mathext/internal/cephes`, plus
//! `GammaIncRegInv`'s root finder and `Lbeta`) and the few `stat/distuv`
//! methods xlib calls.
//!
//! Ported line for line, so results match Go's bit for bit: every `math.X`
//! is the port in `crate::go::math`, loops keep Go's order of operations
//! and iteration limits, and constants that Go computes exactly at compile
//! time are taken from Go's bits where an f64 expression would round
//! differently. Checked against gonum's own answers in
//! `tests/data/go/special.jsonl` (recorded by `tools/goprobe`).
//!
//! Where gonum panics (Cephes's "parameter out of bounds", distuv's "percentile
//! out of bounds"), these return [`Error::go_panic`] with gonum's message, as
//! a Go panic is returned everywhere else in xrs.
//!
//! gonum is BSD-3, and Cephes is BSD as gonum carries it; see NOTICE.

// Constants are kept digit for digit as gonum's source writes them.
#![allow(clippy::excessive_precision, clippy::unreadable_literal)]

mod distuv;
mod igam;
mod igami;
mod incbeta;
mod incbi;
mod lanczos;
mod mathext;
mod ndtri;
mod roots;
mod unity;
mod zeta;

#[cfg(test)]
mod tests;

pub(crate) use distuv::{
    beta_cdf, beta_quantile, chi_squared_cdf, f_cdf, f_prob, f_quantile, gamma_cdf, gamma_quantile,
    students_t_cdf, students_t_quantile,
};

use crate::Error;

/// Cephes's `paramOutOfBounds` panic.
fn out_of_bounds() -> Error {
    Error::go_panic("cephes: parameter out of bounds")
}

/// `machEp`: 2⁻⁵³.
const MACH_EP: f64 = 1.0 / 9007199254740992.0;
/// `maxLog = 1024 * math.Ln2`.
const MAX_LOG: f64 = 709.782712893384;
/// `minLog = -1075 * math.Ln2`, which Go rounds once from the exact product.
const MIN_LOG: f64 = -745.1332191019412;
/// `maxIter`.
const MAX_ITER: i32 = 2000;
/// `maxGam`, `big`, `biginv` (incbeta.go).
const MAX_GAM: f64 = 171.624376956302725;
const BIG: f64 = 4.503599627370496e15;
const BIG_INV: f64 = 2.22044604925031308085e-16;

/// Cephes `polevl`: Horner's rule over every coefficient, highest first.
fn polevl(x: f64, coef: &[f64]) -> f64 {
    let (first, rest) = coef.split_first().map_or((0.0, &[][..]), |(f, r)| (*f, r));
    rest.iter().fold(first, |ans, c| ans * x + c)
}

/// Cephes `p1evl`: as [`polevl`] with a leading coefficient of 1 that isn't
/// stored. (`1·x` is exact, so starting from 1 is Go's `x + coef[0]`.)
fn p1evl(x: f64, coef: &[f64]) -> f64 {
    coef.iter().fold(1.0, |ans, c| ans * x + c)
}

/// Cephes `ratevl`: a ratio of polynomials, evaluated in `1/x` when
/// `|x| > 1`.
fn ratevl(x: f64, num: &[f64], denom: &[f64]) -> f64 {
    let absx = x.abs();
    let horner = |c: &[f64], y: f64, reverse: bool| -> f64 {
        if reverse {
            let mut it = c.iter().rev();
            let first = it.next().copied().unwrap_or(0.0);
            it.fold(first, |ans, c| ans * y + c)
        } else {
            polevl(y, c)
        }
    };
    if absx > 1.0 {
        let y = 1.0 / x;
        let num_ans = horner(num, y, true);
        let denom_ans = horner(denom, y, true);
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_wrap)] // Go's float64(n - m)
        let pow = (denom.len() as i64 - num.len() as i64) as f64;
        return crate::go::math::pow(x, pow) * num_ans / denom_ans;
    }
    horner(num, x, false) / horner(denom, x, false)
}
