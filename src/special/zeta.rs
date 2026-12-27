//! gonum `cephes/zeta.go`: the Hurwitz zeta function.

use super::{MACH_EP, out_of_bounds};
use crate::go::math::{inf, pow};
use crate::{Error, Result};

const COEFS: [f64; 12] = [
    12.0,
    -720.0,
    30240.0,
    -1209600.0,
    47900160.0,
    -1.307674368e12 / 691.0,
    7.47242496e10,
    -1.067062284288e16 / 3617.0,
    5.109094217170944e18 / 43867.0,
    -8.028576626982912e20 / 174611.0,
    1.5511210043330985984e23 / 854513.0,
    // -1.6938241367317436694528e27 / 236364091, which Go computes exactly
    // and rounds once; the f64 division is one ulp off.
    f64::from_bits(0xc3d8_dcd5_5548_0632),
];

/// Cephes `Zeta(x, q)`: `Σ (k + q)^-x` for k from 0.
pub(super) fn zeta(x: f64, q: f64) -> Result<f64> {
    if x == 1.0 {
        return Ok(inf(1));
    }
    if x < 1.0 {
        return Err(out_of_bounds());
    }
    if q <= 0.0 {
        if q == q.floor() {
            return Err(Error::go_panic("cephes: function singularity"));
        }
        if x != x.floor() {
            return Err(out_of_bounds());
        }
    }
    if q > 1e8 {
        return Ok((1.0 / (x - 1.0) + 1.0 / (2.0 * q)) * pow(q, 1.0 - x));
    }
    let mut s = pow(q, -x);
    let mut a = q;
    let mut i = 0;
    let mut b = 0.0;
    while i < 9 || a <= 9.0 {
        i += 1;
        a += 1.0;
        b = pow(a, -x);
        s += b;
        if (b / s).abs() < MACH_EP {
            return Ok(s);
        }
    }
    let w = a;
    s += b * w / (x - 1.0);
    s -= 0.5 * b;
    let mut a = 1.0;
    let mut k = 0.0;
    for coef in COEFS {
        a *= x + k;
        b /= w;
        let t = a * b / coef;
        s += t;
        if (t / s).abs() < MACH_EP {
            return Ok(s);
        }
        k += 1.0;
        a *= x + k;
        b /= w;
        k += 1.0;
    }
    Ok(s)
}
