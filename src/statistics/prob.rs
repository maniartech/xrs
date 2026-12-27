//! Go `statistics/prob.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.Prob`. Prob returns the probability that an event will occur.
///
/// Go signature: `func Prob(X_range, Prob_range []float64, Lower_limit float64, Upper_limit ...float64) (float64, error)`
pub fn prob(
    x_range: &[f64],
    prob_range: &[f64],
    lower_limit: f64,
    upper_limit: &[f64],
) -> Result<f64> {
    Err(Error::not_ported("statistics.Prob"))
}
