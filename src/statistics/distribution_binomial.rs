//! Go `statistics/distribution_binomial.go`.

use crate::calc::combin;
use crate::go::math::pow;
use crate::{Error, Result};

/// Go `statistics.BinomDist`. BinomDist calculates the binomial distribution probability for a given number of successes.
///
/// Go signature: `func BinomDist(num, trials, probability float64, cumulative bool) (float64, error)`
///
/// The cumulative form sums terms by the ratio of successive ones, as xlib
/// does (not via the incomplete beta function).
pub fn binom_dist(num: f64, trials: f64, probability: f64, cumulative: bool) -> Result<f64> {
    if trials < 0.0 || num > trials || probability < 0.0 || probability > 1.0 {
        return Err(Error::invalid_input());
    }
    let (n, p) = (trials, probability);
    let q = 1.0 - p;
    if cumulative {
        let mut term = pow(q, n);
        let mut sum = term;
        if q == 0.0 {
            return Ok(if num >= n { 1.0 } else { 0.0 });
        }
        let mut y = 0.0;
        while y < num {
            term *= (n - y) / (y + 1.0) * (p / q);
            sum += term;
            y += 1.0;
        }
        return Ok(sum);
    }
    let comb = combin(n, num).unwrap_or(0.0);
    let term = pow(p, num) * pow(q, n - num);
    Ok(comb * term)
}

/// Go `statistics.BinomDistRange`. BinomDistRange calculates the binomial probability for a range of successes.
///
/// Go signature: `func BinomDistRange(trials, probablity, x1 float64, x2 float64) (float64, error)`
///
/// `x2` of -1 means just `x1`.
pub fn binom_dist_range(trials: f64, probablity: f64, x1: f64, x2: f64) -> Result<f64> {
    if trials < 0.0
        || probablity < 0.0
        || probablity > 1.0
        || x1 > trials
        || (x2 != -1.0 && (x2 >= trials || x2 <= x1))
    {
        return Err(Error::invalid_input());
    }
    if x2 == -1.0 {
        return binom_dist(x1, trials, probablity, false);
    }
    let (n, p) = (trials, probablity);
    let q = 1.0 - p;
    if x1 == x2 {
        return binom_dist(x1, n, p, false);
    }
    let comb = combin(n, x1).unwrap_or(0.0);
    let mut term = comb * pow(p, x1) * pow(q, n - x1);
    let mut sum = term;
    if q == 0.0 {
        if x1 <= n && x2 >= n {
            return Ok(1.0);
        }
        if x1 <= n && x2 < n {
            return Ok(0.0);
        }
    }
    let mut x = x1;
    while x < x2 {
        term *= (n - x) / (x + 1.0) * (p / q);
        sum += term;
        x += 1.0;
    }
    Ok(sum)
}

/// Go `statistics.BinomInv`. BinomInv calculates the inverse of the cumulative binomial distribution.
///
/// Go signature: `func BinomInv(trials, probablity, alpha float64) (float64, error)`
pub fn binom_inv(trials: f64, probablity: f64, alpha: f64) -> Result<f64> {
    if trials < 0.0 || probablity < 0.0 || probablity > 1.0 || alpha < 0.0 || alpha > 1.0 {
        return Err(Error::invalid_input());
    }
    if alpha == 1.0 {
        return Ok(trials);
    }
    if alpha == 0.0 {
        return Ok(0.0);
    }
    let (n, p) = (trials, probablity);
    let q = 1.0 - p;
    if q == 0.0 {
        return Ok(n);
    }
    let mut term = pow(q, n);
    let mut cdf = term;
    if cdf >= alpha {
        return Ok(0.0);
    }
    let mut k = 0.0;
    while k < n {
        term *= (n - k) / (k + 1.0) * (p / q);
        cdf += term;
        if cdf >= alpha {
            return Ok(k + 1.0);
        }
        k += 1.0;
    }
    Ok(n)
}

/// Go `statistics.NegBinomDist`. NegBinomDist returns the negative binomial distribution.
///
/// Go signature: `func NegBinomDist(x, r, p float64, cumulative bool) (float64, error)`
pub fn neg_binom_dist(x: f64, r: f64, p: f64, cumulative: bool) -> Result<f64> {
    if p < 0.0 || p > 1.0 {
        return Err(Error::invalid_input());
    }
    if r < 0.0 || x < 1.0 {
        return Err(Error::invalid_input());
    }
    let mut i = if cumulative { 0.0 } else { x };
    let mut probablity_power = 1.0;
    let mut j = 0.0;
    while j < r {
        probablity_power *= p;
        j += 1.0;
    }
    let mut sum = 0.0;
    while i <= x {
        let combin_val = combin(i + r - 1.0, r - 1.0).unwrap_or(0.0);
        let failure_probablity = 1.0 - p;
        let mut f_probablity_power = 1.0;
        let mut j = 0.0;
        while j < i {
            f_probablity_power *= failure_probablity;
            j += 1.0;
        }
        sum += combin_val * probablity_power * f_probablity_power;
        i += 1.0;
    }
    Ok(sum)
}
