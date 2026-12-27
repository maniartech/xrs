//! Go `statistics/forecast_ets.go`.
//!
//! Not exponential triple smoothing as Excel does it: xlib's simplified
//! version, copied as it is. `data_completion` and `aggregation` are
//! ignored.

// Go's float64(len) and float64(int): lengths and counts.
#![allow(clippy::cast_precision_loss)]

use super::distribution_func::norm_s_inv;
use crate::go::int::go_int;
use crate::go::math;
use crate::{Error, Result};

/// Go `statistics.ForecastETS`. ForecastETS calculates a future value using exponential triple smoothing (ETS) algorithm.
///
/// Go signature: `func ForecastETS(targetDate float64, values, timeline []float64, seasonality, dataCompletion, aggregation float64) (float64, error)`
///
/// Interpolates inside the timeline; beyond it, Holt's linear smoothing
/// (α 0.3, β 0.1) stepped `ceil(Δ/step)` times.
pub fn forecast_ets(
    target_date: f64,
    values: &[f64],
    timeline: &[f64],
    seasonality: f64,
    data_completion: f64,
    aggregation: f64,
) -> Result<f64> {
    let _ = (data_completion, aggregation); // xlib ignores them
    let n = values.len();
    if n < 2 || timeline.len() != n || seasonality < 1.0 {
        return Err(Error::invalid_input());
    }
    let v = |i: usize| values.get(i).copied().unwrap_or(0.0);
    let t = |i: usize| timeline.get(i).copied().unwrap_or(0.0);
    let last_date = t(n - 1);
    if target_date <= last_date {
        for i in 0..n - 1 {
            if target_date >= t(i) && target_date <= t(i + 1) {
                let ratio = (target_date - t(i)) / (t(i + 1) - t(i));
                return Ok(v(i) + ratio * (v(i + 1) - v(i)));
            }
        }
    }
    let time_step = t(n - 1) - t(n - 2);
    if time_step == 0.0 {
        return Err(Error::invalid_input());
    }
    let horizon = ((target_date - last_date) / time_step).ceil();
    let alpha = 0.3;
    let mut level = v(0);
    let mut trend = v(1) - v(0);
    for i in 1..n {
        let prev_level = level;
        level = alpha * v(i) + (1.0 - alpha) * (level + trend);
        trend = 0.1 * (level - prev_level) + 0.9 * trend;
    }
    Ok(level + horizon * trend)
}

/// Go `statistics.ForecastETSConfint`. ForecastETSConfint returns a confidence interval for the forecast at the specified target date.
///
/// Go signature: `func ForecastETSConfint(targetDate float64, values, timeline []float64, confidenceLevel, seasonality, dataCompletion, aggregation float64) (float64, error)`
///
/// `z · σ · √h`, with `σ` the values' sample deviation.
pub fn forecast_ets_confint(
    target_date: f64,
    values: &[f64],
    timeline: &[f64],
    confidence_level: f64,
    seasonality: f64,
    data_completion: f64,
    aggregation: f64,
) -> Result<f64> {
    let _ = (data_completion, aggregation); // xlib ignores them
    if values.is_empty() || timeline.is_empty() || values.len() != timeline.len() {
        return Err(Error::invalid_input());
    }
    if confidence_level <= 0.0 || confidence_level >= 1.0 {
        return Err(Error::invalid_input());
    }
    if seasonality < 1.0 {
        return Err(Error::invalid_input());
    }
    let n = values.len() as f64;
    let (sum, sum_sq) = values
        .iter()
        .fold((0.0, 0.0), |(s, q), v| (s + v, q + v * v));
    let variance = (sum_sq - sum * sum / n) / (n - 1.0);
    let std_dev = variance.sqrt();
    let z_score = norm_s_inv(confidence_level + (1.0 - confidence_level) / 2.0).unwrap_or(0.0);
    let mut horizon = target_date - timeline.last().copied().unwrap_or(0.0);
    if horizon <= 0.0 {
        horizon = 1.0;
    }
    Ok(z_score * std_dev * horizon.sqrt())
}

/// Go `statistics.ForecastETSSeasonality`. ForecastETSSeasonality calculates the length of the repetitive pattern Excel detects for the specified time series.
///
/// Go signature: `func ForecastETSSeasonality(values, timeline []float64, dataCompletion, aggregation float64) (float64, error)`
///
/// The period from 2 to `min(n/2, 12)` with the highest autocorrelation, if
/// it reaches 0.3; else 1.
pub fn forecast_ets_seasonality(
    values: &[f64],
    timeline: &[f64],
    data_completion: f64,
    aggregation: f64,
) -> Result<f64> {
    let _ = (data_completion, aggregation); // xlib ignores them
    if values.is_empty() || timeline.is_empty() || values.len() != timeline.len() {
        return Err(Error::invalid_input());
    }
    let n = values.len();
    if n < 4 {
        return Ok(1.0);
    }
    let v = |i: usize| values.get(i).copied().unwrap_or(0.0);
    let mean = super::average::sum(values) / n as f64;
    let mut max_corr = 0.0;
    let mut best_period = 1.0;
    let max_period = math::min((n / 2) as f64, 12.0);
    let mut period = 2_usize;
    while (period as i64) <= go_int(max_period) {
        let (mut numerator, mut denom1, mut denom2) = (0.0, 0.0, 0.0);
        let mut valid_pairs = 0;
        for i in 0..n.saturating_sub(period) {
            let v1 = v(i) - mean;
            let v2 = v(i + period) - mean;
            numerator += v1 * v2;
            denom1 += v1 * v1;
            denom2 += v2 * v2;
            valid_pairs += 1;
        }
        if valid_pairs > 0 && denom1 > 0.0 && denom2 > 0.0 {
            let correlation = numerator / (denom1 * denom2).sqrt();
            if correlation > max_corr {
                max_corr = correlation;
                best_period = period as f64;
            }
        }
        period += 1;
    }
    Ok(if max_corr < 0.3 { 1.0 } else { best_period })
}

/// Go `statistics.ForecastETSStat`. ForecastETSStat returns a statistical value as a result of time series forecasting.
///
/// Go signature: `func ForecastETSStat(values, timeline []float64, statisticType, seasonality, dataCompletion, aggregation float64) (float64, error)`
///
/// 1–3 are fixed (0.3, 0.1, and 0.1 or 0), 4–7 error measures of the naive
/// forecast, 8 (or NaN, which Go's `int` makes `MinInt64`) 1.
pub fn forecast_ets_stat(
    values: &[f64],
    timeline: &[f64],
    statistic_type: f64,
    seasonality: f64,
    data_completion: f64,
    aggregation: f64,
) -> Result<f64> {
    let _ = (data_completion, aggregation); // xlib ignores them
    if values.is_empty() || timeline.is_empty() || values.len() != timeline.len() {
        return Err(Error::invalid_input());
    }
    if statistic_type < 1.0 || statistic_type > 8.0 {
        return Err(Error::invalid_input());
    }
    if seasonality < 1.0 {
        return Err(Error::invalid_input());
    }
    let n = values.len();
    if n < 2 {
        return Err(Error::invalid_input());
    }
    let steps = || {
        values.windows(2).map(|w| {
            (
                w.first().copied().unwrap_or(0.0),
                w.get(1).copied().unwrap_or(0.0),
            )
        })
    };
    let m = (n - 1) as f64;
    Ok(match go_int(statistic_type) {
        1 => 0.3,
        2 => 0.1,
        3 => {
            if seasonality > 1.0 {
                0.1
            } else {
                0.0
            }
        }
        4 => {
            let (mut abs_errors, mut naive_errors) = (0.0, 0.0);
            for (i, (prev, cur)) in steps().enumerate() {
                abs_errors += (cur - prev).abs();
                if i >= 1 {
                    naive_errors += (cur - prev).abs();
                }
            }
            if naive_errors > 0.0 {
                abs_errors / naive_errors
            } else {
                1.0
            }
        }
        5 => {
            let mut smape = 0.0;
            for (forecast, actual) in steps() {
                if actual != 0.0 || forecast != 0.0 {
                    smape += (actual - forecast).abs() / (actual.abs() + forecast.abs());
                }
            }
            (smape / m) * 200.0
        }
        6 => steps().fold(0.0, |s, (prev, cur)| s + (cur - prev).abs()) / m,
        7 => {
            let mse = steps().fold(0.0, |s, (prev, cur)| {
                let error = cur - prev;
                s + error * error
            });
            (mse / m).sqrt()
        }
        _ => 1.0,
    })
}
