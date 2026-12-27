//! Go `math/pow.go` and `pow10.go`.

use super::bits::{frexp, inf, is_inf, ldexp, modf, nan};
use super::exp::{exp, log};

/// Go `isOddInt`.
fn is_odd_int(x: f64) -> bool {
    if x.abs() >= (1_u64 << 53) as f64 {
        return false;
    }
    let (xi, xf) = modf(x);
    #[allow(clippy::cast_possible_truncation)] // |xi| < 2^53
    let odd = (xi as i64) & 1 == 1;
    xf == 0.0 && odd
}

/// Go `math.Pow`.
pub(crate) fn pow(x: f64, y: f64) -> f64 {
    if y == 0.0 || x == 1.0 {
        return 1.0;
    }
    if y == 1.0 {
        return x;
    }
    if x.is_nan() || y.is_nan() {
        return nan();
    }
    if x == 0.0 {
        if y < 0.0 {
            return if x.is_sign_negative() && is_odd_int(y) {
                inf(-1)
            } else {
                inf(1)
            };
        }
        if y > 0.0 {
            return if x.is_sign_negative() && is_odd_int(y) {
                x
            } else {
                0.0
            };
        }
    } else if is_inf(y, 0) {
        if x == -1.0 {
            return 1.0;
        }
        return if (x.abs() < 1.0) == is_inf(y, 1) {
            0.0
        } else {
            inf(1)
        };
    } else if is_inf(x, 0) {
        if is_inf(x, -1) {
            return pow(1.0 / x, -y); // Pow(-0, -y)
        }
        if y < 0.0 {
            return 0.0;
        }
        if y > 0.0 {
            return inf(1);
        }
    } else if y == 0.5 {
        return x.sqrt();
    } else if y == -0.5 {
        return 1.0 / x.sqrt();
    }

    let (mut yi, mut yf) = modf(y.abs());
    if yf != 0.0 && x < 0.0 {
        return nan();
    }
    if yi >= 9_223_372_036_854_775_808.0 {
        // yi is a large even int: the result is ±0, 1 or ±Inf.
        if x == -1.0 {
            return 1.0;
        }
        return if (x.abs() < 1.0) == (y > 0.0) {
            0.0
        } else {
            inf(1)
        };
    }

    // ans = a1 × 2^ae
    let mut a1 = 1.0;
    let mut ae: i64 = 0;
    // ans *= x^yf
    if yf != 0.0 {
        if yf > 0.5 {
            yf -= 1.0;
            yi += 1.0;
        }
        a1 = exp(yf * log(x));
    }
    // ans *= x^yi, by repeated squaring.
    let (mut x1, mut xe) = frexp(x);
    #[allow(clippy::cast_possible_truncation)] // 0 <= yi <= 2^63, as Go's int64(yi)
    let mut i = yi as i64;
    while i != 0 {
        if !(-(1 << 12)..=(1 << 12)).contains(&xe) {
            // Catastrophic overflow; Ldexp will give the right answer.
            ae += xe;
            break;
        }
        if i & 1 == 1 {
            a1 *= x1;
            ae += xe;
        }
        x1 *= x1;
        xe <<= 1;
        if x1 < 0.5 {
            x1 += x1;
            xe -= 1;
        }
        i >>= 1;
    }
    // ans = a1 × 2^ae; if y < 0 { ans = 1 / ans }, without overflowing ae.
    if y < 0.0 {
        a1 = 1.0 / a1;
        ae = -ae;
    }
    ldexp(a1, ae)
}

const POW10TAB: [f64; 32] = [
    1e00, 1e01, 1e02, 1e03, 1e04, 1e05, 1e06, 1e07, 1e08, 1e09, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15,
    1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22, 1e23, 1e24, 1e25, 1e26, 1e27, 1e28, 1e29, 1e30, 1e31,
];
const POW10POSTAB32: [f64; 10] = [
    1e00, 1e32, 1e64, 1e96, 1e128, 1e160, 1e192, 1e224, 1e256, 1e288,
];
const POW10NEGTAB32: [f64; 11] = [
    1e-00, 1e-32, 1e-64, 1e-96, 1e-128, 1e-160, 1e-192, 1e-224, 1e-256, 1e-288, 1e-320,
];

/// Go `math.Pow10(n)`: 10^n from tables.
pub(crate) fn pow10(n: i64) -> f64 {
    let table = |t: &[f64], i: i64| {
        usize::try_from(i)
            .ok()
            .and_then(|i| t.get(i))
            .copied()
            .unwrap_or(0.0)
    };
    if (0..=308).contains(&n) {
        return table(&POW10POSTAB32, n / 32) * table(&POW10TAB, n % 32);
    }
    if (-323..0).contains(&n) {
        return table(&POW10NEGTAB32, -n / 32) / table(&POW10TAB, -n % 32);
    }
    if n > 0 { inf(1) } else { 0.0 }
}
