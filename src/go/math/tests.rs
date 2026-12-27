//! Compares every ported function with Go's answers, recorded by
//! `tools/goprobe` into `tests/data/go/math/<name>.bin`: little-endian
//! float64s, each case its inputs followed by its outputs.
//!
//! Set `XRS_GO_MATH_DIR` to compare against a bigger run instead
//! (`go run . -n 1000000 -out <dir>` in tools/goprobe writes `<dir>/math`).

#![allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]

use super::*;

type Call = fn(&[f64]) -> Vec<f64>;

/// (file name, inputs per case, outputs per case, the Rust function).
fn table() -> Vec<(&'static str, usize, usize, Call)> {
    vec![
        ("exp", 1, 1, |a| vec![exp(a[0])]),
        ("log", 1, 1, |a| vec![log(a[0])]),
        ("log10", 1, 1, |a| vec![log10(a[0])]),
        ("log1p", 1, 1, |a| vec![log1p(a[0])]),
        ("expm1", 1, 1, |a| vec![expm1(a[0])]),
        ("frexp", 1, 2, |a| {
            let (f, e) = frexp(a[0]);
            vec![f, e as f64]
        }),
        ("modf", 1, 2, |a| {
            let (i, f) = modf(a[0]);
            vec![i, f]
        }),
        ("pow10", 1, 1, |a| vec![pow10(a[0] as i64)]),
        ("pow", 2, 1, |a| vec![pow(a[0], a[1])]),
        ("mod", 2, 1, |a| vec![fmod(a[0], a[1])]),
        ("max", 2, 1, |a| vec![max(a[0], a[1])]),
        ("min", 2, 1, |a| vec![min(a[0], a[1])]),
        ("hypot", 2, 1, |a| vec![hypot(a[0], a[1])]),
        ("ldexp", 2, 1, |a| vec![ldexp(a[0], a[1] as i64)]),
        ("sin", 1, 1, |a| vec![sin(a[0])]),
        ("cos", 1, 1, |a| vec![cos(a[0])]),
        ("tan", 1, 1, |a| vec![tan(a[0])]),
        ("sinh", 1, 1, |a| vec![sinh(a[0])]),
        ("cosh", 1, 1, |a| vec![cosh(a[0])]),
        ("tanh", 1, 1, |a| vec![tanh(a[0])]),
        ("asin", 1, 1, |a| vec![asin(a[0])]),
        ("acos", 1, 1, |a| vec![acos(a[0])]),
        ("atan", 1, 1, |a| vec![atan(a[0])]),
        ("asinh", 1, 1, |a| vec![asinh(a[0])]),
        ("acosh", 1, 1, |a| vec![acosh(a[0])]),
        ("atanh", 1, 1, |a| vec![atanh(a[0])]),
        ("erf", 1, 1, |a| vec![erf(a[0])]),
        ("erfc", 1, 1, |a| vec![erfc(a[0])]),
        ("erfinv", 1, 1, |a| vec![erfinv(a[0])]),
        ("erfcinv", 1, 1, |a| vec![erfcinv(a[0])]),
        ("gamma", 1, 1, |a| vec![gamma(a[0])]),
        ("lgamma", 1, 2, |a| {
            let (l, s) = lgamma(a[0]);
            vec![l, f64::from(s)]
        }),
        ("j0", 1, 1, |a| vec![j0(a[0])]),
        ("j1", 1, 1, |a| vec![j1(a[0])]),
        ("y0", 1, 1, |a| vec![y0(a[0])]),
        ("y1", 1, 1, |a| vec![y1(a[0])]),
        ("jn", 2, 1, |a| vec![jn(a[0] as i64, a[1])]),
        ("yn", 2, 1, |a| vec![yn(a[0] as i64, a[1])]),
        ("atan2", 2, 1, |a| vec![atan2(a[0], a[1])]),
        ("csin", 2, 2, |a| c1(cmplx::csin, a)),
        ("ccos", 2, 2, |a| c1(cmplx::ccos, a)),
        ("csinh", 2, 2, |a| c1(cmplx::csinh, a)),
        ("ccosh", 2, 2, |a| c1(cmplx::ccosh, a)),
        ("ctan", 2, 2, |a| c1(cmplx::ctan, a)),
        ("ccot", 2, 2, |a| c1(cmplx::ccot, a)),
        ("clog", 2, 2, |a| c1(cmplx::clog, a)),
        ("clog10", 2, 2, |a| c1(cmplx::clog10, a)),
        ("cdiv", 4, 2, |a| c2(cmplx::div, a)),
        ("cmul", 4, 2, |a| c2(cmplx::mul, a)),
    ]
}

fn c1(f: fn(crate::Complex) -> crate::Complex, a: &[f64]) -> Vec<f64> {
    let z = f(crate::Complex { re: a[0], im: a[1] });
    vec![z.re, z.im]
}

fn c2(f: fn(crate::Complex, crate::Complex) -> crate::Complex, a: &[f64]) -> Vec<f64> {
    let z = f(
        crate::Complex { re: a[0], im: a[1] },
        crate::Complex { re: a[2], im: a[3] },
    );
    vec![z.re, z.im]
}

fn dir() -> String {
    std::env::var("XRS_GO_MATH_DIR")
        .map(|d| format!("{d}/math"))
        .unwrap_or_else(|_| format!("{}/tests/data/go/math", env!("CARGO_MANIFEST_DIR")))
}

#[test]
fn math_matches_go_bit_for_bit() {
    let dir = dir();
    let mut report = Vec::new();
    let mut total = 0;
    for (name, nin, nout, call) in table() {
        let path = format!("{dir}/{name}.bin");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let floats: Vec<f64> = bytes
            .chunks_exact(8)
            .map(|c| f64::from_le_bytes(c.try_into().unwrap()))
            .collect();
        let (mut bad, mut first) = (0, Vec::new());
        for case in floats.chunks_exact(nin + nout) {
            let (input, want) = case.split_at(nin);
            let got = call(input);
            let same = got
                .iter()
                .zip(want)
                .all(|(g, w)| g.to_bits() == w.to_bits() || (g.is_nan() && w.is_nan()));
            if !same {
                bad += 1;
                if first.len() < 4 {
                    first.push(format!("  {name}{input:?}: go {want:?}, rust {got:?}"));
                }
            }
            total += 1;
        }
        if bad > 0 {
            report.push(format!(
                "{name}: {bad} of {} differ\n{}",
                floats.len() / (nin + nout),
                first.join("\n")
            ));
        }
    }
    // Every function the probe recorded must be in the table.
    let tested: Vec<&str> = table().iter().map(|t| t.0).collect();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if let Some(stem) = name.strip_suffix(".bin") {
            if !tested.contains(&stem) {
                report.push(format!("{name} is recorded but not tested"));
            }
        }
    }
    assert!(
        report.is_empty(),
        "of {total} cases:\n{}",
        report.join("\n")
    );
}
