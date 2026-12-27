//! Go `calc/random.go`.
//!
//! The numbers come from [`crate::host`], which a program can replace.

use crate::go::int::go_int;
use crate::host::random;
use crate::{Error, Result};

/// Go `calc.Rand`. Rand returns a random number between 0 and 1
///
/// Go signature: `func Rand() float64`
pub fn rand() -> Result<f64> {
    Ok(random())
}

/// Go `calc.RandArray`. RandArray returns an array of random numbers
///
/// Go signature: `func RandArray(rows, columns, min, max float64, wholeNumber bool) [][]float64`
///
/// `rows` or `columns` of 0 means 1. A negative size (NaN and ±Inf count,
/// as Go's `int` makes them `MinInt64`) panics in Go's `make`, returned as
/// [`ErrorCode::Panic`](crate::ErrorCode::Panic). Like Go, it doesn't limit
/// the size.
pub fn rand_array(
    rows: f64,
    columns: f64,
    min: f64,
    max: f64,
    whole_number: bool,
) -> Result<Vec<Vec<f64>>> {
    let rows = if rows == 0.0 { 1.0 } else { rows };
    let columns = if columns == 0.0 { 1.0 } else { columns };
    let make = |n: f64| {
        usize::try_from(go_int(n))
            .map_err(|_| Error::go_panic("runtime error: makeslice: len out of range"))
    };
    let r = make(rows)?;
    // Go makes each row inside the loop: with no rows, columns isn't checked.
    let c = if r == 0 { 0 } else { make(columns)? };
    Ok((0..r)
        .map(|_| {
            (0..c)
                .map(|_| {
                    let x = min + (max - min) * random();
                    #[allow(clippy::cast_precision_loss)] // Go's float64(int(x))
                    if whole_number { go_int(x) as f64 } else { x }
                })
                .collect()
        })
        .collect())
}

/// Go `calc.RandBetween`. RandBetween returns a random number between min and max
///
/// Go signature: `func RandBetween(min, max float64) float64`
pub fn rand_between(min: f64, max: f64) -> Result<f64> {
    Ok(min + (max - min) * random())
}
