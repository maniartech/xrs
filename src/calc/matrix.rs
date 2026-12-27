//! Go `calc/matrix.go`.

use super::limits::MAX_CELLS;
use crate::go::int::go_int;
use crate::{Error, ErrorCode, Result};

/// Go `calc.MDeterm`. MDeterm returns the determinant using Gaussian elimination with partial pivoting.
///
/// Go signature: `func MDeterm(matrix [][]float64) (float64, error)`
///
/// Gaussian elimination with partial pivoting, in Go's exact order of
/// operations; a pivot below 1e-12 in magnitude makes the result 0. 1×1 and
/// 2×2 matrices are computed directly (`a*d - b*c`).
pub fn m_determ(matrix: &[&[f64]]) -> Result<f64> {
    let n = matrix.len();
    if n == 0 {
        return Ok(0.0);
    }
    if matrix.iter().any(|row| row.len() != n) {
        return Err(Error::invalid_input());
    }
    match matrix {
        [[x]] => Ok(*x),
        [[a, b], [c, d]] => Ok(a * d - b * c),
        _ => Ok(eliminate(matrix.iter().map(|row| row.to_vec()).collect())),
    }
}

/// Go `calc.MInverse`. MatrixInverse calculates the inverse of a square matrix using Gaussian Elimination.
///
/// Go signature: `func MInverse(matrix [][]float64) ([][]float64, error)`
///
/// The adjugate over the determinant, from cofactors (each the determinant
/// of a minor), as Go computes it: O(n⁵), and no check for a zero
/// determinant (the result is then ±Inf or NaN).
pub fn m_inverse(matrix: &[&[f64]]) -> Result<Vec<Vec<f64>>> {
    let n = matrix.len();
    if n == 0 || matrix.iter().any(|row| row.len() != n) {
        return Err(Error::invalid_input());
    }
    // Go ignores MDeterm's error, which can't happen for these square
    // matrices; unwrap_or_default gives the 0 it would use.
    let cofactors: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    let minor = minor(matrix, i, j);
                    let rows: Vec<&[f64]> = minor.iter().map(Vec::as_slice).collect();
                    let sign = if (i + j) % 2 == 1 { -1.0 } else { 1.0 };
                    m_determ(&rows).unwrap_or_default() * sign
                })
                .collect()
        })
        .collect();
    let det = m_determ(matrix).unwrap_or_default();
    // inverse[i][j] = cofactors[j][i] / det: row i is column i of cofactors.
    Ok((0..n)
        .map(|i| {
            cofactors
                .iter()
                .map(|row| row.get(i).copied().unwrap_or_default() / det)
                .collect()
        })
        .collect())
}

/// Go `calc.MMinor`. MMinor Returns the matrix minor of an array.
///
/// Go signature: `func MMinor(matrix [][]float64, row, col int) ([][]float64, error)`
pub fn m_minor(matrix: &[&[f64]], row: i64, col: i64) -> Result<Vec<Vec<f64>>> {
    let l = matrix.len();
    if l == 0 {
        return Ok(Vec::new());
    }
    if matrix.iter().any(|r| r.len() != l) {
        return Err(Error::invalid_input());
    }
    let (Ok(row), Ok(col)) = (usize::try_from(row), usize::try_from(col)) else {
        return Err(Error::invalid_input());
    };
    if row >= l || col >= l {
        return Err(Error::invalid_input());
    }
    Ok(minor(matrix, row, col))
}

/// Go `calc.MMult`. MMmult Returns the matrix product of two arrays.
///
/// Go signature: `func MMult(b, c [][]float64) ([][]float64, error)`
///
/// Go multiplies with gonum's `mat.Dense.Mul`, whose pure-Go kernel starts
/// each cell at 0 and, for `k` in ascending order, adds `b[i][k] * c[k][j]`
/// only when `b[i][k]` isn't zero (so `0 × Inf` adds nothing rather than
/// NaN). It adds in the same order when it splits a large product into
/// 64×64 blocks across goroutines, so a plain loop gives the same bits.
///
/// gonum's `NewDense` checks only the total number of values: ragged rows
/// whose count is `rows × len(row 0)` are reshaped row by row. Any other
/// ragged matrix, or a `c` whose first row is empty, panics in Go; xrs
/// returns gonum's panic message with [`ErrorCode::Panic`].
pub fn m_mult(b: &[&[f64]], c: &[&[f64]]) -> Result<Vec<Vec<f64>>> {
    let (Some(b0), Some(c0)) = (b.first(), c.first()) else {
        return Err(Error::invalid_input());
    };
    if b0.len() != c.len() {
        return Err(Error::invalid_input());
    }
    let (k, n) = (b0.len(), c0.len());
    let a = dense(b, k)?;
    let bm = dense(c, n)?;
    Ok(a.chunks_exact(k)
        .map(|a_row| {
            let mut out = vec![0.0; n];
            for (&v, b_row) in a_row.iter().zip(bm.chunks_exact(n)) {
                // gonum's `if tmp != 0`: true for NaN, false for -0.
                if v != 0.0 {
                    for (o, &x) in out.iter_mut().zip(b_row) {
                        *o += v * x;
                    }
                }
            }
            out
        })
        .collect())
}

/// Go `calc.MUnit`. MUnit Returns the unit matrix or the specified dimension.
///
/// Go signature: `func MUnit(dimension float64) ([][]float64, error)`
///
/// The dimension is truncated; a matrix of more than 16,777,216 cells
/// (dimension above 4096) is `out-of-range`.
pub fn m_unit(dimension: f64) -> Result<Vec<Vec<f64>>> {
    // Go's `!(dimension >= 1)`: NaN fails too.
    if dimension.is_nan() || dimension < 1.0 {
        return Err(Error::invalid_input());
    }
    let n = dimension.trunc();
    if n * n > MAX_CELLS {
        return Err(Error::new(ErrorCode::OutOfRange, "dimension too large"));
    }
    // 1 <= n <= 4096 here.
    let n = usize::try_from(go_int(n)).unwrap_or(0);
    Ok((0..n)
        .map(|i| {
            let mut row = vec![0.0; n];
            if let Some(x) = row.get_mut(i) {
                *x = 1.0;
            }
            row
        })
        .collect())
}

/// `matrix` without row `row` and column `col`. Go returns an empty matrix
/// for a 1×1 input, which this gives too.
fn minor(matrix: &[&[f64]], row: usize, col: usize) -> Vec<Vec<f64>> {
    matrix
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != row)
        .map(|(_, r)| {
            r.iter()
                .enumerate()
                .filter(|&(j, _)| j != col)
                .map(|(_, &x)| x)
                .collect()
        })
        .collect()
}

/// MDeterm's elimination for a square matrix of 3×3 or more, consumed.
fn eliminate(mut a: Vec<Vec<f64>>) -> f64 {
    const EPS: f64 = 1e-12;
    let n = a.len();
    let mut sign = 1.0;
    for i in 0..n {
        let at = |row: &[f64]| row.get(i).copied().unwrap_or_default();
        // The first row at or below i with the largest |a[r][i]|.
        let mut pivot = i;
        let mut max_abs = a.get(i).map_or(0.0, |row| at(row).abs());
        for (r, row) in a.iter().enumerate().skip(i + 1) {
            let v = at(row).abs();
            if v > max_abs {
                max_abs = v;
                pivot = r;
            }
        }
        // NaN compares false, as in Go: a NaN pivot doesn't count as singular.
        if max_abs < EPS {
            return 0.0;
        }
        if pivot != i {
            a.swap(i, pivot);
            sign = -sign;
        }
        let (above, below) = a.split_at_mut(i + 1);
        let Some(pivot_row) = above.last() else {
            break;
        };
        let piv = at(pivot_row);
        for row in below {
            let factor = at(row) / piv;
            if factor == 0.0 {
                continue;
            }
            for (x, &p) in row.iter_mut().zip(pivot_row.iter()).skip(i) {
                *x -= factor * p;
            }
        }
    }
    let det = a.iter().enumerate().fold(1.0, |d, (i, row)| {
        d * row.get(i).copied().unwrap_or_default()
    });
    sign * det
}

/// gonum's `mat.NewDense(len(m), cols, flatten(m))`: the values row-major,
/// or gonum's panic when `cols` is 0 or the count isn't `len(m) × cols`.
fn dense(m: &[&[f64]], cols: usize) -> Result<Vec<f64>> {
    if cols == 0 {
        return Err(Error::go_panic("mat: zero length in matrix dimension"));
    }
    let flat: Vec<f64> = m.iter().flat_map(|row| row.iter().copied()).collect();
    if Some(flat.len()) != m.len().checked_mul(cols) {
        return Err(Error::go_panic("mat: dimension mismatch"));
    }
    Ok(flat)
}
