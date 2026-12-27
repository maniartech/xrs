//! Go `math/sin.go`, `tan.go` and `trig_reduce.go` (Cephes, with
//! Payne–Hanek reduction for huge arguments).

use std::f64::consts::{FRAC_2_PI, FRAC_PI_4};

use super::bits::nan;

const PI4A: f64 = 7.853_981_256_484_985_351_56e-1; // Pi/4 split into three parts
const PI4B: f64 = 3.774_894_707_930_798_176_68e-8;
const PI4C: f64 = 2.695_151_429_079_059_526_45e-15;
/// Go folds `4 / Pi` exactly; 2 × FRAC_2_PI is that same float.
const FOUR_OVER_PI: f64 = 2.0 * FRAC_2_PI;
/// Above this, reduce with [`trig_reduce`].
const REDUCE_THRESHOLD: f64 = (1_u64 << 29) as f64;

const SIN: [f64; 6] = [
    1.589_623_015_765_465_680_60e-10,
    -2.505_074_776_285_780_728_66e-8,
    2.755_731_362_138_572_452_13e-6,
    -1.984_126_982_958_953_859_96e-4,
    8.333_333_333_322_118_588_78e-3,
    -1.666_666_666_666_663_072_95e-1,
];
const COS: [f64; 6] = [
    -1.135_853_652_138_768_173_00e-11,
    2.087_570_084_197_473_167_78e-9,
    -2.755_731_417_929_673_881_12e-7,
    2.480_158_728_885_170_453_48e-5,
    -1.388_888_888_887_305_641_16e-3,
    4.166_666_666_666_659_292_18e-2,
];

fn sin_poly(z: f64, zz: f64) -> f64 {
    let [s0, s1, s2, s3, s4, s5] = SIN;
    z + z * zz * ((((((s0 * zz) + s1) * zz + s2) * zz + s3) * zz + s4) * zz + s5)
}

fn cos_poly(zz: f64) -> f64 {
    let [c0, c1, c2, c3, c4, c5] = COS;
    1.0 - 0.5 * zz + zz * zz * ((((((c0 * zz) + c1) * zz + c2) * zz + c3) * zz + c4) * zz + c5)
}

/// Splits `x` (≥ 0) into an octant `j` and the remainder `z`.
fn octant(x: f64, keep_all_octants: bool) -> (u64, f64) {
    if x >= REDUCE_THRESHOLD {
        return trig_reduce(x);
    }
    // x < 2^29, so the conversion is exact truncation.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let mut j = (x * FOUR_OVER_PI) as u64;
    #[allow(clippy::cast_precision_loss)]
    let mut y = j as f64;
    if j & 1 == 1 {
        j += 1;
        y += 1.0;
    }
    if keep_all_octants {
        j &= 7;
    }
    let z = ((x - y * PI4A) - y * PI4B) - y * PI4C;
    (j, z)
}

/// Go `math.Cos`.
pub(crate) fn cos(x: f64) -> f64 {
    if x.is_nan() || x.is_infinite() {
        return nan();
    }
    let mut sign = false;
    let (mut j, z) = octant(x.abs(), true);
    if j > 3 {
        j -= 4;
        sign = !sign;
    }
    if j > 1 {
        sign = !sign;
    }
    let zz = z * z;
    let y = if j == 1 || j == 2 {
        sin_poly(z, zz)
    } else {
        cos_poly(zz)
    };
    if sign { -y } else { y }
}

/// Go `math.Sin`.
pub(crate) fn sin(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        return x;
    }
    if x.is_infinite() {
        return nan();
    }
    let mut sign = x < 0.0;
    let (mut j, z) = octant(x.abs(), true);
    if j > 3 {
        sign = !sign;
        j -= 4;
    }
    let zz = z * z;
    let y = if j == 1 || j == 2 {
        cos_poly(zz)
    } else {
        sin_poly(z, zz)
    };
    if sign { -y } else { y }
}

const TAN_P: [f64; 3] = [
    -1.309_369_391_813_837_776_46e4,
    1.153_516_648_385_874_161_40e6,
    -1.795_652_519_764_848_779_88e7,
];
const TAN_Q: [f64; 5] = [
    1.0,
    1.368_129_634_706_929_546_78e4,
    -1.320_892_344_402_109_674_47e6,
    2.500_838_018_233_579_158_39e7,
    -5.386_957_559_294_546_298_81e7,
];

/// Go `math.Tan`.
pub(crate) fn tan(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        return x;
    }
    if x.is_infinite() {
        return nan();
    }
    let sign = x < 0.0;
    // Unlike sin and cos, tan doesn't reduce j modulo 8 (only j & 2 matters).
    let (j, z) = octant(x.abs(), false);
    let zz = z * z;
    let [p0, p1, p2] = TAN_P;
    let [_, q1, q2, q3, q4] = TAN_Q;
    let mut y = if zz > 1e-14 {
        z + z * (zz * (((p0 * zz) + p1) * zz + p2) / ((((zz + q1) * zz + q2) * zz + q3) * zz + q4))
    } else {
        z
    };
    if j & 2 == 2 {
        y = -1.0 / y;
    }
    if sign { -y } else { y }
}

/// 4/π as a 1280-bit fixed-point fraction, for [`trig_reduce`].
const M_PI4: [u64; 20] = [
    0x0000_0000_0000_0001,
    0x45f3_06dc_9c88_2a53,
    0xf84e_afa3_ea69_bb81,
    0xb6c5_2b32_7887_2083,
    0xfca2_c757_bd77_8ac3,
    0x6e48_dc74_849b_a5c0,
    0x0c92_5dd4_13a3_2439,
    0xfc3b_d639_6253_4e7d,
    0xd104_6bea_5d76_8909,
    0xd338_e04d_68be_fc82,
    0x7323_ac73_06a6_73e9,
    0x3908_bf17_7bf2_5076,
    0x3ff1_2fff_bc0b_301f,
    0xde5e_2316_b414_da3e,
    0xda6c_fd9e_4f96_136e,
    0x9e8c_7ecd_3cbf_d45a,
    0xea4f_758f_d7cb_e2f6,
    0x7a0e_73ef_14a5_25d4,
    0xd7f6_bf62_3f1a_ba10,
    0xac06_608d_f8f6_d757,
];

/// Go shifts give 0 when the count is 64 or more; Rust's would panic.
fn shl(x: u64, n: u32) -> u64 {
    x.checked_shl(n).unwrap_or(0)
}

fn shr(x: u64, n: u32) -> u64 {
    x.checked_shr(n).unwrap_or(0)
}

/// Go `trigReduce`: Payne–Hanek reduction of a large `x` (≥ 2^29) to an
/// octant `j` and a remainder in [0, π/4).
fn trig_reduce(x: f64) -> (u64, f64) {
    if x < FRAC_PI_4 {
        return (0, x);
    }
    let mut ix = x.to_bits();
    #[allow(clippy::cast_possible_wrap)] // an 11-bit field
    let exp = ((ix >> 52) & 0x7FF) as i64 - 1023 - 52;
    ix &= !(0x7FF << 52);
    ix |= 1 << 52;
    // x ≥ 2^29 means exp ≥ -23, so exp + 61 is positive.
    let pos = u32::try_from(exp + 61).unwrap_or(0);
    let (digit, bitshift) = (pos / 64, pos % 64);
    let m = |i: u32| {
        M_PI4
            .get(usize::try_from(digit + i).unwrap_or(usize::MAX))
            .copied()
            .unwrap_or(0)
    };
    let z0 = shl(m(0), bitshift) | shr(m(1), 64 - bitshift);
    let z1 = shl(m(1), bitshift) | shr(m(2), 64 - bitshift);
    let z2 = shl(m(2), bitshift) | shr(m(3), 64 - bitshift);
    // Multiply the mantissa by the relevant bits of 4/π.
    let mul = |a: u64, b: u64| {
        let p = u128::from(a) * u128::from(b);
        #[allow(clippy::cast_possible_truncation)]
        ((p >> 64) as u64, p as u64)
    };
    let (z2hi, _) = mul(z2, ix);
    let (z1hi, z1lo) = mul(z1, ix);
    let z0lo = z0.wrapping_mul(ix);
    let (lo, c) = z1lo.overflowing_add(z2hi);
    let hi = z0lo.wrapping_add(z1hi).wrapping_add(u64::from(c));
    // The top 3 bits are j.
    let mut j = hi >> 61;
    // Use the rest to build the fraction.
    let hi = shl(hi, 3) | shr(lo, 61);
    let lz = hi.leading_zeros();
    let e = 1023_u64.wrapping_sub(u64::from(lz + 1));
    let hi = shl(hi, lz + 1) | shr(lo, 64 - (lz + 1));
    let hi = shr(hi, 64 - 52) | (e << 52);
    let mut z = f64::from_bits(hi);
    // Map zeros to the origin.
    if j & 1 == 1 {
        j += 1;
        j &= 7;
        z -= 1.0;
    }
    (j, z * FRAC_PI_4)
}

/// Go `math.Sincos`: both at once (not always the same bits as separate
/// calls, so the Bessel functions use this, as Go's do).
pub(crate) fn sincos(x: f64) -> (f64, f64) {
    if x == 0.0 {
        return (x, 1.0);
    }
    if x.is_nan() || x.is_infinite() {
        return (nan(), nan());
    }
    let mut sin_sign = x < 0.0;
    let mut cos_sign = false;
    let (mut j, z) = octant(x.abs(), true);
    if j > 3 {
        j -= 4;
        sin_sign = !sin_sign;
        cos_sign = !cos_sign;
    }
    if j > 1 {
        cos_sign = !cos_sign;
    }
    let zz = z * z;
    let (mut s, mut c) = (sin_poly(z, zz), cos_poly(zz));
    if j == 1 || j == 2 {
        (s, c) = (c, s);
    }
    if cos_sign {
        c = -c;
    }
    if sin_sign {
        s = -s;
    }
    (s, c)
}
