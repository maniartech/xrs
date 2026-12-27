//! Go `statistics/prob.go`.

use crate::{Error, Result};

/// Go `statistics.Prob`. Prob returns the probability that an event will occur.
///
/// Go signature: `func Prob(X_range, Prob_range []float64, Lower_limit float64, Upper_limit ...float64) (float64, error)`
///
/// `upper_limit` is Go's variadic argument: only its first value is used,
/// and without one the upper limit is `lower_limit`. The probabilities must
/// each be in [0, 1] and sum to 1 within 1e-9.
pub fn prob(
    x_range: &[f64],
    prob_range: &[f64],
    lower_limit: f64,
    upper_limit: &[f64],
) -> Result<f64> {
    let mut upper = lower_limit;
    if x_range.len() != prob_range.len() {
        return Err(Error::invalid_input());
    }
    if let Some(&u) = upper_limit.first() {
        upper = u;
        if lower_limit > upper {
            return Err(Error::invalid_input());
        }
    }
    let mut sum = 0.0;
    for &v in prob_range {
        if v < 0.0 || v > 1.0 {
            return Err(Error::invalid_input());
        }
        sum += v;
    }
    if (sum - 1.0).abs() > 1e-9 {
        return Err(Error::invalid_input());
    }
    let mut probability = 0.0;
    for (v, p) in x_range.iter().zip(prob_range) {
        if *v >= lower_limit && *v <= upper {
            probability += p;
        }
    }
    Ok(probability)
}
