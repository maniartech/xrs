//! Go `statistics/rank.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `statistics.RankAvg`. RankAvg returns the rank of a number in a list of numbers, averaging ranks for ties.
///
/// Go signature: `func RankAvg(number float64, values []float64, order ...float64) float64`
pub fn rank_avg(number: f64, values: &[f64], order: &[f64]) -> Result<f64> {
    Err(Error::not_ported("statistics.RankAvg"))
}
