//! Go's float-to-integer conversion, as compiled for amd64.

/// Go's `int(f)` (and `int64(f)`) for a `float64`, as the gc compiler does it
/// on amd64: truncate toward zero; NaN, ±Inf and anything outside the `int64`
/// range give `i64::MIN`.
///
/// The Go spec leaves out-of-range conversions to the implementation. amd64
/// uses the `CVTTSD2SQ` instruction, which returns `0x8000000000000000`
/// ("integer indefinite") for them. Rust's `f as i64` saturates instead, and
/// turns NaN into 0, like TinyGo. xlib's recorded vectors come from amd64,
/// so xrs copies amd64 (decided 2026-12-27, PORT-PLAN.md §6.3).
pub(crate) fn go_int(f: f64) -> i64 {
    // -2^63 is exactly representable and in range; 2^63 is not in range.
    const LIMIT: f64 = 9_223_372_036_854_775_808.0;
    if (-LIMIT..LIMIT).contains(&f) {
        #[allow(clippy::cast_possible_truncation)]
        let i = f as i64;
        i
    } else {
        i64::MIN
    }
}

/// Go's `rune(f)` (`int32(f)`) for a `float64` on amd64: truncate toward
/// zero; NaN, ±Inf and anything outside the `int32` range give `i32::MIN`.
///
/// gc converts straight to 32 bits (`CVTTSD2SL`), so `rune(2^32 + 65)` is
/// `MinInt32`, not 65 as `rune(int64(f))` would give.
pub(crate) fn go_int32(f: f64) -> i32 {
    // The open interval (-2^31 - 1, 2^31) is exactly the floats whose
    // truncation fits; NaN fails both comparisons.
    if f > -2_147_483_649.0 && f < 2_147_483_648.0 {
        #[allow(clippy::cast_possible_truncation)]
        let i = f as i32;
        i
    } else {
        i32::MIN
    }
}
