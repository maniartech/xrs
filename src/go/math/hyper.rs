//! Go `math/sinh.go`, `tanh.go`, `asinh.go`, `acosh.go`, `atanh.go`.

use std::f64::consts::LN_2;

use super::bits::nan;
use super::exp::{exp, log};
use super::log1p::log1p;

/// Go `math.Sinh`.
pub(crate) fn sinh(x: f64) -> f64 {
    const P0: f64 = -0.630_767_364_049_771_699_118_478_725_1e6;
    const P1: f64 = -0.899_127_202_203_950_935_539_801_351_1e5;
    const P2: f64 = -0.289_421_135_598_956_380_728_466_036_6e4;
    const P3: f64 = -0.263_056_321_339_749_706_281_948_9e2;
    const Q0: f64 = -0.630_767_364_049_771_699_121_207_727_7e6;
    const Q1: f64 = 0.152_151_737_879_001_907_069_648_517_6e5;
    const Q2: f64 = -0.173_678_953_558_233_699_533_450_911e3;
    // Go: if x < 0 { x = -x; sign = true }. Not abs(): −0 must stay −0.
    let (x, sign) = if x < 0.0 { (-x, true) } else { (x, false) };
    let temp = if x > 21.0 {
        exp(x) * 0.5
    } else if x > 0.5 {
        let ex = exp(x);
        (ex - 1.0 / ex) * 0.5
    } else {
        let sq = x * x;
        let t = (((P3 * sq + P2) * sq + P1) * sq + P0) * x;
        t / (((sq + Q2) * sq + Q1) * sq + Q0)
    };
    if sign { -temp } else { temp }
}

/// Go `math.Cosh`.
pub(crate) fn cosh(x: f64) -> f64 {
    let x = x.abs();
    if x > 21.0 {
        return exp(x) * 0.5;
    }
    let ex = exp(x);
    (ex + 1.0 / ex) * 0.5
}

/// Go `math.Tanh`.
pub(crate) fn tanh(x: f64) -> f64 {
    const MAXLOG: f64 = 8.802_969_193_111_305_429_598_8e1; // log(2^127)
    const P: [f64; 3] = [
        -9.643_991_794_250_522_386_28e-1,
        -9.928_772_310_019_185_865_64e1,
        -1.614_687_684_417_084_479_52e3,
    ];
    const Q: [f64; 3] = [
        1.128_116_784_916_329_314_02e2,
        2.235_488_390_601_004_485_83e3,
        4.844_063_053_251_254_860_48e3,
    ];
    let z = x.abs();
    if z > 0.5 * MAXLOG {
        return if x < 0.0 { -1.0 } else { 1.0 };
    }
    if z >= 0.625 {
        let s = exp(2.0 * z);
        let z = 1.0 - 2.0 / (s + 1.0);
        return if x < 0.0 { -z } else { z };
    }
    if x == 0.0 {
        return x;
    }
    let [p0, p1, p2] = P;
    let [q0, q1, q2] = Q;
    let s = x * x;
    x + x * s * ((p0 * s + p1) * s + p2) / (((s + q0) * s + q1) * s + q2)
}

/// Go `math.Asinh`.
pub(crate) fn asinh(x: f64) -> f64 {
    const LN2: f64 = 6.931_471_805_599_452_862_27e-1;
    const NEAR_ZERO: f64 = 1.0 / (1_u64 << 28) as f64;
    const LARGE: f64 = (1_u64 << 28) as f64;
    if x.is_nan() || x.is_infinite() {
        return x;
    }
    // Go: if x < 0 { x = -x; sign = true }. Not abs(): −0 must stay −0.
    let (x, sign) = if x < 0.0 { (-x, true) } else { (x, false) };
    let temp = if x > LARGE {
        log(x) + LN2
    } else if x > 2.0 {
        log(2.0 * x + 1.0 / ((x * x + 1.0).sqrt() + x))
    } else if x < NEAR_ZERO {
        x
    } else {
        log1p(x + x * x / (1.0 + (1.0 + x * x).sqrt()))
    };
    if sign { -temp } else { temp }
}

/// Go `math.Acosh`.
pub(crate) fn acosh(x: f64) -> f64 {
    const LARGE: f64 = (1_u64 << 28) as f64;
    if x < 1.0 || x.is_nan() {
        return nan();
    }
    if x == 1.0 {
        return 0.0;
    }
    if x >= LARGE {
        return log(x) + LN_2;
    }
    if x > 2.0 {
        return log(2.0 * x - 1.0 / (x + (x * x - 1.0).sqrt()));
    }
    let t = x - 1.0;
    log1p(t + (2.0 * t + t * t).sqrt())
}

/// Go `math.Atanh`.
pub(crate) fn atanh(x: f64) -> f64 {
    const NEAR_ZERO: f64 = 1.0 / (1_u64 << 28) as f64;
    if x < -1.0 || x > 1.0 || x.is_nan() {
        return nan();
    }
    if x == 1.0 {
        return f64::INFINITY;
    }
    if x == -1.0 {
        return f64::NEG_INFINITY;
    }
    // Go: if x < 0 { x = -x; sign = true }. Not abs(): −0 must stay −0.
    let (x, sign) = if x < 0.0 { (-x, true) } else { (x, false) };
    let temp = if x < NEAR_ZERO {
        x
    } else if x < 0.5 {
        let t = x + x;
        0.5 * log1p(t + t * x / (1.0 - x))
    } else {
        0.5 * log1p((x + x) / (1.0 - x))
    };
    if sign { -temp } else { temp }
}
