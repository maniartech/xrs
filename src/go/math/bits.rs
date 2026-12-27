//! Go `math/bits.go`, `frexp.go`, `ldexp.go`, `modf.go`, `dim.go`, `mod.go`:
//! the small helpers the other functions are built from.

pub(crate) const UVNAN: u64 = 0x7FF8_0000_0000_0001;
const MASK: u64 = 0x7FF;
const SHIFT: u32 = 64 - 11 - 1;
const BIAS: i64 = 1023;

/// Go `math.NaN()`: a quiet NaN with Go's payload (`0x7FF8000000000001`).
pub(crate) fn nan() -> f64 {
    f64::from_bits(UVNAN)
}

/// Go `math.Inf(sign)`.
pub(crate) fn inf(sign: i32) -> f64 {
    if sign >= 0 {
        f64::INFINITY
    } else {
        f64::NEG_INFINITY
    }
}

/// Go `math.IsInf(f, sign)`: sign > 0 means +Inf, < 0 −Inf, 0 either.
pub(crate) fn is_inf(f: f64, sign: i32) -> bool {
    match sign {
        0 => f.is_infinite(),
        s if s > 0 => f == f64::INFINITY,
        _ => f == f64::NEG_INFINITY,
    }
}

/// Go `normalize`: scales a subnormal `x` up to a normal number, returning
/// the exponent adjustment.
fn normalize(x: f64) -> (f64, i64) {
    const SMALLEST_NORMAL: f64 = 2.225_073_858_507_201_4e-308; // 2^-1022
    if x.abs() < SMALLEST_NORMAL {
        return (x * (1_u64 << 52) as f64, -52);
    }
    (x, 0)
}

/// Go `math.Frexp`: `f = frac × 2^exp` with `0.5 <= |frac| < 1`.
pub(crate) fn frexp(f: f64) -> (f64, i64) {
    if f == 0.0 || f.is_infinite() || f.is_nan() {
        return (f, 0); // keeps −0
    }
    let (f, mut exp) = normalize(f);
    let mut x = f.to_bits();
    #[allow(clippy::cast_possible_wrap)] // an 11-bit field
    let e = ((x >> SHIFT) & MASK) as i64;
    exp += e - BIAS + 1;
    x &= !(MASK << SHIFT);
    x |= ((-1 + BIAS) as u64) << SHIFT;
    (f64::from_bits(x), exp)
}

/// Go `math.Ldexp`: `frac × 2^exp`.
pub(crate) fn ldexp(frac: f64, exp: i64) -> f64 {
    if frac == 0.0 || frac.is_infinite() || frac.is_nan() {
        return frac; // keeps −0
    }
    let (frac, e) = normalize(frac);
    let mut exp = exp.saturating_add(e);
    let mut x = frac.to_bits();
    #[allow(clippy::cast_possible_wrap)] // an 11-bit field
    let field = ((x >> SHIFT) & MASK) as i64;
    exp = exp.saturating_add(field - BIAS);
    if exp < -1075 {
        return 0.0_f64.copysign(frac); // underflow
    }
    if exp > 1023 {
        return if frac < 0.0 {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let mut m = 1.0;
    if exp < -1022 {
        // A denormal result.
        exp += 53;
        m = 1.0 / (1_u64 << 53) as f64; // 2^-53
    }
    x &= !(MASK << SHIFT);
    #[allow(clippy::cast_sign_loss)] // exp + BIAS is in 1..=2046 here
    let biased = (exp + BIAS) as u64;
    x |= biased << SHIFT;
    m * f64::from_bits(x)
}

/// Go `math.Modf`: integer and fractional parts, both with `f`'s sign.
pub(crate) fn modf(f: f64) -> (f64, f64) {
    let int = f.trunc();
    (int, (f - int).copysign(f))
}

/// Go `math.Max`. Unlike Rust's `f64::max`, NaN wins over numbers (but +Inf
/// wins over NaN), and `Max(-0, +0)` is `+0`.
pub(crate) fn max(x: f64, y: f64) -> f64 {
    if is_inf(x, 1) || is_inf(y, 1) {
        return f64::INFINITY;
    }
    if x.is_nan() || y.is_nan() {
        return nan();
    }
    if x == 0.0 && x == y {
        return if x.is_sign_negative() { y } else { x };
    }
    if x > y { x } else { y }
}

/// Go `math.Min`: the mirror of [`max`].
pub(crate) fn min(x: f64, y: f64) -> f64 {
    if is_inf(x, -1) || is_inf(y, -1) {
        return f64::NEG_INFINITY;
    }
    if x.is_nan() || y.is_nan() {
        return nan();
    }
    if x == 0.0 && x == y {
        return if x.is_sign_negative() { x } else { y };
    }
    if x < y { x } else { y }
}

/// Go `math.Mod`: the remainder of `x / y`, with `x`'s sign.
pub(crate) fn fmod(x: f64, y: f64) -> f64 {
    if y == 0.0 || x.is_infinite() || x.is_nan() || y.is_nan() {
        return nan();
    }
    let y = y.abs();
    let (yfr, yexp) = frexp(y);
    let mut r = if x < 0.0 { -x } else { x };
    while r >= y {
        let (rfr, mut rexp) = frexp(r);
        if rfr < yfr {
            rexp -= 1;
        }
        r -= ldexp(y, rexp - yexp);
    }
    if x < 0.0 { -r } else { r }
}
