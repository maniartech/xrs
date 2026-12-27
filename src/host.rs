//! What xlib reads from its environment, as hooks the program can replace.
//!
//! Go's `calc.Rand`, `RandBetween` and `RandArray` call `math/rand`, which
//! seeds itself from the operating system. `wasm32-unknown-unknown` has no
//! operating system to ask, so xrs takes its random numbers from a hook:
//! a small built-in generator by default, or the program's own source set
//! with [`set_rng`] (in the browser, `Math.random`).
//!
//! `datetime.Now`, `Today`, and `DateValue` of a day and month with no year,
//! read the clock the same way: the system clock by default, or the
//! program's own with [`set_clock`]. `wasm32-unknown-unknown` has no system
//! clock, so there those calls fail until a clock is set (in the browser,
//! `Date.now`).
//!
//! No test can check these functions against Go's answers, since every call
//! differs; `tests/host.rs` checks their ranges and shapes instead.

use std::hash::BuildHasher;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{OnceLock, PoisonError, RwLock};

static RNG: RwLock<Option<fn() -> f64>> = RwLock::new(None);

/// Replaces the source of random numbers for the whole process. `rng` must
/// return a uniformly distributed number in `[0, 1)`, as Go's
/// `rand.Float64` does.
///
/// ```
/// xrs::host::set_rng(|| 0.25);
/// assert_eq!(xrs::calc::rand_between(10.0, 20.0).unwrap(), 12.5);
/// ```
pub fn set_rng(rng: fn() -> f64) {
    *RNG.write().unwrap_or_else(PoisonError::into_inner) = Some(rng);
}

/// A random number in `[0, 1)`: Go's `rand.Float64()`.
pub(crate) fn random() -> f64 {
    let hook = *RNG.read().unwrap_or_else(PoisonError::into_inner);
    hook.map_or_else(splitmix, |f| f())
}

/// The default source: SplitMix64, seeded once from `RandomState` (the
/// operating system's randomness where there is one; a fixed seed on
/// `wasm32-unknown-unknown`). Lock-free: each call takes the next counter.
fn splitmix() -> f64 {
    static SEED: OnceLock<u64> = OnceLock::new();
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    let seed = *SEED.get_or_init(|| std::collections::hash_map::RandomState::new().hash_one(0_u64));
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut z = seed.wrapping_add(n.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    // The top 53 bits, scaled to [0, 1).
    #[allow(clippy::cast_precision_loss)] // 53 bits fit an f64 exactly
    let f = (z >> 11) as f64;
    f / (1_u64 << 53) as f64
}

static CLOCK: RwLock<Option<fn() -> i64>> = RwLock::new(None);

/// Replaces the clock for the whole process. `clock` must return the
/// current time as Unix milliseconds (`Date.now()` in JavaScript).
///
/// ```
/// xrs::host::set_clock(|| 1_706_659_200_000); // 2024-01-31
/// assert_eq!(xrs::datetime::now().unwrap(), 1_706_659_200_000);
/// ```
pub fn set_clock(clock: fn() -> i64) {
    *CLOCK.write().unwrap_or_else(PoisonError::into_inner) = Some(clock);
}

/// The current time in Unix milliseconds: Go's `time.Now().UnixMilli()`.
pub(crate) fn now_ms() -> crate::Result<i64> {
    let hook = *CLOCK.read().unwrap_or_else(PoisonError::into_inner);
    match hook {
        Some(clock) => Ok(clock()),
        None => system_clock(),
    }
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn system_clock() -> crate::Result<i64> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let ms = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_millis()).unwrap_or(i64::MAX),
        Err(e) => i64::try_from(e.duration().as_millis()).map_or(i64::MIN, |m| -m),
    };
    Ok(ms)
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn system_clock() -> crate::Result<i64> {
    Err(crate::Error::plain(
        "no clock on wasm32-unknown-unknown: call xrs::host::set_clock".to_owned(),
    ))
}
