//! Go `engineering/bessel_func.go`.

use crate::Result;
use crate::go::math::{gamma, jn, nan, pow, yn};

/// Go `engineering.BesselI`. BesselI computes the modified Bessel function of the first kind I\_n(x).
///
/// Go signature: `func BesselI(x float64, n float64) float64`
///
/// xlib's own series, `Σ (x/2)^(n+2k) / (k! Γ(n+k+1))`, for up to 200
/// terms; NaN when `n` is negative.
pub fn bessel_i(x: f64, n: f64) -> Result<f64> {
    if n < 0.0 {
        return Ok(nan());
    }
    const MAX_ITER: f64 = 200.0;
    const TOL: f64 = 1e-15;
    let mut sum = 0.0;
    let mut k = 0.0;
    while k < MAX_ITER {
        let num = pow(x / 2.0, n + 2.0 * k);
        let den = gamma(k + 1.0) * gamma(n + k + 1.0);
        let term = num / den;
        sum += term;
        if term.abs() < sum.abs() * TOL {
            break;
        }
        k += 1.0;
    }
    Ok(sum)
}

/// Go `engineering.BesselJ`. BesselJ computes the Bessel function of the first kind J\_n(x) for integer n.
///
/// Go signature: `func BesselJ(x float64, n int) float64`
///
/// Go's `math.Jn(n, x)`.
pub fn bessel_j(x: f64, n: i64) -> Result<f64> {
    Ok(jn(n, x))
}

/// Go `engineering.BesselY`. BesselY computes the Bessel function of the second kind Y\_n(x) (also known as the Neumann function).
///
/// Go signature: `func BesselY(x float64, n int) float64`
///
/// Go's `math.Yn(n, x)`; NaN when `n` is negative.
pub fn bessel_y(x: f64, n: i64) -> Result<f64> {
    if n < 0 {
        return Ok(nan());
    }
    Ok(yn(n, x))
}
