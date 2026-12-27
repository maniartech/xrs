//! Go `statistics/rank.go`.

// Go's float64(len) and float64(int): lengths and counts.
#![allow(clippy::cast_precision_loss)]

use crate::Result;
use crate::go::sort::sort_floats;

/// Go `statistics.RankAvg`. RankAvg returns the rank of a number in a list of numbers, averaging ranks for ties.
///
/// Go signature: `func RankAvg(number float64, values []float64, order ...float64) float64`
///
/// `order` is Go's variadic argument: descending unless absent or 0. A
/// `number` between two values (not in the list) gets the rank it would
/// have; outside them, 1 or `n + 1`.
pub fn rank_avg(number: f64, values: &[f64], order: &[f64]) -> Result<f64> {
    if values.is_empty() {
        return Ok(1.0);
    }
    let ascending = order.first().is_none_or(|&o| o == 0.0);
    let mut v = values.to_vec();
    if ascending {
        sort_floats(&mut v);
    } else {
        // sort.Reverse(sort.Float64Slice): descending, NaNs last. Which of two
        // equal values comes first can't change the rank.
        v.sort_by(|a, b| match (a.is_nan(), b.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            _ => b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal),
        });
    }
    let first = v.first().copied().unwrap_or(0.0);
    let last = v.last().copied().unwrap_or(0.0);
    let n = v.len();
    if ascending {
        if number < first {
            return Ok(1.0);
        }
        if number > last {
            return Ok(n as f64 + 1.0);
        }
    } else {
        if number > first {
            return Ok(1.0);
        }
        if number < last {
            return Ok(n as f64 + 1.0);
        }
    }
    let ranks: Vec<usize> = v
        .iter()
        .enumerate()
        .filter(|&(_, &x)| x == number)
        .map(|(i, _)| i + 1)
        .collect();
    if !ranks.is_empty() {
        let mut sum = 0_usize;
        for r in &ranks {
            sum += r;
        }
        return Ok(sum as f64 / ranks.len() as f64);
    }
    let mut pos = 0.0;
    for (i, w) in v.windows(2).enumerate() {
        let (a, b) = (
            w.first().copied().unwrap_or(0.0),
            w.get(1).copied().unwrap_or(0.0),
        );
        let between = if ascending {
            number > a && number < b
        } else {
            number < a && number > b
        };
        if between {
            pos = (i + 2) as f64;
        }
    }
    Ok(pos)
}
