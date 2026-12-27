//! Go `math/gamma.go` (Cephes) and `lgamma.go` (FreeBSD's `e_lgamma_r.c`).

use std::f64::consts::PI;

use super::bits::{fmod, inf, is_inf, modf, nan};
use super::exp::{exp, log};
use super::pow::pow;
use super::trig::{cos, sin};
use crate::go::int::go_int;

const GAM_P: [f64; 7] = [
    1.601_195_224_767_518_614_07e-4,
    1.191_351_470_065_863_849_13e-3,
    1.042_137_975_617_615_699_35e-2,
    4.763_678_004_571_372_314_64e-2,
    2.074_482_276_484_359_751_50e-1,
    4.942_148_268_014_971_007_53e-1,
    9.999_999_999_999_999_967_96e-1,
];
const GAM_Q: [f64; 8] = [
    -2.315_818_733_241_201_298_19e-5,
    5.396_055_804_933_033_978_42e-4,
    -4.456_419_138_517_972_404_94e-3,
    1.181_397_852_220_604_355_52e-2,
    3.582_363_986_054_986_533_73e-2,
    -2.345_917_957_182_433_485_68e-1,
    7.143_049_170_302_730_740_85e-2,
    1.000_000_000_000_000_003_20,
];
const GAM_S: [f64; 5] = [
    7.873_113_957_930_936_283_97e-4,
    -2.295_499_616_133_781_263_80e-4,
    -2.681_326_178_057_812_328_25e-3,
    3.472_222_216_054_586_673_10e-3,
    8.333_333_333_334_822_571_26e-2,
];

/// Go `stirling`: Gamma(x) for 33 <= x <= 200, as a product of two factors
/// (so that the caller can avoid an overflow).
fn stirling(x: f64) -> (f64, f64) {
    const SQRT_TWO_PI: f64 = 2.506_628_274_631_000_502_417;
    const MAX_STIRLING: f64 = 143.016_08;
    if x > 200.0 {
        return (f64::INFINITY, 1.0);
    }
    let [s0, s1, s2, s3, s4] = GAM_S;
    let mut w = 1.0 / x;
    w = 1.0 + w * ((((s0 * w + s1) * w + s2) * w + s3) * w + s4);
    let mut y1 = exp(x);
    let mut y2 = 1.0;
    if x > MAX_STIRLING {
        // Avoid Pow() overflow.
        let v = pow(x, 0.5 * x - 0.25);
        (y1, y2) = (v, v / y1);
    } else {
        y1 = pow(x, x - 0.5) / y1;
    }
    (y1, SQRT_TWO_PI * w * y2)
}

/// Go `isNegInt`.
fn is_neg_int(x: f64) -> bool {
    x < 0.0 && modf(x).1 == 0.0
}

/// Go `math.Gamma`.
pub(crate) fn gamma(x: f64) -> f64 {
    const EULER: f64 = 0.577_215_664_901_532_860_606_512_090_082_402_431_042_159_335_939_92;
    if is_neg_int(x) || is_inf(x, -1) || x.is_nan() {
        return nan();
    }
    if is_inf(x, 1) {
        return f64::INFINITY;
    }
    if x == 0.0 {
        return if x.is_sign_negative() {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let mut x = x;
    let q = x.abs();
    let mut p = q.floor();
    if q > 33.0 {
        if x >= 0.0 {
            let (y1, y2) = stirling(x);
            return y1 * y2;
        }
        // Compute Gamma(x) = −π / (x sin(πx) Gamma(−x)); go_int copies Go's
        // int64(p), which matters only for its parity.
        let signgam = if go_int(p) & 1 == 0 { -1 } else { 1 };
        let mut z = q - p;
        if z > 0.5 {
            p += 1.0;
            z = q - p;
        }
        z = q * sin(PI * z);
        if z == 0.0 {
            return inf(signgam);
        }
        let (sq1, sq2) = stirling(q);
        let absz = z.abs();
        let d = absz * sq1 * sq2;
        z = if d.is_infinite() {
            PI / absz / sq1 / sq2
        } else {
            PI / d
        };
        return f64::from(signgam) * z;
    }

    // Reduce the argument.
    let mut z = 1.0;
    while x >= 3.0 {
        x -= 1.0;
        z *= x;
    }
    let small = |x: f64, z: f64| {
        if x == 0.0 {
            return f64::INFINITY;
        }
        z / ((1.0 + EULER * x) * x)
    };
    while x < 0.0 {
        if x > -1e-9 {
            return small(x, z);
        }
        z /= x;
        x += 1.0;
    }
    while x < 2.0 {
        if x < 1e-9 {
            return small(x, z);
        }
        z /= x;
        x += 1.0;
    }
    if x == 2.0 {
        return z;
    }
    x -= 2.0;
    let [p0, p1, p2, p3, p4, p5, p6] = GAM_P;
    let [q0, q1, q2, q3, q4, q5, q6, q7] = GAM_Q;
    let p = (((((x * p0 + p1) * x + p2) * x + p3) * x + p4) * x + p5) * x + p6;
    let q = ((((((x * q0 + q1) * x + q2) * x + q3) * x + q4) * x + q5) * x + q6) * x + q7;
    z * p / q
}

const LGAM_A: [f64; 12] = [
    7.721_566_490_153_286_554_94e-2,
    3.224_670_334_241_135_916_11e-1,
    6.735_230_105_312_926_818_24e-2,
    2.058_080_843_251_673_328_06e-2,
    7.385_550_860_814_028_839_57e-3,
    2.890_513_836_734_156_290_91e-3,
    1.192_707_631_833_620_678_45e-3,
    5.100_697_921_535_113_366_08e-4,
    2.208_627_907_139_083_855_57e-4,
    1.080_115_672_475_839_399_54e-4,
    2.521_445_654_512_573_269_39e-5,
    4.486_409_496_189_151_601_50e-5,
];
const LGAM_R: [f64; 7] = [
    1.0,
    1.392_005_334_676_210_459_58,
    7.219_355_475_671_380_695_25e-1,
    1.719_338_656_328_030_789_93e-1,
    1.864_591_917_156_529_013_44e-2,
    7.779_424_963_818_935_964_34e-4,
    7.326_684_307_446_256_361_89e-6,
];
const LGAM_S: [f64; 7] = [
    -7.721_566_490_153_286_554_94e-2,
    2.149_824_159_606_088_525_01e-1,
    3.257_787_964_089_309_817_87e-1,
    1.463_504_726_524_644_528_05e-1,
    2.664_227_030_336_386_095_60e-2,
    1.840_284_514_073_377_156_52e-3,
    3.194_753_265_841_008_676_17e-5,
];
const LGAM_T: [f64; 15] = [
    4.838_361_227_238_100_470_42e-1,
    -1.475_877_229_945_939_117_52e-1,
    6.462_494_023_913_338_547_78e-2,
    -3.278_854_107_598_596_495_65e-2,
    1.797_067_508_118_203_871_26e-2,
    -1.031_422_412_983_414_374_50e-2,
    6.100_538_702_462_913_326_35e-3,
    -3.684_520_167_811_382_567_60e-3,
    2.259_647_809_006_124_722_50e-3,
    -1.403_464_699_892_328_438_13e-3,
    8.810_818_824_376_540_113_82e-4,
    -5.385_953_053_567_405_467_15e-4,
    3.156_320_709_036_259_503_61e-4,
    -3.127_541_683_751_208_605_18e-4,
    3.355_291_926_355_190_735_43e-4,
];
const LGAM_U: [f64; 6] = [
    -7.721_566_490_153_286_554_94e-2,
    6.328_270_640_250_933_665_17e-1,
    1.454_922_501_372_347_687_37,
    9.777_175_279_633_727_456_03e-1,
    2.289_637_280_646_924_510_92e-1,
    1.338_109_185_367_876_603_77e-2,
];
const LGAM_V: [f64; 6] = [
    1.0,
    2.455_977_937_130_411_348_22,
    2.128_489_763_798_933_953_61,
    7.692_851_504_566_727_838_25e-1,
    1.042_226_455_933_691_342_54e-1,
    3.217_092_422_824_239_118_10e-3,
];
const LGAM_W: [f64; 7] = [
    4.189_385_332_046_727_250_52e-1,
    8.333_333_333_333_296_788_49e-2,
    -2.777_777_777_287_755_364_70e-3,
    7.936_505_586_430_195_585_00e-4,
    -5.951_875_574_503_399_631_35e-4,
    8.363_399_189_962_821_391_26e-4,
    -1.630_929_340_965_752_739_89e-3,
];

/// Go `math.Lgamma`: ln|Gamma(x)| and the sign of Gamma(x).
pub(crate) fn lgamma(x: f64) -> (f64, i32) {
    const YMIN: f64 = 1.461_632_144_968_362_245;
    const TWO52: f64 = (1_u64 << 52) as f64;
    const TWO58: f64 = (1_u64 << 58) as f64;
    const TINY: f64 = 1.0 / (1_u128 << 70) as f64;
    const TC: f64 = 1.461_632_144_968_362_245_76;
    const TF: f64 = -1.214_862_905_358_496_114_61e-1;
    const TT: f64 = -3.638_676_997_039_505_365_41e-18;

    let mut sign = 1;
    if x.is_nan() || x.is_infinite() {
        return (x, sign);
    }
    if x == 0.0 {
        return (f64::INFINITY, sign);
    }
    let (x, neg) = if x < 0.0 { (-x, true) } else { (x, false) };
    if x < TINY {
        // |x| < 2^-70: return −log(|x|).
        if neg {
            sign = -1;
        }
        return (-log(x), sign);
    }
    let mut nadj = 0.0;
    if neg {
        if x >= TWO52 {
            // |x| >= 2^52 must be a negative integer.
            return (f64::INFINITY, sign);
        }
        let t = sin_pi(x);
        if t == 0.0 {
            return (f64::INFINITY, sign); // a negative integer
        }
        nadj = log(PI / (t * x).abs());
        if t < 0.0 {
            sign = -1;
        }
    }

    let mut lgamma;
    if x == 1.0 || x == 2.0 {
        return (0.0, sign);
    } else if x < 2.0 {
        // lgamma(x) = lgamma(x + 1) − log(x)
        let (y, i);
        if x <= 0.9 {
            lgamma = -log(x);
            if x >= YMIN - 1.0 + 0.27 {
                y = 1.0 - x;
                i = 0;
            } else if x >= YMIN - 1.0 - 0.27 {
                y = x - (TC - 1.0);
                i = 1;
            } else {
                y = x;
                i = 2;
            }
        } else {
            lgamma = 0.0;
            if x >= YMIN + 0.27 {
                y = 2.0 - x;
                i = 0;
            } else if x >= YMIN - 0.27 {
                y = x - TC;
                i = 1;
            } else {
                y = x - 1.0;
                i = 2;
            }
        }
        match i {
            0 => {
                let a = LGAM_A;
                let z = y * y;
                let p1 = a[0] + z * (a[2] + z * (a[4] + z * (a[6] + z * (a[8] + z * a[10]))));
                let p2 = z * (a[1] + z * (a[3] + z * (a[5] + z * (a[7] + z * (a[9] + z * a[11])))));
                let p = y * p1 + p2;
                lgamma += p - 0.5 * y;
            }
            1 => {
                let t = LGAM_T;
                let z = y * y;
                let w = z * y;
                let p1 = t[0] + w * (t[3] + w * (t[6] + w * (t[9] + w * t[12])));
                let p2 = t[1] + w * (t[4] + w * (t[7] + w * (t[10] + w * t[13])));
                let p3 = t[2] + w * (t[5] + w * (t[8] + w * (t[11] + w * t[14])));
                let p = z * p1 - (TT - w * (p2 + y * p3));
                lgamma += TF + p;
            }
            _ => {
                let (u, v) = (LGAM_U, LGAM_V);
                let p1 = y * (u[0] + y * (u[1] + y * (u[2] + y * (u[3] + y * (u[4] + y * u[5])))));
                let p2 = 1.0 + y * (v[1] + y * (v[2] + y * (v[3] + y * (v[4] + y * v[5]))));
                lgamma += -0.5 * y + p1 / p2;
            }
        }
    } else if x < 8.0 {
        let i = go_int(x);
        #[allow(clippy::cast_precision_loss)]
        let y = x - i as f64;
        let (s, r) = (LGAM_S, LGAM_R);
        let p =
            y * (s[0] + y * (s[1] + y * (s[2] + y * (s[3] + y * (s[4] + y * (s[5] + y * s[6]))))));
        let q = 1.0 + y * (r[1] + y * (r[2] + y * (r[3] + y * (r[4] + y * (r[5] + y * r[6])))));
        lgamma = 0.5 * y + p / q;
        // Lgamma(1 + s) = Log(s) + Lgamma(s); Go's switch falls through
        // from case i down to case 3.
        if i >= 3 {
            let mut z = 1.0;
            for k in (2..i).rev() {
                // case 7: y + 6, case 6: y + 5, … case 3: y + 2
                #[allow(clippy::cast_precision_loss)]
                let add = k as f64;
                z *= y + add;
            }
            lgamma += log(z);
        }
    } else if x < TWO58 {
        let t = log(x);
        let z = 1.0 / x;
        let y = z * z;
        let w = LGAM_W;
        let w = w[0] + z * (w[1] + y * (w[2] + y * (w[3] + y * (w[4] + y * (w[5] + y * w[6])))));
        lgamma = (x - 0.5) * (t - 1.0) + w;
    } else {
        lgamma = x * (log(x) - 1.0);
    }
    if neg {
        lgamma = nadj - lgamma;
    }
    (lgamma, sign)
}

/// Go `sinPi`: −sin(πx), for x > 0, exact at the integers.
fn sin_pi(x: f64) -> f64 {
    const TWO52: f64 = (1_u64 << 52) as f64;
    const TWO53: f64 = (1_u64 << 53) as f64;
    if x < 0.25 {
        return -sin(PI * x);
    }
    let mut x = x;
    let mut z = x.floor();
    let n;
    if z == x {
        if x >= TWO53 {
            // x must be even.
            x = 0.0;
            n = 0;
        } else {
            if x < TWO52 {
                z = x + TWO52; // exact
            }
            #[allow(clippy::cast_possible_wrap)]
            let odd = (1 & z.to_bits()) as i64;
            #[allow(clippy::cast_precision_loss)]
            {
                x = odd as f64;
            }
            n = odd << 2;
        }
    } else {
        x = fmod(x, 2.0);
        n = go_int(x * 4.0);
    }
    let r = match n {
        0 => sin(PI * x),
        1 | 2 => cos(PI * (0.5 - x)),
        3 | 4 => sin(PI * (1.0 - x)),
        5 | 6 => -cos(PI * (x - 1.5)),
        _ => sin(PI * (x - 2.0)),
    };
    -r
}
