//! Go `statistics/forecast_ets.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.ForecastETS`. ForecastETS calculates a future value using exponential triple smoothing (ETS) algorithm.
///
/// Go signature: `func ForecastETS(targetDate float64, values, timeline []float64, seasonality, dataCompletion, aggregation float64) (float64, error)`
pub fn forecast_ets(
    target_date: f64,
    values: &[f64],
    timeline: &[f64],
    seasonality: f64,
    data_completion: f64,
    aggregation: f64,
) -> Result<f64> {
    Err(Error::not_ported("statistics.ForecastETS"))
}

/// Go `statistics.ForecastETSConfint`. ForecastETSConfint returns a confidence interval for the forecast at the specified target date.
///
/// Go signature: `func ForecastETSConfint(targetDate float64, values, timeline []float64, confidenceLevel, seasonality, dataCompletion, aggregation float64) (float64, error)`
pub fn forecast_ets_confint(
    target_date: f64,
    values: &[f64],
    timeline: &[f64],
    confidence_level: f64,
    seasonality: f64,
    data_completion: f64,
    aggregation: f64,
) -> Result<f64> {
    Err(Error::not_ported("statistics.ForecastETSConfint"))
}

/// Go `statistics.ForecastETSSeasonality`. ForecastETSSeasonality calculates the length of the repetitive pattern Excel detects for the specified time series.
///
/// Go signature: `func ForecastETSSeasonality(values, timeline []float64, dataCompletion, aggregation float64) (float64, error)`
pub fn forecast_ets_seasonality(
    values: &[f64],
    timeline: &[f64],
    data_completion: f64,
    aggregation: f64,
) -> Result<f64> {
    Err(Error::not_ported("statistics.ForecastETSSeasonality"))
}

/// Go `statistics.ForecastETSStat`. ForecastETSStat returns a statistical value as a result of time series forecasting.
///
/// Go signature: `func ForecastETSStat(values, timeline []float64, statisticType, seasonality, dataCompletion, aggregation float64) (float64, error)`
pub fn forecast_ets_stat(
    values: &[f64],
    timeline: &[f64],
    statistic_type: f64,
    seasonality: f64,
    data_completion: f64,
    aggregation: f64,
) -> Result<f64> {
    Err(Error::not_ported("statistics.ForecastETSStat"))
}
