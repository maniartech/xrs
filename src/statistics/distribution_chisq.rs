//! Go `statistics/distribution_chisq.go`.

use crate::go::math::{exp, gamma, pow};
use crate::internal::utils::ignore_err;
use crate::special::chi_squared_cdf;
use crate::{Error, Result};

/// Go `statistics.ChiSqDist`. ChiSqDist returns the probability of the chi-squared distribution.
///
/// Go signature: `func ChiSqDist(x, deg float64, cumulative bool) (float64, error)`
///
/// The density is xlib's own; the CDF is gonum's `distuv.ChiSquared`.
pub fn chi_sq_dist(x: f64, deg: f64, cumulative: bool) -> Result<f64> {
    if x < 0.0 || deg < 1.0 || deg > 1e11 {
        return Err(Error::invalid_input());
    }
    let k = deg / 2.0;
    if cumulative {
        return chi_squared_cdf(deg, x);
    }
    Ok((1.0 / (pow(2.0, k) * gamma(k))) * pow(x, k - 1.0) * exp(-x / 2.0))
}

/// Go `statistics.ChiSqDistRT`. ChiSqRT returns the right-tailed probability of the chi-squared distribution.
///
/// Go signature: `func ChiSqDistRT(x, deg float64) (float64, error)`
pub fn chi_sq_dist_rt(x: f64, deg: f64) -> Result<f64> {
    let output = chi_sq_dist(x, deg, true)?;
    Ok(1.0 - output)
}

/// Go `statistics.ChiSqInv`. ChiSqInv returns the inverse of the chi-squared cumulative distribution.
///
/// Go signature: `func ChiSqInv(probability, deg float64) (float64, error)`
///
/// Bisection on [0, 100] for 50 steps, as xlib does: answers above 100 come
/// out as about 100. For `deg` below 1, `ChiSqDist` fails, the CDF reads 0,
/// and the answer is 100.
pub fn chi_sq_inv(probability: f64, deg: f64) -> Result<f64> {
    if probability < 0.0 || probability > 1.0 || deg <= 0.0 {
        return Err(Error::invalid_input());
    }
    let (mut left, mut right) = (0.0, 100.0);
    for _ in 0..50 {
        let mid = (left + right) / 2.0;
        let cdf = ignore_err(chi_sq_dist(mid, deg, true))?;
        if (cdf - probability).abs() < 1e-15 {
            return Ok(mid);
        }
        if cdf < probability {
            left = mid;
        } else {
            right = mid;
        }
    }
    Ok((left + right) / 2.0)
}

/// Go `statistics.ChiSqTest`. ChiSqTest returns the test for independence.
///
/// Go signature: `func ChiSqTest(actual, expected [][]float64) (float64, error)`
///
/// Twice the chi-squared *density* at the statistic, as xlib computes it (not
/// Excel's right-tail probability). Rows of `expected` shorter than
/// `actual`'s are Go's index panic.
pub fn chi_sq_test(actual: &[&[f64]], expected: &[&[f64]]) -> Result<f64> {
    if actual.len() != expected.len() {
        return Err(Error::invalid_input());
    }
    let cell = |i: usize, j: usize| -> Result<f64> {
        let row = expected.get(i).copied().unwrap_or(&[]);
        row.get(j).copied().ok_or_else(|| {
            Error::go_panic(&format!(
                "runtime error: index out of range [{j}] with length {}",
                row.len()
            ))
        })
    };
    let (mut sum_actual, mut sum_expected) = (0.0, 0.0);
    for (i, row) in actual.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            sum_actual += v;
            sum_expected += cell(i, j)?;
        }
    }
    if sum_actual == 0.0 || sum_expected == 0.0 {
        return Err(Error::divide_by_zero());
    }
    let mut chi_sq = 0.0;
    for (i, row) in actual.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let e = cell(i, j)?;
            let num = v - e;
            chi_sq += (num * num) / e;
        }
    }
    let rows = i64::try_from(actual.len()).unwrap_or(i64::MAX);
    let cols = i64::try_from(actual.first().map_or(0, |r| r.len())).unwrap_or(i64::MAX);
    #[allow(clippy::cast_precision_loss)] // Go's float64(deg)
    let deg = ((rows - 1) * (cols - 1)) as f64;
    let output = ignore_err(chi_sq_dist(chi_sq, deg, false))?;
    Ok(output * 2.0)
}
