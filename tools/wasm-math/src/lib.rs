//! Exposes `src/go/math` (compiled in place, not copied) to `run.mjs`.

#![allow(dead_code, unused_imports)]
mod go;
use go::math::cmplx::{ccos, ccosh, ccot, clog, clog10, csin, csinh, ctan, div, mul};
use go::math::*;

/// `go::math::cmplx` uses xrs's `Complex`; this is the same struct.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

/// Output `k` of function `id` at (a, b); ids follow the list in run.mjs.
#[unsafe(no_mangle)]
pub extern "C" fn call(id: u32, a: f64, b: f64, k: u32) -> f64 {
    let two = |p: (f64, f64)| if k == 0 { p.0 } else { p.1 };
    match id {
        0 => exp(a),
        1 => log(a),
        2 => log10(a),
        3 => log1p(a),
        4 => expm1(a),
        5 => {
            let (f, e) = frexp(a);
            if k == 0 { f } else { e as f64 }
        }
        6 => two(modf(a)),
        7 => pow10(a as i64),
        8 => pow(a, b),
        9 => fmod(a, b),
        10 => max(a, b),
        11 => min(a, b),
        12 => hypot(a, b),
        13 => ldexp(a, b as i64),
        14 => sin(a),
        15 => cos(a),
        16 => tan(a),
        17 => sinh(a),
        18 => cosh(a),
        19 => tanh(a),
        20 => asin(a),
        21 => acos(a),
        22 => atan(a),
        23 => asinh(a),
        24 => acosh(a),
        25 => atanh(a),
        26 => atan2(a, b),
        27 => erf(a),
        28 => erfc(a),
        29 => erfinv(a),
        30 => erfcinv(a),
        31 => gamma(a),
        32 => {
            let (l, s) = lgamma(a);
            if k == 0 { l } else { f64::from(s) }
        }
        33 => j0(a),
        34 => j1(a),
        35 => y0(a),
        36 => y1(a),
        37 => jn(a as i64, b),
        38 => yn(a as i64, b),
        39..=46 => {
            let f = [csin, ccos, csinh, ccosh, ctan, ccot, clog, clog10][(id - 39) as usize];
            let z = f(Complex { re: a, im: b });
            if k == 0 { z.re } else { z.im }
        }
        _ => f64::NAN,
    }
}

/// Output `k` of the complex operator `id` (47: `/`, 48: `*`) at (a+bi, c+di).
#[unsafe(no_mangle)]
pub extern "C" fn call4(id: u32, a: f64, b: f64, c: f64, d: f64, k: u32) -> f64 {
    let (x, y) = (Complex { re: a, im: b }, Complex { re: c, im: d });
    let z = match id {
        47 => div(x, y),
        48 => mul(x, y),
        _ => return f64::NAN,
    };
    if k == 0 { z.re } else { z.im }
}
