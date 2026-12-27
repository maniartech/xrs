//! Go's `math/cmplx` (the functions xlib's engineering package calls) and
//! Go's complex `*` and `/` operators.
//!
//! Ported from Go 1.27's `src/math/cmplx` and `src/runtime/complex.go`
//! (BSD-3, see NOTICE). Checked against Go in `tests/data/go/math/c*.bin`.

use super::{atan2, cos, cosh, exp, hypot, inf, log, nan, sin, sincos, sinh};
use crate::Complex;

const fn c(re: f64, im: f64) -> Complex {
    Complex { re, im }
}

/// Go's `a * b` for `complex128`: the schoolbook formula, with no
/// infinity recovery (unlike C99's `_Complex` multiply) and no fused
/// multiply-add on amd64.
pub(crate) fn mul(a: Complex, b: Complex) -> Complex {
    c(a.re * b.re - a.im * b.im, a.re * b.im + a.im * b.re)
}

/// Go's `n / m` for `complex128` (`runtime.complex128div`): Smith's
/// algorithm, then C99's corrections when both parts come out NaN.
pub(crate) fn div(n: Complex, m: Complex) -> Complex {
    let (mut e, mut f);
    if m.re.abs() >= m.im.abs() {
        let ratio = m.im / m.re;
        let denom = m.re + ratio * m.im;
        e = (n.re + n.im * ratio) / denom;
        f = (n.im - n.re * ratio) / denom;
    } else {
        let ratio = m.re / m.im;
        let denom = m.im + ratio * m.re;
        e = (n.re * ratio + n.im) / denom;
        f = (n.im * ratio - n.re) / denom;
    }
    if e.is_nan() && f.is_nan() {
        let (mut a, mut b) = (n.re, n.im);
        let (mut cc, mut d) = (m.re, m.im);
        if m.re == 0.0 && m.im == 0.0 && (!a.is_nan() || !b.is_nan()) {
            e = inf(1).copysign(cc) * a;
            f = inf(1).copysign(cc) * b;
        } else if (a.is_infinite() || b.is_infinite()) && cc.is_finite() && d.is_finite() {
            a = inf2one(a);
            b = inf2one(b);
            e = inf(1) * (a * cc + b * d);
            f = inf(1) * (b * cc - a * d);
        } else if (cc.is_infinite() || d.is_infinite()) && a.is_finite() && b.is_finite() {
            cc = inf2one(cc);
            d = inf2one(d);
            e = 0.0 * (a * cc + b * d);
            f = 0.0 * (b * cc - a * d);
        }
    }
    c(e, f)
}

/// ±1 for an infinity, ±0 otherwise, keeping the sign.
fn inf2one(f: f64) -> f64 {
    (if f.is_infinite() { 1.0_f64 } else { 0.0 }).copysign(f)
}

/// `cmplx.Inf()`.
fn c_inf() -> Complex {
    c(inf(1), inf(1))
}

fn sinhcosh(x: f64) -> (f64, f64) {
    if x.abs() <= 0.5 {
        return (sinh(x), cosh(x));
    }
    let mut e = exp(x);
    let ei = 0.5 / e;
    e *= 0.5;
    (e - ei, e + ei)
}

pub(crate) fn csin(x: Complex) -> Complex {
    let (re, im) = (x.re, x.im);
    if im == 0.0 && (re.is_infinite() || re.is_nan()) {
        return c(nan(), im);
    } else if im.is_infinite() {
        if re == 0.0 {
            return x;
        } else if re.is_infinite() || re.is_nan() {
            return c(nan(), im);
        }
    } else if re == 0.0 && im.is_nan() {
        return x;
    }
    let (s, co) = sincos(re);
    let (sh, ch) = sinhcosh(im);
    c(s * ch, co * sh)
}

pub(crate) fn csinh(x: Complex) -> Complex {
    let (re, im) = (x.re, x.im);
    if re == 0.0 && (im.is_infinite() || im.is_nan()) {
        return c(re, nan());
    } else if re.is_infinite() {
        if im == 0.0 {
            return c(re, im);
        } else if im.is_infinite() || im.is_nan() {
            return c(re, nan());
        }
    } else if im == 0.0 && re.is_nan() {
        return c(nan(), im);
    }
    let (s, co) = sincos(im);
    let (sh, ch) = sinhcosh(re);
    c(co * sh, s * ch)
}

pub(crate) fn ccos(x: Complex) -> Complex {
    let (re, im) = (x.re, x.im);
    if im == 0.0 && (re.is_infinite() || re.is_nan()) {
        return c(nan(), -im * 0.0_f64.copysign(re));
    } else if im.is_infinite() {
        if re == 0.0 {
            return c(inf(1), -re * 0.0_f64.copysign(im));
        } else if re.is_infinite() || re.is_nan() {
            return c(inf(1), nan());
        }
    } else if re == 0.0 && im.is_nan() {
        return c(nan(), 0.0);
    }
    let (s, co) = sincos(re);
    let (sh, ch) = sinhcosh(im);
    c(co * ch, -s * sh)
}

pub(crate) fn ccosh(x: Complex) -> Complex {
    let (re, im) = (x.re, x.im);
    if re == 0.0 && (im.is_infinite() || im.is_nan()) {
        return c(nan(), re * 0.0_f64.copysign(im));
    } else if re.is_infinite() {
        if im == 0.0 {
            return c(inf(1), im * 0.0_f64.copysign(re));
        } else if im.is_infinite() || im.is_nan() {
            return c(inf(1), nan());
        }
    } else if im == 0.0 && re.is_nan() {
        return c(nan(), im);
    }
    let (s, co) = sincos(im);
    let (sh, ch) = sinhcosh(re);
    c(co * ch, s * sh)
}

pub(crate) fn ctan(x: Complex) -> Complex {
    let (re, im) = (x.re, x.im);
    if im.is_infinite() {
        if re.is_infinite() || re.is_nan() {
            return c(0.0_f64.copysign(re), 1.0_f64.copysign(im));
        }
        return c(0.0_f64.copysign(sin(2.0 * re)), 1.0_f64.copysign(im));
    } else if re == 0.0 && im.is_nan() {
        return x;
    }
    let mut d = cos(2.0 * re) + cosh(2.0 * im);
    if d.abs() < 0.25 {
        d = tan_series(x);
    }
    if d == 0.0 {
        return c_inf();
    }
    c(sin(2.0 * re) / d, sinh(2.0 * im) / d)
}

pub(crate) fn ccot(x: Complex) -> Complex {
    let mut d = cosh(2.0 * x.im) - cos(2.0 * x.re);
    if d.abs() < 0.25 {
        d = tan_series(x);
    }
    if d == 0.0 {
        return c_inf();
    }
    c(sin(2.0 * x.re) / d, -sinh(2.0 * x.im) / d)
}

pub(crate) fn clog(x: Complex) -> Complex {
    c(log(hypot(x.re, x.im)), atan2(x.im, x.re))
}

pub(crate) fn clog10(x: Complex) -> Complex {
    /// Go's `math.Log10E` (`1/Ln10`, rounded once).
    const LOG10_E: f64 = std::f64::consts::LOG10_E;
    let z = clog(x);
    c(LOG10_E * z.re, LOG10_E * z.im)
}

/// `x` reduced to (-π/2, π/2] by multiples of π, with Payne–Hanek for
/// |x| ≥ 2^30.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
fn reduce_pi(x: f64) -> f64 {
    const REDUCE_THRESHOLD: f64 = (1u64 << 30) as f64;
    if x.abs() < REDUCE_THRESHOLD {
        const PI1: f64 = 3.141592502593994; // 0x400921fb40000000
        const PI2: f64 = 1.5099578831723193e-07; // 0x3e84442d00000000
        const PI3: f64 = 1.0780605716316238e-14; // 0x3d08469898cc5170
        let mut t = x / std::f64::consts::PI;
        t += 0.5;
        t = crate::go::int::go_int(t) as f64; // the multiple
        return ((x - t * PI1) - t * PI2) - t * PI3;
    }
    const MASK: u64 = 0x7FF;
    const SHIFT: u32 = 64 - 11 - 1;
    const BIAS: i64 = 1023;
    const FRAC_MASK: u64 = (1 << SHIFT) - 1;
    /// 1/π, as bits.
    const M_PI: [u64; 20] = [
        0x0000000000000000,
        0x517cc1b727220a94,
        0xfe13abe8fa9a6ee0,
        0x6db14acc9e21c820,
        0xff28b1d5ef5de2b0,
        0xdb92371d2126e970,
        0x0324977504e8c90e,
        0x7f0ef58e5894d39f,
        0x74411afa975da242,
        0x74ce38135a2fbf20,
        0x9cc8eb1cc1a99cfa,
        0x4e422fc5defc941d,
        0x8ffc4bffef02cc07,
        0xf79788c5ad05368f,
        0xb69b3f6793e584db,
        0xa7a31fb34f2ff516,
        0xba93dd63f5f2f8bd,
        0x9e839cfbc5294975,
        0x35fdafd88fc6ae84,
        0x2b0198237e3db5d5,
    ];
    // Go's shifts by 64 or more give 0.
    let shl = |v: u64, s: u64| {
        u32::try_from(s)
            .ok()
            .and_then(|s| v.checked_shl(s))
            .unwrap_or(0)
    };
    let shr = |v: u64, s: u64| {
        u32::try_from(s)
            .ok()
            .and_then(|s| v.checked_shr(s))
            .unwrap_or(0)
    };
    let m = |i: u64| {
        usize::try_from(i)
            .ok()
            .and_then(|i| M_PI.get(i))
            .copied()
            .unwrap_or(0)
    };

    let mut ix = x.to_bits();
    let exp = ((ix >> SHIFT) & MASK) as i64 - BIAS - i64::from(SHIFT);
    ix &= FRAC_MASK;
    ix |= 1 << SHIFT;
    // x is finite and ≥ 2^30 here, so exp + 64 ≥ 0 and digit + 3 < 20.
    let e64 = (exp + 64) as u64;
    let (digit, bitshift) = (e64 / 64, e64 % 64);
    let z0 = shl(m(digit), bitshift) | shr(m(digit + 1), 64 - bitshift);
    let z1 = shl(m(digit + 1), bitshift) | shr(m(digit + 2), 64 - bitshift);
    let z2 = shl(m(digit + 2), bitshift) | shr(m(digit + 3), 64 - bitshift);
    let z2hi = ((u128::from(z2) * u128::from(ix)) >> 64) as u64;
    let p1 = u128::from(z1) * u128::from(ix);
    let (z1hi, z1lo) = ((p1 >> 64) as u64, p1 as u64);
    let z0lo = z0.wrapping_mul(ix);
    let (lo, carry) = z1lo.overflowing_add(z2hi);
    let hi = z0lo.wrapping_add(z1hi).wrapping_add(u64::from(carry));
    let lz = u64::from(hi.leading_zeros());
    let e = (BIAS as u64).wrapping_sub(lz + 1);
    let mut hi = shl(hi, lz + 1) | shr(lo, 64 - (lz + 1));
    hi >>= 64 - SHIFT;
    hi |= e << SHIFT;
    let mut x = f64::from_bits(hi);
    if x > 0.5 {
        x -= 1.0;
    }
    std::f64::consts::PI * x
}

/// The Taylor series for `cosh(2y) - cos(2x)`, where the closed form
/// cancels.
fn tan_series(z: Complex) -> f64 {
    const MACHEP: f64 = 1.0 / 9007199254740992.0; // 2^-53
    let mut x = (2.0 * z.re).abs();
    let mut y = (2.0 * z.im).abs();
    x = reduce_pi(x);
    x *= x;
    y *= y;
    let (mut x2, mut y2, mut f, mut rn, mut d) = (1.0, 1.0, 1.0, 0.0, 0.0);
    loop {
        rn += 1.0;
        f *= rn;
        rn += 1.0;
        f *= rn;
        x2 *= x;
        y2 *= y;
        let mut t = y2 + x2;
        t /= f;
        d += t;

        rn += 1.0;
        f *= rn;
        rn += 1.0;
        f *= rn;
        x2 *= x;
        y2 *= y;
        t = y2 - x2;
        t /= f;
        d += t;
        // Go's !(|t/d| > MACHEP): NaN stops too.
        if (t / d).abs().is_nan() || (t / d).abs() <= MACHEP {
            break d;
        }
    }
}
