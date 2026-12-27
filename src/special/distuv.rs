//! The gonum `stat/distuv` methods xlib calls, as functions of the
//! distribution's parameters (gonum's struct fields).

use super::mathext::{gamma_inc_reg, gamma_inc_reg_inv, inv_reg_inc_beta, lbeta, reg_inc_beta};
use crate::go::math::{exp, log};
use crate::{Error, Result};

/// distuv's `badPercentile` panic, for a quantile outside [0, 1].
fn check_percentile(p: f64) -> Result<()> {
    if p < 0.0 || p > 1.0 {
        return Err(Error::go_panic("distuv: percentile out of bounds"));
    }
    Ok(())
}

/// `distuv.Beta{Alpha, Beta}.CDF(x)`.
pub(crate) fn beta_cdf(alpha: f64, beta: f64, x: f64) -> Result<f64> {
    if x <= 0.0 {
        return Ok(0.0);
    }
    if x >= 1.0 {
        return Ok(1.0);
    }
    reg_inc_beta(alpha, beta, x)
}

/// `distuv.Beta{Alpha, Beta}.Quantile(p)`.
pub(crate) fn beta_quantile(alpha: f64, beta: f64, p: f64) -> Result<f64> {
    check_percentile(p)?;
    inv_reg_inc_beta(alpha, beta, p)
}

/// `distuv.ChiSquared{K}.CDF(x)`.
pub(crate) fn chi_squared_cdf(k: f64, x: f64) -> Result<f64> {
    gamma_inc_reg(k / 2.0, x / 2.0)
}

/// `distuv.F{D1, D2}.CDF(x)`.
pub(crate) fn f_cdf(d1: f64, d2: f64, x: f64) -> Result<f64> {
    reg_inc_beta(d1 / 2.0, d2 / 2.0, d1 * x / (d1 * x + d2))
}

/// `distuv.F{D1, D2}.Prob(x)`: `exp(LogProb(x))`.
pub(crate) fn f_prob(d1: f64, d2: f64, x: f64) -> f64 {
    let log_prob = 0.5 * (d1 * log(d1 * x) + d2 * log(d2) - (d1 + d2) * log(d1 * x + d2))
        - log(x)
        - lbeta(d1 / 2.0, d2 / 2.0);
    exp(log_prob)
}

/// `distuv.F{D1, D2}.Quantile(p)`.
pub(crate) fn f_quantile(d1: f64, d2: f64, p: f64) -> Result<f64> {
    check_percentile(p)?;
    let y = inv_reg_inc_beta(0.5 * d1, 0.5 * d2, p)?;
    Ok(d2 * y / (d1 * (1.0 - y)))
}

/// `distuv.Gamma{Alpha, Beta}.CDF(x)`, where `Beta` is the rate.
pub(crate) fn gamma_cdf(alpha: f64, rate: f64, x: f64) -> Result<f64> {
    if x < 0.0 {
        return Ok(0.0);
    }
    gamma_inc_reg(alpha, rate * x)
}

/// `distuv.Gamma{Alpha, Beta}.Quantile(p)`, where `Beta` is the rate.
pub(crate) fn gamma_quantile(alpha: f64, rate: f64, p: f64) -> Result<f64> {
    check_percentile(p)?;
    Ok(gamma_inc_reg_inv(alpha, p)? / rate)
}

/// `distuv.StudentsT{Nu, Mu, Sigma}.CDF(x)`.
pub(crate) fn students_t_cdf(nu: f64, mu: f64, sigma: f64, x: f64) -> Result<f64> {
    let y = (x - mu) / sigma;
    if y == 0.0 {
        return Ok(0.5);
    }
    let t = nu / (y * y + nu);
    if y > 0.0 {
        return Ok(1.0 - 0.5 * reg_inc_beta(0.5 * nu, 0.5, t)?);
    }
    Ok(0.5 * reg_inc_beta(nu / 2.0, 0.5, t)?)
}

/// `distuv.StudentsT{Nu, Mu, Sigma}.Quantile(p)`.
pub(crate) fn students_t_quantile(nu: f64, mu: f64, sigma: f64, p: f64) -> Result<f64> {
    check_percentile(p)?;
    if p == 0.5 {
        return Ok(mu);
    }
    let y = if p > 0.5 {
        let t = inv_reg_inc_beta(nu / 2.0, 0.5, 2.0 * (1.0 - p))?;
        (nu * (1.0 - t) / t).sqrt()
    } else {
        let t = inv_reg_inc_beta(nu / 2.0, 0.5, 2.0 * p)?;
        -(nu * (1.0 - t) / t).sqrt()
    };
    Ok(y * sigma + mu)
}
