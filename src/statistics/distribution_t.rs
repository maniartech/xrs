//! Go `statistics/distribution_t.go`.

use std::f64::consts::PI;

use crate::go::math::{gamma, pow};
use crate::special::{students_t_cdf, students_t_quantile};
use crate::{Error, Result};

/// Go `statistics.TDist`. TDist returns the left-tailed Student's t-distribution.
///
/// Go signature: `func TDist(x, degFreedom float64, cumulative bool) (float64, error)`
///
/// The density is xlib's own; the CDF is gonum's `distuv.StudentsT`.
pub fn t_dist(x: f64, deg_freedom: f64, cumulative: bool) -> Result<f64> {
    if deg_freedom < 1.0 {
        return Err(Error::invalid_input());
    }
    let common =
        gamma((deg_freedom + 1.0) / 2.0) / ((deg_freedom * PI).sqrt() * gamma(deg_freedom / 2.0));
    let power = -(deg_freedom + 1.0) / 2.0;
    if cumulative {
        return students_t_cdf(deg_freedom, 0.0, 1.0, x);
    }
    Ok(common * pow(1.0 + x * x / deg_freedom, power))
}

/// Go `statistics.TDist2T`. TDist2T The Student's t-distribution is used in the hypothesis testing of small sample data sets.
///
/// Go signature: `func TDist2T(x, degFreedom float64) (float64, error)`
///
/// `2·(1 − CDF(x))`, as xlib computes it: negative `x` gives more than 1.
pub fn t_dist2t(x: f64, deg_freedom: f64) -> Result<f64> {
    if deg_freedom < 1.0 {
        return Err(Error::invalid_input());
    }
    let cdf = students_t_cdf(deg_freedom, 0.0, 1.0, x)?;
    Ok(2.0 * (1.0 - cdf))
}

/// Go `statistics.TDistRT`. TDistRT returns the right-tailed probability of the Student's t-distribution.
///
/// Go signature: `func TDistRT(x, degFreedom float64) (float64, error)`
pub fn t_dist_rt(x: f64, deg_freedom: f64) -> Result<f64> {
    if deg_freedom < 1.0 {
        return Err(Error::invalid_input());
    }
    let output = crate::internal::utils::ignore_err(t_dist(x, deg_freedom, true))?;
    Ok(1.0 - output)
}

/// Go `statistics.TInv`. TInv returns the inverse of the Student's t-distribution.
///
/// Go signature: `func TInv(x, degFreedom float64) (float64, error)`
///
/// The left-tailed inverse, gonum's `distuv.StudentsT` quantile.
pub fn t_inv(x: f64, deg_freedom: f64) -> Result<f64> {
    if x < 0.0 || x > 1.0 || deg_freedom < 1.0 {
        return Err(Error::invalid_input());
    }
    students_t_quantile(deg_freedom, 0.0, 1.0, x)
}
