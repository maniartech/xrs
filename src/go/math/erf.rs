//! Go `math/erf.go` (FreeBSD's `s_erf.c`) and `erfinv.go`.

use std::f64::consts::LN_2;

use super::bits::{inf, nan};
use super::exp::{exp, log};

const ERX: f64 = 8.450_629_115_104_675_292_97e-1;
// Coefficients for approximation to erf in |x| <= 0.84375.
const EFX: f64 = 1.283_791_670_955_125_863_16e-1;
const EFX8: f64 = 1.027_033_336_764_100_690_53;
const PP0: f64 = 1.283_791_670_955_125_585_61e-1;
const PP1: f64 = -3.250_421_072_470_014_993_70e-1;
const PP2: f64 = -2.848_174_957_559_851_047_66e-2;
const PP3: f64 = -5.770_270_296_489_441_591_57e-3;
const PP4: f64 = -2.376_301_665_665_016_260_84e-5;
const QQ1: f64 = 3.979_172_239_591_553_528_19e-1;
const QQ2: f64 = 6.502_224_998_876_729_444_85e-2;
const QQ3: f64 = 5.081_306_281_875_765_627_76e-3;
const QQ4: f64 = 1.324_947_380_043_216_445_26e-4;
const QQ5: f64 = -3.960_228_278_775_368_123_20e-6;
// Coefficients for approximation to erf in 0.84375 <= |x| <= 1.25.
const PA0: f64 = -2.362_118_560_752_659_440_77e-3;
const PA1: f64 = 4.148_561_186_837_483_316_66e-1;
const PA2: f64 = -3.722_078_760_357_013_238_47e-1;
const PA3: f64 = 3.183_466_199_011_617_536_74e-1;
const PA4: f64 = -1.108_946_942_823_966_774_76e-1;
const PA5: f64 = 3.547_830_432_561_823_593_71e-2;
const PA6: f64 = -2.166_375_594_868_790_843_00e-3;
const QA1: f64 = 1.064_208_804_008_442_282_86e-1;
const QA2: f64 = 5.403_979_177_021_710_489_37e-1;
const QA3: f64 = 7.182_865_441_419_626_628_68e-2;
const QA4: f64 = 1.261_712_198_087_616_421_12e-1;
const QA5: f64 = 1.363_708_391_202_905_073_62e-2;
const QA6: f64 = 1.198_449_984_679_910_741_70e-2;
// Coefficients for approximation to erfc in 1.25 <= |x| <= 1/0.35.
const RA0: f64 = -9.864_944_034_847_148_227_05e-3;
const RA1: f64 = -6.938_585_727_071_817_643_72e-1;
const RA2: f64 = -1.055_862_622_532_329_098_14e1;
const RA3: f64 = -6.237_533_245_032_600_603_96e1;
const RA4: f64 = -1.623_966_694_625_734_703_55e2;
const RA5: f64 = -1.846_050_929_067_110_359_94e2;
const RA6: f64 = -8.128_743_550_630_659_342_46e1;
const RA7: f64 = -9.814_329_344_169_145_485_92;
const SA1: f64 = 1.965_127_166_743_925_712_92e1;
const SA2: f64 = 1.376_577_541_435_190_426_00e2;
const SA3: f64 = 4.345_658_774_752_292_288_21e2;
const SA4: f64 = 6.453_872_717_332_678_803_36e2;
const SA5: f64 = 4.290_081_400_275_678_333_86e2;
const SA6: f64 = 1.086_350_055_417_794_351_34e2;
const SA7: f64 = 6.570_249_770_319_281_701_35;
const SA8: f64 = -6.042_441_521_485_809_874_38e-2;
// Coefficients for approximation to erfc in 1/0.35 <= |x| <= 28.
const RB0: f64 = -9.864_942_924_700_099_285_97e-3;
const RB1: f64 = -7.992_832_376_805_230_065_74e-1;
const RB2: f64 = -1.775_795_491_775_475_198_89e1;
const RB3: f64 = -1.606_363_848_558_219_160_62e2;
const RB4: f64 = -6.375_664_433_683_896_277_22e2;
const RB5: f64 = -1.025_095_131_611_077_249_54e3;
const RB6: f64 = -4.835_191_916_086_513_970_19e2;
const SB1: f64 = 3.033_806_074_348_245_829_24e1;
const SB2: f64 = 3.257_925_129_965_739_188_26e2;
const SB3: f64 = 1.536_729_586_084_436_959_94e3;
const SB4: f64 = 3.199_858_219_508_595_539_08e3;
const SB5: f64 = 2.553_050_406_433_164_425_83e3;
const SB6: f64 = 4.745_285_412_069_553_672_15e2;
const SB7: f64 = -2.244_095_244_658_581_833_62e1;

/// Go folds `1/0.35` exactly (20/7); `1.0 / 0.35` rounds to the same float.
const ONE_OVER_035: f64 = 1.0 / 0.35;

fn small_ratio(z: f64) -> f64 {
    let r = PP0 + z * (PP1 + z * (PP2 + z * (PP3 + z * PP4)));
    let s = 1.0 + z * (QQ1 + z * (QQ2 + z * (QQ3 + z * (QQ4 + z * QQ5))));
    r / s
}

fn mid_pq(s: f64) -> (f64, f64) {
    let p = PA0 + s * (PA1 + s * (PA2 + s * (PA3 + s * (PA4 + s * (PA5 + s * PA6)))));
    let q = 1.0 + s * (QA1 + s * (QA2 + s * (QA3 + s * (QA4 + s * (QA5 + s * QA6)))));
    (p, q)
}

fn ra_sa(s: f64) -> (f64, f64) {
    let r = RA0 + s * (RA1 + s * (RA2 + s * (RA3 + s * (RA4 + s * (RA5 + s * (RA6 + s * RA7))))));
    let q = 1.0
        + s * (SA1
            + s * (SA2 + s * (SA3 + s * (SA4 + s * (SA5 + s * (SA6 + s * (SA7 + s * SA8)))))));
    (r, q)
}

fn rb_sb(s: f64) -> (f64, f64) {
    let r = RB0 + s * (RB1 + s * (RB2 + s * (RB3 + s * (RB4 + s * (RB5 + s * RB6)))));
    let q = 1.0 + s * (SB1 + s * (SB2 + s * (SB3 + s * (SB4 + s * (SB5 + s * (SB6 + s * SB7))))));
    (r, q)
}

/// `exp(-x² - 0.5625 + R/S)`, split so that `-x²` loses no precision.
fn tail(x: f64, r: f64, s: f64) -> f64 {
    let z = f64::from_bits(x.to_bits() & 0xFFFF_FFFF_0000_0000); // pseudo-single (20-bit) precision x
    exp(-z * z - 0.5625) * exp((z - x) * (z + x) + r / s)
}

/// Go `math.Erf`.
pub(crate) fn erf(x: f64) -> f64 {
    const VERY_TINY: f64 = 2.848_094_538_889_218e-306;
    const SMALL: f64 = 1.0 / (1_u64 << 28) as f64;
    if x.is_nan() {
        return nan();
    }
    if x == f64::INFINITY {
        return 1.0;
    }
    if x == f64::NEG_INFINITY {
        return -1.0;
    }
    let (x, sign) = if x < 0.0 { (-x, true) } else { (x, false) };
    if x < 0.84375 {
        let temp = if x < SMALL {
            if x < VERY_TINY {
                0.125 * (8.0 * x + EFX8 * x) // avoid underflow
            } else {
                x + EFX * x
            }
        } else {
            x + x * small_ratio(x * x)
        };
        return if sign { -temp } else { temp };
    }
    if x < 1.25 {
        let (p, q) = mid_pq(x - 1.0);
        return if sign { -ERX - p / q } else { ERX + p / q };
    }
    if x >= 6.0 {
        return if sign { -1.0 } else { 1.0 };
    }
    let s = 1.0 / (x * x);
    let (r, q) = if x < ONE_OVER_035 { ra_sa(s) } else { rb_sb(s) };
    let r = tail(x, r, q);
    if sign { r / x - 1.0 } else { 1.0 - r / x }
}

/// Go `math.Erfc`.
pub(crate) fn erfc(x: f64) -> f64 {
    const TINY: f64 = 1.0 / (1_u64 << 56) as f64;
    if x.is_nan() {
        return nan();
    }
    if x == f64::INFINITY {
        return 0.0;
    }
    if x == f64::NEG_INFINITY {
        return 2.0;
    }
    let (x, sign) = if x < 0.0 { (-x, true) } else { (x, false) };
    if x < 0.84375 {
        let temp = if x < TINY {
            x
        } else {
            let y = small_ratio(x * x);
            if x < 0.25 {
                x + x * y
            } else {
                0.5 + (x * y + (x - 0.5))
            }
        };
        return if sign { 1.0 + temp } else { 1.0 - temp };
    }
    if x < 1.25 {
        let (p, q) = mid_pq(x - 1.0);
        return if sign {
            1.0 + ERX + p / q
        } else {
            1.0 - ERX - p / q
        };
    }
    if x < 28.0 {
        let s = 1.0 / (x * x);
        let (r, q) = if x < ONE_OVER_035 {
            ra_sa(s)
        } else {
            if sign && x > 6.0 {
                return 2.0; // x < -6
            }
            rb_sb(s)
        };
        let r = tail(x, r, q);
        return if sign { 2.0 - r / x } else { r / x };
    }
    if sign { 2.0 } else { 0.0 }
}

/// Go `math.Erfinv` (Wichura's AS241 rational approximations).
pub(crate) fn erfinv(x: f64) -> f64 {
    const A: [f64; 8] = [
        1.197_532_311_567_091_256_457_8,
        4.707_268_811_238_397_801_228_5e1,
        6.970_626_653_438_959_823_846_5e2,
        4.854_886_889_384_388_679_464_8e3,
        1.623_586_251_516_757_538_425_2e4,
        2.378_204_138_211_438_573_125_2e4,
        1.181_949_334_706_229_440_427_8e4,
        8.870_940_696_254_551_483_020_0e2,
    ];
    const B: [f64; 8] = [
        1.0,
        4.231_333_070_160_091_125_2e1,
        6.871_870_074_920_579_083_0e2,
        5.394_196_021_424_751_107_7e3,
        2.121_379_430_158_659_586_7e4,
        3.930_789_580_009_271_061_0e4,
        2.872_908_573_572_194_267_4e4,
        5.226_495_278_852_854_561_0e3,
    ];
    const C: [f64; 8] = [
        1.423_437_110_749_683_577_34,
        4.630_337_846_156_545_295_90,
        5.769_497_221_460_691_405_50,
        3.647_848_324_763_204_605_04,
        1.270_458_252_452_368_382_58,
        2.417_807_251_774_506_117_70e-1,
        2.272_384_498_926_918_458_33e-2,
        7.745_450_142_783_414_076_40e-4,
    ];
    const D: [f64; 8] = [
        1.414_213_562_373_095_048_801_688_7,
        2.903_651_444_541_994_617_313_329_5,
        2.370_766_162_602_453_236_597_122_5,
        9.754_783_200_178_742_718_689_483_7e-1,
        2.094_506_521_051_274_912_828_844_2e-1,
        2.149_416_038_425_287_677_709_729_7e-2,
        7.744_145_906_515_770_916_557_721_8e-4,
        1.485_985_001_984_035_590_549_787_6e-9,
    ];
    const E: [f64; 8] = [
        6.657_904_643_501_103_777_20,
        5.463_784_911_164_114_369_90,
        1.784_826_539_917_291_335_80,
        2.965_605_718_285_048_912_30e-1,
        2.653_218_952_657_612_309_30e-2,
        1.242_660_947_388_078_438_60e-3,
        2.711_555_568_743_487_578_15e-5,
        2.010_334_399_292_288_132_65e-7,
    ];
    const F: [f64; 8] = [
        1.414_213_562_373_095_048_801_689,
        8.482_908_416_595_164_588_112_026e-1,
        1.936_480_946_950_659_106_176_712e-1,
        2.103_693_768_272_068_968_719_679e-2,
        1.112_800_997_078_859_844_711_555e-3,
        2.611_088_405_080_593_625_138_020e-5,
        2.010_321_207_683_943_062_279_931e-7,
        2.891_024_605_872_965_461_538_222e-15,
    ];
    /// `((((((c7·r + c6)·r + c5)·r + …)·r + c1)·r + c0`, in Go's order.
    fn horner(c: &[f64; 8], r: f64) -> f64 {
        let [c0, c1, c2, c3, c4, c5, c6, c7] = *c;
        ((((((c7 * r + c6) * r + c5) * r + c4) * r + c3) * r + c2) * r + c1) * r + c0
    }

    if x.is_nan() || x <= -1.0 || x >= 1.0 {
        if x == -1.0 || x == 1.0 {
            return inf(if x > 0.0 { 1 } else { -1 });
        }
        return nan();
    }
    let (x, sign) = if x < 0.0 { (-x, true) } else { (x, false) };
    let ans = if x <= 0.85 {
        let r = 0.180_625 - 0.25 * x * x;
        (x * horner(&A, r)) / horner(&B, r)
    } else {
        let r = (LN_2 - log(1.0 - x)).sqrt();
        if r <= 5.0 {
            let r = r - 1.6;
            horner(&C, r) / horner(&D, r)
        } else {
            let r = r - 5.0;
            horner(&E, r) / horner(&F, r)
        }
    };
    if sign { -ans } else { ans }
}

/// Go `math.Erfcinv`: `Erfinv(1 - x)`.
pub(crate) fn erfcinv(x: f64) -> f64 {
    erfinv(1.0 - x)
}
