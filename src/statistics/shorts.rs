//! Go `statistics/shorts.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.Correl`. Correl returns the correlation coefficient between two arrays.
///
/// Go signature: `func Correl(x, y []float64) (float64, error)`
pub fn correl(x: &[f64], y: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.Correl"))
}

/// Go `statistics.CovarianceP`. CovarianceP returns the population covariance between two arrays.
///
/// Go signature: `func CovarianceP(x, y []float64) (float64, error)`
pub fn covariance_p(x: &[f64], y: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.CovarianceP"))
}

/// Go `statistics.CovarianceS`. CovarianceS returns the sample covariance between two arrays.
///
/// Go signature: `func CovarianceS(x, y []float64) (float64, error)`
pub fn covariance_s(x: &[f64], y: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.CovarianceS"))
}

/// Go `statistics.DevSQ`. DevSQ returns the sum of squares of deviations of the given values.
///
/// Go signature: `func DevSQ(x []float64) float64`
pub fn dev_sq(x: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.DevSQ"))
}

/// Go `statistics.Fisher`. Fisher returns the Fisher transformation of x.
///
/// Go signature: `func Fisher(x float64) (float64, error)`
pub fn fisher(x: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.Fisher"))
}

/// Go `statistics.FisherInv`. FisherInv returns the inverse Fisher transformation of y.
///
/// Go signature: `func FisherInv(y float64) float64`
pub fn fisher_inv(y: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.FisherInv"))
}

/// Go `statistics.Forecast`. Forecast returns a future value along a linear trend.
///
/// Go signature: `func Forecast(b float64, y, x []float64) (float64, error)`
pub fn forecast(b: f64, y: &[f64], x: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.Forecast"))
}

/// Go `statistics.ForecastLinear`. ForecastLinear returns a future value along a linear trend (alias for Forecast).
///
/// Go signature: `func ForecastLinear(b float64, y, x []float64) (float64, error)`
pub fn forecast_linear(b: f64, y: &[f64], x: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.ForecastLinear"))
}

/// Go `statistics.Gamma`. Gamma returns the gamma function value for x.
///
/// Go signature: `func Gamma(x float64) (float64, error)`
pub fn gamma(x: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.Gamma"))
}

/// Go `statistics.GammaLn`. GammaLn returns the natural logarithm of the absolute value of the gamma function for x.
///
/// Go signature: `func GammaLn(x float64) (float64, error)`
pub fn gamma_ln(x: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.GammaLn"))
}

/// Go `statistics.GammaLnPrecise`. GammaLnPrecise returns the precise natural logarithm of the absolute value of the gamma function for x.
///
/// Go signature: `func GammaLnPrecise(x float64) (float64, error)`
pub fn gamma_ln_precise(x: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.GammaLnPrecise"))
}

/// Go `statistics.GeoMean`. GeoMean returns the geometric mean of the given values.
///
/// Go signature: `func GeoMean(v []float64) float64`
pub fn geo_mean(v: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.GeoMean"))
}

/// Go `statistics.HarMean`. HarMean returns the harmonic mean of the given values.
///
/// Go signature: `func HarMean(v []float64) (float64, error)`
pub fn har_mean(v: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.HarMean"))
}

/// Go `statistics.Intercept`. Intercept returns the y-intercept of the linear regression line for the given data.
///
/// Go signature: `func Intercept(y, x []float64) (float64, error)`
pub fn intercept(y: &[f64], x: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.Intercept"))
}

/// Go `statistics.Kurt`. Kurt returns the kurtosis of the given values.
///
/// Go signature: `func Kurt(x []float64) (float64, error)`
pub fn kurt(x: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.Kurt"))
}

/// Go `statistics.Large`. Large returns the k-th largest value in a data set.
///
/// Go signature: `func Large(array []float64, k float64) (float64, error)`
pub fn large(array: &[f64], k: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.Large"))
}

/// Go `statistics.Pearson`. Pearson returns the Pearson correlation coefficient between two arrays.
///
/// Go signature: `func Pearson(x, y []float64) (float64, error)`
pub fn pearson(x: &[f64], y: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.Pearson"))
}

/// Go `statistics.Permut`. Permut returns the number of permutations for n objects taken r at a time.
///
/// Go signature: `func Permut(n, r float64) (float64, error)`
pub fn permut(n: f64, r: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.Permut"))
}

/// Go `statistics.PermutationA`. PermutationA returns the number of permutations with repetitions allowed.
///
/// Go signature: `func PermutationA(n, r float64) (float64, error)`
pub fn permutation_a(n: f64, r: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.PermutationA"))
}

/// Go `statistics.Phi`. Phi returns the value of the density function for a standard normal distribution.
///
/// Go signature: `func Phi(X float64) float64`
pub fn phi(x: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.Phi"))
}

/// Go `statistics.RSq`. RSq returns the square of the Pearson correlation coefficient between two arrays.
///
/// Go signature: `func RSq(x, y []float64) (float64, error)`
pub fn r_sq(x: &[f64], y: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.RSq"))
}

/// Go `statistics.STEYX`. STEYX returns the standard error of the predicted y-value for each x in the regression.
///
/// Go signature: `func STEYX(y, x []float64) (float64, error)`
pub fn steyx(y: &[f64], x: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.STEYX"))
}

/// Go `statistics.Slope`. Slope returns the slope of the linear regression line for the given data.
///
/// Go signature: `func Slope(y, x []float64) (float64, error)`
pub fn slope(y: &[f64], x: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.Slope"))
}

/// Go `statistics.Small`. Small returns the k-th smallest value in a data set.
///
/// Go signature: `func Small(array []float64, k float64) (float64, error)`
pub fn small(array: &[f64], k: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.Small"))
}

/// Go `statistics.Standardize`. Standardize returns the normalized value of x given mean and standard deviation.
///
/// Go signature: `func Standardize(x, mean, sDev float64) float64`
pub fn standardize(x: f64, mean: f64, s_dev: f64) -> Result<f64> {
    Err(Error::not_ported("statistics.Standardize"))
}

/// Go `statistics.VarP`. VarP returns the variance of the population.
///
/// Go signature: `func VarP(v []float64) float64`
pub fn var_p(v: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.VarP"))
}

/// Go `statistics.VarPA`. VarPA returns the variance of the population.
///
/// Go signature: `func VarPA(v []float64) float64`
pub fn var_pa(v: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.VarPA"))
}

/// Go `statistics.VarS`. VarS returns the variance of the sample.
///
/// Go signature: `func VarS(v []float64) float64`
pub fn var_s(v: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.VarS"))
}

/// Go `statistics.Vara`. Vara returns the sample variance of the given values.
///
/// Go signature: `func Vara(v []float64) float64`
pub fn vara(v: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.Vara"))
}
