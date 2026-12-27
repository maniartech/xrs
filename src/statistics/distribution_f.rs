//! Go `statistics/distribution_f.go`.

use crate::special::{f_cdf, f_prob, f_quantile};
use crate::{Error, Result};

/// Go `statistics.FDist`. Returns the F probability distribution.
///
/// Go signature: `func FDist(x, degFreedom1, degFreedom2 float64, cumulative bool) (float64, error)`
///
/// gonum's `distuv.F` CDF or density.
pub fn f_dist(x: f64, deg_freedom1: f64, deg_freedom2: f64, cumulative: bool) -> Result<f64> {
    if x < 0.0 || deg_freedom1 < 1.0 || deg_freedom2 < 1.0 {
        return Err(Error::invalid_input());
    }
    if cumulative {
        return f_cdf(deg_freedom1, deg_freedom2, x);
    }
    Ok(f_prob(deg_freedom1, deg_freedom2, x))
}

/// Go `statistics.FDistRT`. FDistRT returns the F probability distribution.
///
/// Go signature: `func FDistRT(x, degFreedom1, degFreedom2 float64) (float64, error)`
pub fn f_dist_rt(x: f64, deg_freedom1: f64, deg_freedom2: f64) -> Result<f64> {
    let f_dist = f_dist(x, deg_freedom1, deg_freedom2, true)?;
    Ok(1.0 - f_dist)
}

/// Go `statistics.FInv`. FInv returns the inverse of the F cumulative distribution function (CDF).
///
/// Go signature: `func FInv(x, degFreedom1, degFreedom2 float64) (float64, error)`
pub fn f_inv(x: f64, deg_freedom1: f64, deg_freedom2: f64) -> Result<f64> {
    if x < 0.0 || x > 1.0 || deg_freedom1 < 1.0 || deg_freedom2 < 1.0 {
        return Err(Error::invalid_input());
    }
    f_quantile(deg_freedom1, deg_freedom2, x)
}

/// Go `statistics.FInvRT`. FInvRT returns the inverse of the right-tailed F cumulative distribution function (CDF).
///
/// Go signature: `func FInvRT(x, degFreedom1, degFreedom2 float64) (float64, error)`
///
/// `1 - FInv(x)`, as xlib computes it (Excel's is `FInv(1 - x)`).
pub fn f_inv_rt(x: f64, deg_freedom1: f64, deg_freedom2: f64) -> Result<f64> {
    let f_inv = f_inv(x, deg_freedom1, deg_freedom2)?;
    Ok(1.0 - f_inv)
}
