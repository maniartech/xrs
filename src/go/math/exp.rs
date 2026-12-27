//! Go `math.Exp`, `Log`, `Log10` and `Hypot` as they run on amd64: Go uses
//! assembly for these there (`exp_amd64.s`, `log_amd64.s`, `hypot_amd64.s`),
//! and the assembly doesn't give the same bits as Go's pure-Go versions.

use super::bits::nan;

/// Go's amd64 `math.Exp` (`exp_amd64.s`), as it runs on a CPU with FMA.
///
/// The assembly checks the CPU at startup and uses fused multiply-adds when
/// it has AVX and FMA, which every x86-64 CPU since about 2013 does; the
/// recorded vectors come from such a machine. `f64::mul_add` is an exact
/// fused multiply-add on every target (in hardware, or in software where
/// there is none), so this gives the same bits everywhere.
///
/// The method: x = k·ln2 + r, with k = round(x/ln2); e^r from a Taylor
/// series of e^(r/16), squared four times; then scaled by 2^k.
pub(crate) fn exp(x: f64) -> f64 {
    const LOG2E: f64 = 1.442_695_040_888_963_407_359_924_681_001_892_0;
    const LN2U: f64 = 0.693_147_180_559_662_956_511_601_805_686_950_683_593_75;
    const LN2L: f64 = 0.282_352_905_630_315_771_225_884_481_750_134_360_255_254_120_68e-12;
    const OVERFLOW: f64 = 7.097_827_128_933_84e2;
    const C: [f64; 9] = [
        0.5,
        1.0,
        2.0,
        1.666_666_666_666_666_666_7e-1,
        4.166_666_666_666_666_666_7e-2,
        8.333_333_333_333_333_333_3e-3,
        1.388_888_888_888_888_888_9e-3,
        1.984_126_984_126_984_127_0e-4,
        2.480_158_730_158_730_158_7e-5,
    ];
    let [half, one, two, c24, c32, c40, c48, c56, c64] = C;

    if !x.is_finite() {
        // −Inf → 0; NaN and +Inf come back unchanged.
        return if x == f64::NEG_INFINITY { 0.0 } else { x };
    }
    if x > OVERFLOW {
        return f64::INFINITY;
    }
    // CVTSD2SL: round to nearest (even), and 0x80000000 when out of range.
    let k = {
        let r = (LOG2E * x).round_ties_even();
        if (-2_147_483_648.0..=2_147_483_647.0).contains(&r) {
            #[allow(clippy::cast_possible_truncation)]
            let k = r as i32;
            k
        } else {
            i32::MIN
        }
    };
    let kf = f64::from(k);
    // x − k·ln2, with ln2 split in two for precision; each step fused.
    let mut r = (-kf).mul_add(LN2U, x);
    r = (-kf).mul_add(LN2L, r);
    r *= 0.0625;
    let mut p = c64;
    for c in [c56, c48, c40, c32, c24, half, one] {
        p = p.mul_add(r, c);
    }
    // p·r is e^(r) − 1 for the reduced r; square (1 + y) four times as
    // y(y + 2), the last one fused with the final + 1.
    let mut y = r * p;
    for _ in 0..3 {
        y *= y + two;
    }
    let y = y.mul_add(y + two, one);
    scale(y, k)
}

/// The assembly's `ldexp` tail: `y × 2^k`, handling overflow and denormals
/// exactly as it does.
fn scale(y: f64, k: i32) -> f64 {
    let biased = i64::from(k) + 0x3FF;
    if biased <= 0 {
        if biased < -52 {
            return 0.0;
        }
        #[allow(clippy::cast_sign_loss)] // biased + 0x3FE is in 0x3CA..=0x7FD
        let first = f64::from_bits(((biased + 0x3FE) as u64) << 52);
        return y * first * f64::from_bits(1 << 52);
    }
    if biased >= 0x7FF {
        return f64::INFINITY;
    }
    #[allow(clippy::cast_sign_loss)] // 1..=0x7FE
    let factor = f64::from_bits((biased as u64) << 52);
    y * factor
}

/// Go's amd64 `math.Log` (`log_amd64.s`).
///
/// The same algorithm as Go's `log.go`, except for subnormal inputs: the
/// assembly reads the exponent bits directly instead of normalizing first,
/// and so gives a different (wrong) answer for them. xrs copies it.
pub(crate) fn log(x: f64) -> f64 {
    const HSQRT2: f64 = 7.071_067_811_865_475_244_01e-1;
    const LN2_HI: f64 = 6.931_471_803_691_238_164_90e-1;
    const LN2_LO: f64 = 1.908_214_929_270_587_700_02e-10;
    const L1: f64 = 6.666_666_666_666_735_130e-1;
    const L2: f64 = 3.999_999_999_940_941_908e-1;
    const L3: f64 = 2.857_142_874_366_239_149e-1;
    const L4: f64 = 2.222_219_843_214_978_396e-1;
    const L5: f64 = 1.818_357_216_161_805_012e-1;
    const L6: f64 = 1.531_383_769_920_937_332e-1;
    const L7: f64 = 1.479_819_860_511_658_591e-1;

    let bits = x.to_bits();
    if bits & !(1 << 63) == 0 {
        return f64::NEG_INFINITY; // ±0
    }
    #[allow(clippy::cast_possible_wrap)]
    if (bits as i64) < 0 {
        return nan(); // negative, including −Inf and negative NaNs
    }
    if bits >= 0x7FF0_0000_0000_0000 {
        return x; // +Inf or NaN
    }
    // f1, k := frexp(x), straight from the bits.
    let mut f1 = f64::from_bits((bits & 0x000F_FFFF_FFFF_FFFF) | 0x3FE0_0000_0000_0000);
    #[allow(clippy::cast_possible_wrap)] // an 11-bit field
    let mut k = (((bits >> 52) & 0x7FF) as i64 - 0x3FE) as f64;
    // "if f1 < Sqrt2/2 { k -= 1; f1 *= 2 }", but the assembly's CMPSD
    // predicate is "not less than", so equality adjusts too. (Both ways
    // round to the same result at f1 == Sqrt2/2; this copies the assembly.)
    let adjust = if HSQRT2 >= f1 { 1.0 } else { 0.0 };
    k -= adjust;
    f1 *= adjust + 1.0;
    let f = f1 - 1.0;
    let s = f / (2.0 + f);
    let s2 = s * s;
    let s4 = s2 * s2;
    let t1 = s2 * (((L7 * s4 + L5) * s4 + L3) * s4 + L1);
    let t2 = s4 * ((L6 * s4 + L4) * s4 + L2);
    let r = t1 + t2;
    let hfsq = 0.5 * f * f;
    k * LN2_HI - ((hfsq - (s * (hfsq + r) + k * LN2_LO)) - f)
}

/// Go `math.Log10`: `Log(x) × (1/Ln10)`.
pub(crate) fn log10(x: f64) -> f64 {
    // Go folds 1/Ln10 exactly at compile time; LOG10_E is that value.
    log(x) * std::f64::consts::LOG10_E
}

/// Go's amd64 `math.Hypot` (`hypot_amd64.s`): `max × sqrt(1 + (min/max)²)`.
pub(crate) fn hypot(p: f64, q: f64) -> f64 {
    let (p, q) = (p.abs(), q.abs());
    if !p.is_finite() || !q.is_finite() {
        return if p.is_infinite() || q.is_infinite() {
            f64::INFINITY
        } else {
            nan()
        };
    }
    if p == 0.0 && q == 0.0 {
        return 0.0;
    }
    let (big, small) = if p >= q { (p, q) } else { (q, p) };
    let r = small / big;
    big * (r * r + 1.0).sqrt()
}
