//! Go `calc/combin.go`.

use crate::go::int::go_int;
use crate::{Error, Result};

/// Go `calc.Combin`. Combin returns C(n, k) using an allocation-free multiplicative formula with symmetry.
///
/// Go signature: `func Combin(num, choose float64) (float64, error)`
///
/// Go loops `min(k, n-k)` times, which for a huge `n` takes practically
/// forever. Once the running product overflows to +Inf it can't change (Inf
/// times or divided by a positive number is Inf), so xrs stops there: the
/// same answer, sooner.
pub fn combin(num: f64, choose: f64) -> Result<f64> {
    let n = go_int(num);
    let mut k = go_int(choose);
    if n < 0 || k < 0 || n < k {
        return Err(Error::invalid_input());
    }
    if k > n - k {
        k = n - k;
    }
    if k == 0 {
        return Ok(1.0);
    }
    let mut res = 1.0;
    #[allow(clippy::cast_precision_loss)] // Go's float64(int)
    for i in 1..=k {
        res *= (n - k + i) as f64;
        res /= i as f64;
        if res.is_infinite() {
            break;
        }
    }
    Ok(res.round())
}

/// Go `calc.CombinA`. CombinA returns combinations with repetition: C(n+m-1, m) for choosing m from n with replacement.
///
/// Go signature: `func CombinA(num, choose float64) (float64, error)`
///
/// Go computes three factorials in `uint64`, which wrap silently from 21!
/// on, and divides them. From 66! on a factorial wraps to 0 and stays there,
/// so xrs stops multiplying (Go keeps looping); when the divisor is 0, Go
/// panics with an integer division by zero, returned here as
/// [`ErrorCode::Panic`](crate::ErrorCode::Panic).
pub fn combin_a(num: f64, choose: f64) -> Result<f64> {
    let n = go_int(num);
    let m = go_int(choose);
    if n < 0 || m < 0 || n <= m {
        return Err(Error::invalid_input());
    }
    let fact_m = wrapping_factorial(m);
    let fact_n = wrapping_factorial(n - 1);
    // n+m-1 can wrap in Go's int; the loop then doesn't run.
    let fact_nm = wrapping_factorial(n.wrapping_add(m).wrapping_sub(1));
    let divisor = fact_m.wrapping_mul(fact_n);
    if divisor == 0 {
        return Err(Error::go_panic("runtime error: integer divide by zero"));
    }
    #[allow(clippy::cast_precision_loss)] // Go's float64(uint64)
    Ok((fact_nm / divisor) as f64)
}

/// `hi!` in `uint64` arithmetic that wraps, as Go's loop
/// `for i := 2; i <= hi; i++ { f *= uint64(i) }` computes it.
fn wrapping_factorial(hi: i64) -> u64 {
    let mut f: u64 = 1;
    let mut i: i64 = 2;
    while i <= hi {
        f = f.wrapping_mul(i.unsigned_abs());
        // 0 times anything stays 0; Go would keep looping up to hi.
        if f == 0 {
            break;
        }
        i += 1;
    }
    f
}
