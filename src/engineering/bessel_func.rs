//! Go `engineering/bessel_func.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `engineering.BesselI`. BesselI computes the modified Bessel function of the first kind I\_n(x).
///
/// Go signature: `func BesselI(x float64, n float64) float64`
pub fn bessel_i(x: f64, n: f64) -> Result<f64> {
    Err(Error::not_ported("engineering.BesselI"))
}

/// Go `engineering.BesselJ`. BesselJ computes the Bessel function of the first kind J\_n(x) for integer n.
///
/// Go signature: `func BesselJ(x float64, n int) float64`
pub fn bessel_j(x: f64, n: i64) -> Result<f64> {
    Err(Error::not_ported("engineering.BesselJ"))
}

/// Go `engineering.BesselY`. BesselY computes the Bessel function of the second kind Y\_n(x) (also known as the Neumann function).
///
/// Go signature: `func BesselY(x float64, n int) float64`
pub fn bessel_y(x: f64, n: i64) -> Result<f64> {
    Err(Error::not_ported("engineering.BesselY"))
}
