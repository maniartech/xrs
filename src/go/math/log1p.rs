//! Go `math/log1p.go` and `expm1.go` (FreeBSD's `s_log1p.c`, `s_expm1.c`).

use super::bits::nan;
use crate::go::int::go_int;

/// Go `math.Log1p`: `ln(1 + x)`, accurate for small `x`.
pub(crate) fn log1p(x: f64) -> f64 {
    const SQRT2M1: f64 = 4.142_135_623_730_950_488_017e-1;
    const SQRT2HALFM1: f64 = -2.928_932_188_134_524_755_992e-1;
    const SMALL: f64 = 1.0 / (1_u64 << 29) as f64;
    const TINY: f64 = 1.0 / (1_u64 << 54) as f64;
    const TWO53: f64 = (1_u64 << 53) as f64;
    const LN2_HI: f64 = 6.931_471_803_691_238_164_90e-1;
    const LN2_LO: f64 = 1.908_214_929_270_587_700_02e-10;
    const LP1: f64 = 6.666_666_666_666_735_130e-1;
    const LP2: f64 = 3.999_999_999_940_941_908e-1;
    const LP3: f64 = 2.857_142_874_366_239_149e-1;
    const LP4: f64 = 2.222_219_843_214_978_396e-1;
    const LP5: f64 = 1.818_357_216_161_805_012e-1;
    const LP6: f64 = 1.531_383_769_920_937_332e-1;
    const LP7: f64 = 1.479_819_860_511_658_591e-1;

    if x < -1.0 || x.is_nan() {
        return nan();
    }
    if x == -1.0 {
        return f64::NEG_INFINITY;
    }
    if x == f64::INFINITY {
        return f64::INFINITY;
    }
    let absx = x.abs();
    let mut f = 0.0;
    let mut iu: u64 = 0;
    let mut k: i64 = 1;
    if absx < SQRT2M1 {
        if absx < SMALL {
            if absx < TINY {
                return x;
            }
            return x - x * x * 0.5;
        }
        if x > SQRT2HALFM1 {
            k = 0;
            f = x;
            iu = 1;
        }
    }
    let mut c = 0.0;
    if k != 0 {
        let mut u;
        if absx < TWO53 {
            u = 1.0 + x;
            iu = u.to_bits();
            k = biased_exp(iu);
            c = if k > 0 { 1.0 - (u - x) } else { x - (u - 1.0) };
            c /= u;
        } else {
            u = x;
            iu = u.to_bits();
            k = biased_exp(iu);
            c = 0.0;
        }
        iu &= 0x000F_FFFF_FFFF_FFFF;
        if iu < 0x0006_A09E_667F_3BCD {
            u = f64::from_bits(iu | 0x3FF0_0000_0000_0000); // normalize u
        } else {
            k += 1;
            u = f64::from_bits(iu | 0x3FE0_0000_0000_0000); // normalize u/2
            iu = (0x0010_0000_0000_0000 - iu) >> 2;
        }
        f = u - 1.0;
    }
    let hfsq = 0.5 * f * f;
    #[allow(clippy::cast_precision_loss)]
    let kf = k as f64;
    if iu == 0 {
        // |f| < 2^-20
        if f == 0.0 {
            if k == 0 {
                return 0.0;
            }
            c += kf * LN2_LO;
            return kf * LN2_HI + c;
        }
        let r = hfsq * (1.0 - 0.666_666_666_666_666_66 * f);
        if k == 0 {
            return f - r;
        }
        return kf * LN2_HI - ((r - (kf * LN2_LO + c)) - f);
    }
    let s = f / (2.0 + f);
    let z = s * s;
    let r = z * (LP1 + z * (LP2 + z * (LP3 + z * (LP4 + z * (LP5 + z * (LP6 + z * LP7))))));
    if k == 0 {
        return f - (hfsq - s * (hfsq + r));
    }
    kf * LN2_HI - ((hfsq - (s * (hfsq + r) + (kf * LN2_LO + c))) - f)
}

/// Go's `int((iu >> 52) - 1023)` on a positive float's bits.
fn biased_exp(bits: u64) -> i64 {
    // Go computes (iu>>52) - 1023 in uint64, which wraps for exponents
    // below 1023, then converts to int: the same as a signed subtraction.
    #[allow(clippy::cast_possible_wrap)]
    let e = (bits >> 52).wrapping_sub(1023) as i64;
    e
}

/// Go `math.Expm1`: `e^x − 1`, accurate for small `x`.
pub(crate) fn expm1(x: f64) -> f64 {
    const OTHRESHOLD: f64 = 7.097_827_128_933_839_730_96e2;
    const LN2X56: f64 = 3.881_624_211_135_693_732_74e1;
    const LN2HALFX3: f64 = 1.039_720_770_839_917_964_13;
    const LN2HALF: f64 = 3.465_735_902_799_726_547_09e-1;
    const LN2_HI: f64 = 6.931_471_803_691_238_164_90e-1;
    const LN2_LO: f64 = 1.908_214_929_270_587_700_02e-10;
    const INV_LN2: f64 = 1.442_695_040_888_963_387_00;
    const TINY: f64 = 1.0 / (1_u64 << 54) as f64;
    const Q1: f64 = -3.333_333_333_333_313_164_28e-2;
    const Q2: f64 = 1.587_301_587_254_814_601_65e-3;
    const Q3: f64 = -7.936_507_578_674_879_424_73e-5;
    const Q4: f64 = 4.008_217_827_329_362_395_52e-6;
    const Q5: f64 = -2.010_992_181_836_243_713_26e-7;

    if x == f64::INFINITY || x.is_nan() {
        return x;
    }
    if x == f64::NEG_INFINITY {
        return -1.0;
    }
    let mut x = x;
    let sign = x < 0.0;
    let absx = x.abs();
    if absx >= LN2X56 {
        if sign {
            return -1.0;
        }
        if absx >= OTHRESHOLD {
            return f64::INFINITY;
        }
    }
    let mut c = 0.0;
    let k: i64;
    if absx > LN2HALF {
        let (hi, lo);
        if absx < LN2HALFX3 {
            if sign {
                hi = x + LN2_HI;
                lo = -LN2_LO;
                k = -1;
            } else {
                hi = x - LN2_HI;
                lo = LN2_LO;
                k = 1;
            }
        } else {
            k = if sign {
                go_int(INV_LN2 * x - 0.5)
            } else {
                go_int(INV_LN2 * x + 0.5)
            };
            #[allow(clippy::cast_precision_loss)]
            let t = k as f64;
            hi = x - t * LN2_HI;
            lo = t * LN2_LO;
        }
        x = hi - lo;
        c = (hi - x) - lo;
    } else if absx < TINY {
        return x;
    } else {
        k = 0;
    }
    let hfx = 0.5 * x;
    let hxs = x * hfx;
    let r1 = 1.0 + hxs * (Q1 + hxs * (Q2 + hxs * (Q3 + hxs * (Q4 + hxs * Q5))));
    let t = 3.0 - r1 * hfx;
    let mut e = hxs * ((r1 - t) / (6.0 - x * t));
    if k == 0 {
        return x - (x * e - hxs);
    }
    e = x * (e - c) - c;
    e -= hxs;
    if k == -1 {
        return 0.5 * (x - e) - 0.5;
    }
    if k == 1 {
        if x < -0.25 {
            return -2.0 * (e - (x + 0.5));
        }
        return 1.0 + 2.0 * (x - e);
    }
    #[allow(clippy::cast_sign_loss)] // Go's uint64(k): two's complement
    let kbits = (k as u64) << 52;
    let add_exp = |y: f64| f64::from_bits(y.to_bits().wrapping_add(kbits));
    if k <= -2 || k > 56 {
        let y = 1.0 - (e - x);
        return add_exp(y) - 1.0;
    }
    if k < 20 {
        let t = f64::from_bits(0x3FF0_0000_0000_0000 - (0x0020_0000_0000_0000 >> k)); // 1 − 2^-k
        let y = t - (e - x);
        return add_exp(y);
    }
    #[allow(clippy::cast_sign_loss)] // 20 <= k <= 56
    let t = f64::from_bits(((0x3FF - k) as u64) << 52); // 2^-k
    let mut y = x - (e + t);
    y += 1.0;
    add_exp(y)
}
