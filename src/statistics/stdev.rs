//! Go `statistics/stdev.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `statistics.StdevA`. StdevA returns the sample standard deviation of a slice of any values.
///
/// Go signature: `func StdevA(x []any) float64`
pub fn stdev_a(x: &[Value]) -> Result<f64> {
    Err(Error::not_ported("statistics.StdevA"))
}

/// Go `statistics.StdevP`. StdevP returns the population standard deviation of a slice of float64 values.
///
/// Go signature: `func StdevP(x []float64) float64`
pub fn stdev_p(x: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.StdevP"))
}

/// Go `statistics.StdevPA`. StdevPA returns the population standard deviation of a slice of any values.
///
/// Go signature: `func StdevPA(x []any) float64`
pub fn stdev_pa(x: &[Value]) -> Result<f64> {
    Err(Error::not_ported("statistics.StdevPA"))
}

/// Go `statistics.StdevS`. StdevS returns the sample standard deviation of a slice of float64 values.
///
/// Go signature: `func StdevS(x []float64) float64`
pub fn stdev_s(x: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.StdevS"))
}
