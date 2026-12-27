//! Go `statistics/distribution_beta.go`.

use crate::go::math::{gamma, pow};
use crate::special::{beta_cdf, beta_quantile};
use crate::{Error, Result};

/// Go `statistics.BetaDist`. BetaDist returns the beta distribution.
///
/// Go signature: `func BetaDist(x, alpha, beta float64, cummulative bool, A, B float64) (float64, error)`
///
/// The density is xlib's own (`Γ(α)Γ(β)/Γ(α+β)`, so it overflows past
/// α + β ≈ 171); the CDF is gonum's `distuv.Beta`.
pub fn beta_dist(x: f64, alpha: f64, beta: f64, cummulative: bool, a: f64, b: f64) -> Result<f64> {
    if alpha <= 0.0 || beta <= 0.0 || x < a || x > b || a == b {
        return Err(Error::invalid_input());
    }
    let transformed_x = (x - a) / (b - a);
    if cummulative {
        return beta_cdf(alpha, beta, transformed_x);
    }
    Ok(beta_pdf(transformed_x, alpha, beta) / (b - a))
}

/// Go `statistics.BetaInv`. BetaInv returns the inverse of the beta cumulative probability density function (CDF) for a specified probability and beta distribution.
///
/// Go signature: `func BetaInv(probability, alpha, beta, A, B float64) (float64, error)`
///
/// xlib doesn't check `a < b`: the quantile is just scaled to [a, b].
pub fn beta_inv(probability: f64, alpha: f64, beta: f64, a: f64, b: f64) -> Result<f64> {
    if alpha <= 0.0 || beta <= 0.0 || probability < 0.0 || probability > 1.0 || a == b {
        return Err(Error::invalid_input());
    }
    let inv = beta_quantile(alpha, beta, probability)?;
    Ok(inv * (b - a) + a)
}

/// xlib's `betaPDF`.
fn beta_pdf(x: f64, alpha: f64, beta: f64) -> f64 {
    let beta_func = gamma(alpha) * gamma(beta) / gamma(alpha + beta);
    let numerator = pow(x, alpha - 1.0) * pow(1.0 - x, beta - 1.0);
    numerator / beta_func
}
