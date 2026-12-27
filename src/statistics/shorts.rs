//! Go `statistics/shorts.go`.

// Go's float64(len) and float64(int): lengths and counts.
#![allow(clippy::cast_precision_loss)]

use super::average::sum;
use super::distribution_func::norm_s_dist;
use super::stdev::stdev_s;
use crate::go::int::go_int;
use crate::go::math::{exp, gamma as go_gamma, lgamma, pow};
use crate::internal::utils;
use crate::{Error, ErrorCode, Result};

/// Go `statistics.Correl`. Correl returns the correlation coefficient between two arrays.
///
/// Go signature: `func Correl(x, y []float64) (float64, error)`
///
/// `invalid-input` for no points (unlike [`pearson`], which gives NaN).
pub fn correl(x: &[f64], y: &[f64]) -> Result<f64> {
    if x.is_empty() || x.len() != y.len() {
        return Err(Error::invalid_input());
    }
    Ok(pearson_of(x, y))
}

/// Go `statistics.CovarianceP`. CovarianceP returns the population covariance between two arrays.
///
/// Go signature: `func CovarianceP(x, y []float64) (float64, error)`
pub fn covariance_p(x: &[f64], y: &[f64]) -> Result<f64> {
    let l = x.len();
    if l != y.len() || l == 0 {
        return Err(Error::invalid_input());
    }
    let (x_d, y_d) = means(x, y);
    Ok(x.iter()
        .zip(y)
        .fold(0.0, |s, (a, b)| s + (a - x_d) * (b - y_d))
        / l as f64)
}

/// Go `statistics.CovarianceS`. CovarianceS returns the sample covariance between two arrays.
///
/// Go signature: `func CovarianceS(x, y []float64) (float64, error)`
pub fn covariance_s(x: &[f64], y: &[f64]) -> Result<f64> {
    same_len(x, y)?;
    let (x_d, y_d) = means(x, y);
    let n = x
        .iter()
        .zip(y)
        .fold(0.0, |s, (a, b)| s + (a - x_d) * (b - y_d));
    Ok(n / (x.len() as f64 - 1.0))
}

/// Go `statistics.DevSQ`. DevSQ returns the sum of squares of deviations of the given values.
///
/// Go signature: `func DevSQ(x []float64) float64`
pub fn dev_sq(x: &[f64]) -> Result<f64> {
    let x_d = sum(x) / x.len() as f64;
    Ok(x.iter().fold(0.0, |s, v| s + (v - x_d) * (v - x_d)))
}

/// Go `statistics.Fisher`. Fisher returns the Fisher transformation of x.
///
/// Go signature: `func Fisher(x float64) (float64, error)`
///
/// `invalid-input` outside (-1, 1); NaN gets through and gives NaN.
pub fn fisher(x: f64) -> Result<f64> {
    if x <= -1.0 || x >= 1.0 {
        return Err(Error::invalid_input());
    }
    Ok(0.5 * crate::calc::ln((1.0 + x) / (1.0 - x))?)
}

/// Go `statistics.FisherInv`. FisherInv returns the inverse Fisher transformation of y.
///
/// Go signature: `func FisherInv(y float64) float64`
pub fn fisher_inv(y: f64) -> Result<f64> {
    let val = exp(y * 2.0);
    Ok((val - 1.0) / (val + 1.0))
}

/// Go `statistics.Forecast`. Forecast returns a future value along a linear trend.
///
/// Go signature: `func Forecast(b float64, y, x []float64) (float64, error)`
pub fn forecast(b: f64, y: &[f64], x: &[f64]) -> Result<f64> {
    same_len(y, x)?;
    let intercept = intercept(y, x).unwrap_or(0.0);
    let slope = slope(y, x).unwrap_or(0.0);
    Ok(intercept + slope * b)
}

/// Go `statistics.ForecastLinear`. ForecastLinear returns a future value along a linear trend (alias for Forecast).
///
/// Go signature: `func ForecastLinear(b float64, y, x []float64) (float64, error)`
pub fn forecast_linear(b: f64, y: &[f64], x: &[f64]) -> Result<f64> {
    forecast(b, y, x)
}

/// Go `statistics.Gamma`. Gamma returns the gamma function value for x.
///
/// Go signature: `func Gamma(x float64) (float64, error)`
///
/// `invalid-input` at 0 and the negative integers (Go's `math.Gamma` otherwise).
pub fn gamma(x: f64) -> Result<f64> {
    gamma_pole(x)?;
    Ok(go_gamma(x))
}

/// Go `statistics.GammaLn`. GammaLn returns the natural logarithm of the absolute value of the gamma function for x.
///
/// Go signature: `func GammaLn(x float64) (float64, error)`
///
/// `ln|Γ(x)|` times the sign of `Γ(x)`, as xlib computes it.
pub fn gamma_ln(x: f64) -> Result<f64> {
    gamma_pole(x)?;
    let (output, sign) = lgamma(x);
    Ok(output * f64::from(sign))
}

/// Go `statistics.GammaLnPrecise`. GammaLnPrecise returns the precise natural logarithm of the absolute value of the gamma function for x.
///
/// Go signature: `func GammaLnPrecise(x float64) (float64, error)`
///
/// The same as [`gamma_ln`].
pub fn gamma_ln_precise(x: f64) -> Result<f64> {
    gamma_ln(x)
}

/// Go `statistics.GeoMean`. GeoMean returns the geometric mean of the given values.
///
/// Go signature: `func GeoMean(v []float64) float64`
///
/// The product's `n`th root, so it overflows to `+Inf` early, and is 1 for no numbers.
pub fn geo_mean(v: &[f64]) -> Result<f64> {
    let product = v.iter().fold(1.0, |p, x| p * x);
    Ok(pow(product, 1.0 / v.len() as f64))
}

/// Go `statistics.HarMean`. HarMean returns the harmonic mean of the given values.
///
/// Go signature: `func HarMean(v []float64) (float64, error)`
pub fn har_mean(v: &[f64]) -> Result<f64> {
    let mut total = 0.0;
    for &x in v {
        if x <= 0.0 {
            return Err(Error::invalid_input());
        }
        total += 1.0 / x;
    }
    Ok(1.0 / ((1.0 / v.len() as f64) * total))
}

/// Go `statistics.Intercept`. Intercept returns the y-intercept of the linear regression line for the given data.
///
/// Go signature: `func Intercept(y, x []float64) (float64, error)`
pub fn intercept(y: &[f64], x: &[f64]) -> Result<f64> {
    same_len(y, x)?;
    let (x_d, y_d) = means(x, y);
    let b = slope(y, x)?;
    Ok(y_d - (b * x_d))
}

/// Go `statistics.Kurt`. Kurt returns the kurtosis of the given values.
///
/// Go signature: `func Kurt(x []float64) (float64, error)`
///
/// `divide-by-zero` for 3 values or fewer.
pub fn kurt(x: &[f64]) -> Result<f64> {
    let n = x.len() as f64;
    if n <= 3.0 {
        return Err(Error::divide_by_zero());
    }
    let s = stdev_s(x)?;
    let x_d = sum(x) / n;
    let total = x.iter().fold(0.0, |t, v| {
        let val = (v - x_d) / s;
        t + val * val * val * val
    });
    Ok(
        ((n * (n + 1.0)) / ((n - 1.0) * (n - 2.0) * (n - 3.0))) * total
            - 3.0 * (n - 1.0) * (n - 1.0) / ((n - 2.0) * (n - 3.0)),
    )
}

/// Go `statistics.Large`. Large returns the k-th largest value in a data set.
///
/// Go signature: `func Large(array []float64, k float64) (float64, error)`
///
/// The `k`th largest, `k` truncated; `invalid-input` outside 1 to `n`.
pub fn large(array: &[f64], k: f64) -> Result<f64> {
    let (sorted, k) = kth(array, k)?;
    Ok(sorted.get(sorted.len() - k).copied().unwrap_or(0.0))
}

/// Go `statistics.Pearson`. Pearson returns the Pearson correlation coefficient between two arrays.
///
/// Go signature: `func Pearson(x, y []float64) (float64, error)`
pub fn pearson(x: &[f64], y: &[f64]) -> Result<f64> {
    same_len(x, y)?;
    Ok(pearson_of(x, y))
}

/// Go `statistics.Permut`. Permut returns the number of permutations for n objects taken r at a time.
///
/// Go signature: `func Permut(n, r float64) (float64, error)`
///
/// `n·(n−1)·…` for `r` factors (a fractional `r` rounds up).
pub fn permut(n: f64, r: f64) -> Result<f64> {
    if n < r {
        return Err(Error::invalid_input());
    }
    if r < 0.0 || n < 0.0 {
        return Err(Error::invalid_input());
    }
    let mut result = 1.0;
    let mut i = 0.0;
    while i < r {
        result *= n - i;
        i += 1.0;
    }
    Ok(result)
}

/// Go `statistics.PermutationA`. PermutationA returns the number of permutations with repetitions allowed.
///
/// Go signature: `func PermutationA(n, r float64) (float64, error)`
///
/// `n^r` after truncating both; `numeric-overflow` when that is infinite.
pub fn permutation_a(n: f64, r: f64) -> Result<f64> {
    let (n, r) = (n.trunc(), r.trunc());
    if !(n > 0.0 && r >= 0.0) || n.is_infinite() || r.is_infinite() {
        return Err(Error::invalid_input());
    }
    let num = pow(n, r);
    if num.is_infinite() {
        return Err(Error::new(ErrorCode::NumericOverflow, "result too large"));
    }
    Ok(num)
}

/// Go `statistics.Phi`. Phi returns the value of the density function for a standard normal distribution.
///
/// Go signature: `func Phi(X float64) float64`
///
/// The standard normal density.
pub fn phi(x: f64) -> Result<f64> {
    norm_s_dist(x, false)
}

/// Go `statistics.RSq`. RSq returns the square of the Pearson correlation coefficient between two arrays.
///
/// Go signature: `func RSq(x, y []float64) (float64, error)`
pub fn r_sq(x: &[f64], y: &[f64]) -> Result<f64> {
    let correl = pearson(x, y)?;
    Ok(correl * correl)
}

/// Go `statistics.STEYX`. STEYX returns the standard error of the predicted y-value for each x in the regression.
///
/// Go signature: `func STEYX(y, x []float64) (float64, error)`
///
/// `divide-by-zero` for fewer than 3 points.
pub fn steyx(y: &[f64], x: &[f64]) -> Result<f64> {
    same_len(y, x)?;
    let l = x.len();
    if l < 3 {
        return Err(Error::divide_by_zero());
    }
    let (x_d, y_d) = means(x, y);
    let (mut sum_ys, mut n, mut d) = (0.0, 0.0, 0.0);
    for (xv, yv) in x.iter().zip(y) {
        let xx = xv - x_d;
        let yy = yv - y_d;
        n += xx * yy;
        d += xx * xx;
        sum_ys += yy * yy;
    }
    let result = (1.0 / (l - 2) as f64) * (sum_ys - (n * n / d));
    Ok(result.sqrt())
}

/// Go `statistics.Slope`. Slope returns the slope of the linear regression line for the given data.
///
/// Go signature: `func Slope(y, x []float64) (float64, error)`
pub fn slope(y: &[f64], x: &[f64]) -> Result<f64> {
    same_len(y, x)?;
    let (x_d, y_d) = means(x, y);
    let (mut n, mut d) = (0.0, 0.0);
    for (xv, yv) in x.iter().zip(y) {
        let xi = xv - x_d;
        let yi = yv - y_d;
        n += xi * yi;
        d += xi * xi;
    }
    Ok(n / d)
}

/// Go `statistics.Small`. Small returns the k-th smallest value in a data set.
///
/// Go signature: `func Small(array []float64, k float64) (float64, error)`
///
/// The `k`th smallest, `k` truncated; `invalid-input` outside 1 to `n`.
pub fn small(array: &[f64], k: f64) -> Result<f64> {
    let (sorted, k) = kth(array, k)?;
    Ok(sorted.get(k - 1).copied().unwrap_or(0.0))
}

/// Go `statistics.Standardize`. Standardize returns the normalized value of x given mean and standard deviation.
///
/// Go signature: `func Standardize(x, mean, sDev float64) float64`
pub fn standardize(x: f64, mean: f64, s_dev: f64) -> Result<f64> {
    Ok((x - mean) / s_dev)
}

/// Go `statistics.VarP`. VarP returns the variance of the population.
///
/// Go signature: `func VarP(v []float64) float64`
pub fn var_p(v: &[f64]) -> Result<f64> {
    Ok(variance(v, 0.0))
}

/// Go `statistics.VarPA`. VarPA returns the variance of the population.
///
/// Go signature: `func VarPA(v []float64) float64`
///
/// The same as [`var_p`]: numbers only.
pub fn var_pa(v: &[f64]) -> Result<f64> {
    Ok(variance(v, 0.0))
}

/// Go `statistics.VarS`. VarS returns the variance of the sample.
///
/// Go signature: `func VarS(v []float64) float64`
pub fn var_s(v: &[f64]) -> Result<f64> {
    Ok(variance(v, 1.0))
}

/// Go `statistics.Vara`. Vara returns the sample variance of the given values.
///
/// Go signature: `func Vara(v []float64) float64`
///
/// The same as [`var_s`]: numbers only.
pub fn vara(v: &[f64]) -> Result<f64> {
    Ok(variance(v, 1.0))
}

fn same_len(a: &[f64], b: &[f64]) -> Result<()> {
    if a.len() == b.len() {
        Ok(())
    } else {
        Err(Error::invalid_input())
    }
}

/// The means of `x` and `y` (the same length), summed together as xlib does.
fn means(x: &[f64], y: &[f64]) -> (f64, f64) {
    let (sx, sy) = x
        .iter()
        .zip(y)
        .fold((0.0, 0.0), |(sx, sy), (a, b)| (sx + a, sy + b));
    let l = x.len() as f64;
    (sx / l, sy / l)
}

fn pearson_of(x: &[f64], y: &[f64]) -> f64 {
    let (x_d, y_d) = means(x, y);
    let (mut n, mut d1, mut d2) = (0.0, 0.0, 0.0);
    for (a, b) in x.iter().zip(y) {
        let xx = a - x_d;
        let yy = b - y_d;
        n += xx * yy;
        d1 += xx * xx;
        d2 += yy * yy;
    }
    n / (d1 * d2).sqrt()
}

/// `Σ (v − mean)² / (n − ddof)`.
fn variance(v: &[f64], ddof: f64) -> f64 {
    let mean = sum(v) / v.len() as f64;
    v.iter().fold(0.0, |s, x| s + (x - mean) * (x - mean)) / (v.len() as f64 - ddof)
}

/// xlib's pole check: `x == 0 || x < 0 && x/float64(int(x)) == 1`.
fn gamma_pole(x: f64) -> Result<()> {
    if x == 0.0 || x < 0.0 && x / go_int(x) as f64 == 1.0 {
        return Err(Error::invalid_input());
    }
    Ok(())
}

/// `Large`/`Small`'s check, then xlib's sort; `k` as an index from 1.
fn kth(array: &[f64], k: f64) -> Result<(Vec<f64>, usize)> {
    if !(k >= 1.0 && k <= array.len() as f64) {
        return Err(Error::invalid_input());
    }
    let mut sorted = array.to_vec();
    utils::sort(&mut sorted);
    Ok((sorted, usize::try_from(go_int(k)).unwrap_or(1)))
}
