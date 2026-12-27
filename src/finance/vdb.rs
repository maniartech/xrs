//! Go `finance/vdb.go`.

// Go's float64(period): a loop counter.
#![allow(clippy::cast_precision_loss)]

use crate::go::int::go_int;
use crate::go::math::{max, min};
use crate::{Error, Result};

/// Go `finance.VDB`. VDB returns depreciation using the variable declining-balance method.
///
/// Go signature: `func VDB(cost, salvage, life, startPeriod, endPeriod, factor, noSwitch float64) (float64, error)`
///
/// Whole periods up to `ceil(end_period)`, each counted by its overlap with
/// [`start_period`, `end_period`]; stops when the life runs out or the book
/// value reaches salvage.
pub fn vdb(
    cost: f64,
    salvage: f64,
    life: f64,
    start_period: f64,
    end_period: f64,
    factor: f64,
    no_switch: f64,
) -> Result<f64> {
    if cost <= 0.0
        || salvage < 0.0
        || life <= 0.0
        || factor <= 0.0
        || start_period < 0.0
        || end_period < start_period
    {
        return Err(Error::invalid_input());
    }
    if start_period == end_period {
        return Ok(0.0);
    }
    let mut book = cost;
    let mut total = 0.0;
    let full_periods = go_int(end_period.ceil());
    let allow_switch = no_switch == 0.0;
    let mut period: i64 = 0;
    while period < full_periods {
        let remaining_life = life - period as f64;
        if remaining_life <= 0.0 || book <= salvage {
            break;
        }
        let mut depreciation = book * factor / life;
        let straight_line = (book - salvage) / remaining_life;
        if allow_switch && straight_line > depreciation {
            depreciation = straight_line;
        }
        if depreciation > book - salvage {
            depreciation = book - salvage;
        }
        let period_start = period as f64;
        let period_end = (period + 1) as f64;
        let overlap_start = max(start_period, period_start);
        let overlap_end = min(end_period, period_end);
        if overlap_end > overlap_start {
            total += depreciation * (overlap_end - overlap_start);
        }
        book -= depreciation;
        period += 1;
    }
    Ok(total)
}
