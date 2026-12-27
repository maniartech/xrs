//! Go `statistics/distribution_func.go`.

use std::f64::consts::{E, PI, SQRT_2};

use crate::calc::combin;
use crate::go::int::go_int;
use crate::go::math::{erfc, erfcinv, exp, pow};
use crate::{Error, Result};

/// Go `statistics.ExponDist`.
///
/// Go signature: `func ExponDist(x, lamda float64, cumulative bool) (float64, error)`
///
/// `e^(-λx)` as xlib computes it: `e` multiplied in `int(λx)` times, so the
/// fraction of `λx` is dropped (`expon_dist(0.5, 1, true)` is 0).
pub fn expon_dist(x: f64, lamda: f64, cumulative: bool) -> Result<f64> {
    if lamda <= 0.0 || x < 0.0 {
        return Err(Error::invalid_input());
    }
    let mut power = 1.0;
    for _ in 1..=go_int(lamda * x) {
        power *= E;
    }
    power = 1.0 / power;
    Ok(if cumulative {
        1.0 - power
    } else {
        lamda * power
    })
}

/// Go `statistics.HypGeomDist`. HypGeomDist returns the hypergeometric distribution.
///
/// Go signature: `func HypGeomDist(sampleSuccesses, sampleSize, populationSuccesses, populationSize float64, cumulative bool) (float64, error)`
pub fn hyp_geom_dist(
    sample_successes: f64,
    sample_size: f64,
    population_successes: f64,
    population_size: f64,
    cumulative: bool,
) -> Result<f64> {
    // xlib's two checks (an if and an else-if, both returning this error).
    if sample_successes <= 0.0
        || sample_size < 0.0
        || population_successes <= 0.0
        || population_size < 0.0
        || sample_successes > sample_size
        || population_successes > population_size
        || sample_size > population_size
    {
        return Err(Error::invalid_input());
    }
    let c = |a: f64, b: f64| combin(a, b).unwrap_or(0.0);
    if cumulative {
        let mut output = 0.0;
        let mut i = 0.0;
        while i <= sample_successes {
            let ps_ci = c(population_successes, i);
            let ppps_cssi = c(population_size - population_successes, sample_size - i);
            let ps_css = c(population_size, sample_size);
            output += (ps_ci * ppps_cssi) / ps_css;
            i += 1.0;
        }
        return Ok(output);
    }
    let ps_cx = c(population_successes, sample_successes);
    let ppps_cssi = c(
        population_size - population_successes,
        sample_size - sample_successes,
    );
    let ps_css = c(population_size, sample_size);
    Ok((ps_cx * ppps_cssi) / ps_css)
}

/// Go `statistics.NormSDist`. NormSDist computes the standard normal distribution function for a given value x.
///
/// Go signature: `func NormSDist(x float64, cumulative bool) float64`
pub fn norm_s_dist(x: f64, cumulative: bool) -> Result<f64> {
    if cumulative {
        return Ok(0.5 * erfc(-x / SQRT_2));
    }
    Ok((1.0 / (2.0 * PI).sqrt()) * pow(E, -(x * x / 2.0)))
}

/// Go `statistics.NormSInv`. NormSInv returns the inverse of the standard normal cumulative distribution.
///
/// Go signature: `func NormSInv(probability float64) (float64, error)`
pub fn norm_s_inv(probability: f64) -> Result<f64> {
    if probability < 0.0 || probability > 1.0 {
        return Err(Error::invalid_input());
    }
    Ok(-SQRT_2 * erfcinv(2.0 * probability))
}

/// Go `statistics.PoissonDist`. PoissonDist returns the Poisson distribution.
///
/// Go signature: `func PoissonDist(x, mean float64, cumulative bool) (float64, error)`
///
/// The cumulative form sums to `int(x)`; the mass function uses `x` itself
/// in the power but `int(x)!`.
pub fn poisson_dist(x: f64, mean: f64, cumulative: bool) -> Result<f64> {
    if x < 0.0 || mean < 0.0 {
        return Err(Error::invalid_input());
    }
    if cumulative {
        let mut val = 0.0;
        for i in 0..=go_int(x) {
            let mut fact_i = 1.0;
            for j in 2..=i {
                fact_i *= j as f64;
            }
            val += (pow(mean, i as f64) * exp(-mean)) / fact_i;
        }
        return Ok(val);
    }
    let mut fact_i = 1.0;
    for i in 2..=go_int(x) {
        fact_i *= i as f64;
    }
    Ok((pow(mean, x) * exp(-mean)) / fact_i)
}
