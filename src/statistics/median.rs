//! Go `statistics/median.go`.

use crate::{Error, Result};

/// Go `statistics.Median`. Median calculates the median value of a slice of float64 numbers.
///
/// Go signature: `func Median(v []float64) (float64, error)`
///
/// Sorted with xlib's own exchange sort (unless already in order), so NaNs
/// end up wherever its swaps leave them.
///
/// That sort is O(n²), so it runs only when its order can show. Without
/// NaNs it sorts correctly, and the only equal values it can leave in a
/// different order from another sort are `-0` and `0` (it is not stable:
/// `[0, -0, -1]` becomes `[-1, -0, 0]`, and the median is `-0`). So a fast
/// sort gives Go's answer unless a middle element is a zero and both zeros
/// occur; then, and with any NaN, this runs Go's loop.
pub fn median(input: &[f64]) -> Result<f64> {
    let l = input.len();
    if l == 0 {
        return Err(Error::invalid_input());
    }
    let mut v = input.to_vec();
    let sorted = !v.windows(2).any(|w| w.first() > w.get(1));
    if !sorted {
        if v.iter().any(|f| f.is_nan()) {
            exchange_sort(&mut v);
        } else {
            v.sort_unstable_by(f64::total_cmp);
            let middle = if l % 2 == 0 {
                l / 2 - 1..=l / 2
            } else {
                l / 2..=l / 2
            };
            let zero_in_middle = v.get(middle).is_some_and(|m| m.contains(&0.0));
            // total_cmp puts every -0 before every 0.
            let mixed_zeros = v.iter().any(|f| *f == 0.0 && f.is_sign_negative())
                && v.iter().any(|f| *f == 0.0 && f.is_sign_positive());
            if zero_in_middle && mixed_zeros {
                v = input.to_vec();
                exchange_sort(&mut v);
            }
        }
    }
    let at = |i: usize| v.get(i).copied().unwrap_or(0.0);
    if l % 2 == 0 {
        return Ok((at(l / 2) + at(l / 2 - 1)) / 2.0);
    }
    Ok(at(l / 2))
}

/// xlib's inline sort in `Median`: for each i, swap in any later element
/// that is smaller.
fn exchange_sort(v: &mut [f64]) {
    let l = v.len();
    for i in 0..l {
        for j in i + 1..l {
            if v.get(i) > v.get(j) {
                v.swap(i, j);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Go's answers (x PR #33, 56edfeb): the exchange sort isn't stable, so
    /// the sign of a zero median depends on it.
    #[test]
    fn signed_zero_medians_match_go() {
        let nz = -0.0_f64;
        for (v, negative) in [
            (vec![0.0, nz, -1.0], true),
            (vec![nz, 0.0, -1.0], false),
            (vec![0.0, nz, -1.0, 5.0], false),
            (vec![1.0, 0.0, nz, -2.0, 3.0], false),
        ] {
            let m = median(&v).unwrap();
            assert!(
                m == 0.0 && m.is_sign_negative() == negative,
                "{v:?} gave {m:?}"
            );
        }
    }

    /// The fast path and Go's loop agree wherever the fast path is taken.
    #[test]
    fn fast_sort_matches_the_exchange_sort() {
        let pool = [
            -0.0,
            0.0,
            1.0,
            -1.0,
            2.5,
            1e300,
            -1e-300,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ];
        let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
        for _ in 0..20_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let n = 1 + (x % 9) as usize;
            let v: Vec<f64> = (0..n)
                .map(|k| pool[((x >> (4 * k + 8)) % pool.len() as u64) as usize])
                .collect();
            let mut slow = v.clone();
            exchange_sort(&mut slow);
            let at = |i: usize| slow[i];
            let want = if n % 2 == 0 {
                (at(n / 2) + at(n / 2 - 1)) / 2.0
            } else {
                at(n / 2)
            };
            let got = median(&v).unwrap();
            assert_eq!(got.to_bits(), want.to_bits(), "{v:?}");
        }
    }
}
