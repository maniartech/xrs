//! Go `statistics/frequency.go`.

use crate::Result;
use crate::go::sort::sort_floats;

/// Go `statistics.Frequency`. Frequency returns an array where each element is the count of values in data that fall into the bin intervals defined by bins.
///
/// Go signature: `func Frequency(data, bins []float64) ([]float64, error)`
///
/// One count per bin (values up to it, after the previous bin), plus one for
/// values above the last bin. NaN values and bins match nothing, so NaN
/// values land in the last count.
pub fn frequency(data: &[f64], bins: &[f64]) -> Result<Vec<f64>> {
    if bins.is_empty() {
        #[allow(clippy::cast_precision_loss)] // a count
        return Ok(vec![0.0, data.len() as f64]);
    }
    let mut freq = vec![0.0; bins.len() + 1];
    if data.is_empty() {
        return Ok(freq);
    }
    let mut sorted = bins.to_vec();
    sort_floats(&mut sorted);
    for v in data {
        let slot = sorted.iter().position(|b| v <= b).unwrap_or(sorted.len());
        if let Some(f) = freq.get_mut(slot) {
            *f += 1.0;
        }
    }
    Ok(freq)
}
