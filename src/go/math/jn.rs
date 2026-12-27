//! Go `math/jn.go` (FreeBSD's `e_jn.c`): Bessel functions of order n.

#![allow(clippy::cast_precision_loss)] // Go's float64(n), float64(i+i)

use super::bits::{is_inf, nan};
use super::exp::log;
use super::j0::{ONE_OVER_SQRT_PI, j0, y0};
use super::j1::{j1, y1};
use super::trig::sincos;

/// 2^302.
const TWO302: f64 = f64::from_bits((1023 + 302) << 52);

/// Go `math.Jn(n, x)`. Go's `int` wraps, hence the wrapping arithmetic.
pub(crate) fn jn(n: i64, x: f64) -> f64 {
    const TWO_M29: f64 = 1.0 / (1_u64 << 29) as f64;
    if x.is_nan() {
        return x;
    }
    if x.is_infinite() {
        return 0.0;
    }
    if n == 0 {
        return j0(x);
    }
    if x == 0.0 {
        return 0.0;
    }
    let (mut n, mut x) = (n, x);
    if n < 0 {
        (n, x) = (n.wrapping_neg(), -x);
    }
    if n == 1 {
        return j1(x);
    }
    let mut sign = false;
    if x < 0.0 {
        x = -x;
        if n & 1 == 1 {
            sign = true; // odd n and negative x
        }
    }
    let mut b;
    if n as f64 <= x {
        // Safe to use J(n+1, x) = 2n/x J(n, x) − J(n−1, x).
        if x >= TWO302 {
            let (s, c) = sincos(x);
            let temp = match n & 3 {
                0 => c + s,
                1 => -c + s,
                2 => -c - s,
                _ => c - s,
            };
            b = ONE_OVER_SQRT_PI * temp / x.sqrt();
        } else {
            b = j1(x);
            let mut a = j0(x);
            let mut i: i64 = 1;
            while i < n {
                (a, b) = (b, b * (i.wrapping_add(i) as f64 / x) - a); // avoid underflow
                i += 1;
            }
        }
    } else if x < TWO_M29 {
        // x is tiny: return the first Taylor term, (x/2)^n / n!.
        if n > 33 {
            b = 0.0; // underflow
        } else {
            let temp = x * 0.5;
            b = temp;
            let mut a = 1.0;
            for i in 2..=n {
                a *= i as f64; // a = n!
                b *= temp; // b = (x/2)^n
            }
            b /= a;
        }
    } else {
        // Use backward recurrence, starting from a continued fraction.
        let w = n.wrapping_add(n) as f64 / x;
        let h = 2.0 / x;
        let mut q0 = w;
        let mut z = w + h;
        let mut q1 = w * z - 1.0;
        let mut k: i64 = 1;
        while q1 < 1e9 {
            k += 1;
            z += h;
            (q0, q1) = (q1, z * q1 - q0);
        }
        let m = n.wrapping_add(n);
        let mut t = 0.0;
        let mut i = n.wrapping_add(k).wrapping_mul(2);
        while i >= m {
            t = 1.0 / (i as f64 / x - t);
            i = i.wrapping_sub(2);
        }
        let mut a = t;
        b = 1.0;
        let mut tmp = n as f64;
        let v = 2.0 / x;
        tmp *= log((v * tmp).abs());
        if tmp < 7.097_827_128_933_839_730_96e2 {
            let mut i = n - 1;
            while i > 0 {
                let di = i.wrapping_add(i) as f64;
                (a, b) = (b, b * di / x - a);
                i -= 1;
            }
        } else {
            let mut i = n - 1;
            while i > 0 {
                let di = i.wrapping_add(i) as f64;
                (a, b) = (b, b * di / x - a);
                // Scale b to avoid a spurious overflow.
                if b > 1e100 {
                    a /= b;
                    t /= b;
                    b = 1.0;
                }
                i -= 1;
            }
        }
        b = t * j0(x) / b;
    }
    if sign { -b } else { b }
}

/// Go `math.Yn(n, x)`.
pub(crate) fn yn(n: i64, x: f64) -> f64 {
    if x < 0.0 || x.is_nan() {
        return nan();
    }
    if x == f64::INFINITY {
        return 0.0;
    }
    if n == 0 {
        return y0(x);
    }
    if x == 0.0 {
        if n < 0 && n & 1 == 1 {
            return f64::INFINITY;
        }
        return f64::NEG_INFINITY;
    }
    let mut n = n;
    let mut sign = false;
    if n < 0 {
        n = n.wrapping_neg();
        if n & 1 == 1 {
            sign = true; // n < 0 and |n| odd
        }
    }
    if n == 1 {
        return if sign { -y1(x) } else { y1(x) };
    }
    let b = if x >= TWO302 {
        let (s, c) = sincos(x);
        let temp = match n & 3 {
            0 => s - c,
            1 => -s - c,
            2 => -s + c,
            _ => s + c,
        };
        ONE_OVER_SQRT_PI * temp / x.sqrt()
    } else {
        let mut a = y0(x);
        let mut b = y1(x);
        let mut i: i64 = 1;
        while i < n && !is_inf(b, -1) {
            (a, b) = (b, (i.wrapping_add(i) as f64 / x) * b - a);
            i += 1;
        }
        b
    };
    if sign { -b } else { b }
}
