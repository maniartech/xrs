//! gonum `cephes/incbeta.go`: the regularized incomplete beta function.

use super::mathext::{beta, lbeta};
use super::{BIG, BIG_INV, MACH_EP, MAX_GAM, MAX_LOG, MIN_LOG, out_of_bounds};
use crate::Result;
use crate::go::math::{exp, log, pow};

/// Cephes `Incbet(a, b, x)`: `I_x(a, b)`.
pub(super) fn incbet(aa: f64, bb: f64, xx: f64) -> Result<f64> {
    if aa <= 0.0 || bb <= 0.0 {
        return Err(out_of_bounds());
    }
    if xx <= 0.0 || xx >= 1.0 {
        if xx == 0.0 {
            return Ok(0.0);
        }
        if xx == 1.0 {
            return Ok(1.0);
        }
        return Err(out_of_bounds());
    }
    if bb * xx <= 1.0 && xx <= 0.95 {
        let t = pseries(aa, bb, xx);
        return Ok(transform_t(t, false));
    }
    let mut w = 1.0 - xx;
    // Swap a and b, and x and 1 - x, when x is past the mean.
    let flag = xx > aa / (aa + bb);
    let (a, b, xc, x) = if flag {
        (bb, aa, xx, w)
    } else {
        (aa, bb, w, xx)
    };
    if flag && (b * x) <= 1.0 && x <= 0.95 {
        let t = pseries(a, b, x);
        return Ok(transform_t(t, flag));
    }
    let mut y = x * (a + b - 2.0) - (a - 1.0);
    if y < 0.0 {
        w = incbcf(a, b, x);
    } else {
        w = incbd(a, b, x) / xc;
    }
    y = a * log(x);
    let mut t = b * log(xc);
    if (a + b) < MAX_GAM && y.abs() < MAX_LOG && t.abs() < MAX_LOG {
        t = pow(xc, b);
        t *= pow(x, a);
        t /= a;
        t *= w;
        t *= 1.0 / beta(a, b);
        return Ok(transform_t(t, flag));
    }
    y += t - lbeta(a, b);
    y += log(w / a);
    t = if y < MIN_LOG { 0.0 } else { exp(y) };
    Ok(transform_t(t, flag))
}

/// `transformT`: `1 - t` when `a` and `b` were swapped.
fn transform_t(t: f64, flag: bool) -> f64 {
    if flag {
        if t <= MACH_EP {
            return 1.0 - MACH_EP;
        }
        return 1.0 - t;
    }
    t
}

/// The two continued fractions differ only in their terms; `incbcf` and
/// `incbd` share this loop. `z` is `x` (incbcf) or `x / (1 - x)` (incbd).
#[allow(clippy::many_single_char_names, clippy::similar_names)]
fn continued_fraction(z: f64, mut k: [f64; 8], step: [f64; 8]) -> f64 {
    let (mut pkm2, mut qkm2, mut pkm1, mut qkm1) = (0.0, 1.0, 1.0, 1.0);
    let mut ans = 1.0;
    let mut r = 1.0;
    let thresh = 3.0 * MACH_EP;
    for _ in 0..=300 {
        let [k1, k2, k3, k4, k5, k6, k7, k8] = k;
        let xk = -(z * k1 * k2) / (k3 * k4);
        let mut pk = pkm1 + pkm2 * xk;
        let mut qk = qkm1 + qkm2 * xk;
        pkm2 = pkm1;
        pkm1 = pk;
        qkm2 = qkm1;
        qkm1 = qk;
        let xk = (z * k5 * k6) / (k7 * k8);
        pk = pkm1 + pkm2 * xk;
        qk = qkm1 + qkm2 * xk;
        pkm2 = pkm1;
        pkm1 = pk;
        qkm2 = qkm1;
        qkm1 = qk;
        if qk != 0.0 {
            r = pk / qk;
        }
        let t = if r == 0.0 {
            1.0
        } else {
            let t = ((ans - r) / r).abs();
            ans = r;
            t
        };
        if t < thresh {
            return ans;
        }
        for (ki, s) in k.iter_mut().zip(step) {
            *ki += s;
        }
        if (qk.abs() + pk.abs()) > BIG {
            pkm2 *= BIG_INV;
            pkm1 *= BIG_INV;
            qkm2 *= BIG_INV;
            qkm1 *= BIG_INV;
        }
        if (qk.abs() < BIG_INV) || (pk.abs() < BIG_INV) {
            pkm2 *= BIG;
            pkm1 *= BIG;
            qkm2 *= BIG;
            qkm1 *= BIG;
        }
    }
    ans
}

/// `incbcf`: continued fraction expansion #1.
fn incbcf(a: f64, b: f64, x: f64) -> f64 {
    let k = [a, a + b, a, a + 1.0, 1.0, b - 1.0, a + 1.0, a + 2.0];
    continued_fraction(x, k, [1.0, 1.0, 2.0, 2.0, 1.0, -1.0, 2.0, 2.0])
}

/// `incbd`: continued fraction expansion #2.
fn incbd(a: f64, b: f64, x: f64) -> f64 {
    let k = [a, b - 1.0, a, a + 1.0, 1.0, a + b, a + 1.0, a + 2.0];
    continued_fraction(x / (1.0 - x), k, [1.0, -1.0, 2.0, 2.0, 1.0, 1.0, 2.0, 2.0])
}

/// `pseries`: the power series, for `b·x ≤ 1` and `x ≤ 0.95`.
fn pseries(a: f64, b: f64, x: f64) -> f64 {
    let ai = 1.0 / a;
    let mut u = (1.0 - b) * x;
    let mut v = u / (a + 1.0);
    let t1 = v;
    let mut t = u;
    let mut n = 2.0;
    let mut s = 0.0;
    let z = MACH_EP * ai;
    while v.abs() > z {
        u = (n - b) * x / n;
        t *= u;
        v = t / (a + n);
        s += v;
        n += 1.0;
    }
    s += t1;
    s += ai;
    u = a * log(x);
    if (a + b) < MAX_GAM && u.abs() < MAX_LOG {
        t = 1.0 / beta(a, b);
        s = s * t * pow(x, a);
    } else {
        t = -lbeta(a, b) + u + log(s);
        s = if t < MIN_LOG { 0.0 } else { exp(t) };
    }
    s
}
