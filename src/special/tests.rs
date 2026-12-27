//! Checks `special::*` against gonum v0.16.0's own answers, recorded by
//! `tools/goprobe` into `tests/data/go/special.jsonl`: the same bits (or
//! both NaN), or the same panic.

use serde_json::Value as J;

use super::distuv::{f_prob, students_t_cdf, students_t_quantile};
use super::igam::igam_c;
use super::igami::igam_i;
use super::mathext::{gamma_inc_reg, gamma_inc_reg_inv, inv_reg_inc_beta, lbeta, reg_inc_beta};
use crate::{ErrorCode, Result};

fn f64_of(j: &J) -> f64 {
    f64::from_bits(u64::from_str_radix(j.as_str().unwrap(), 16).unwrap())
}

#[test]
fn special_functions_match_gonum() {
    let path = format!("{}/tests/data/go/special.jsonl", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut failures = Vec::new();
    let mut total = 0;
    for line in text.lines() {
        let c: J = serde_json::from_str(line).unwrap();
        let a: Vec<f64> = c["args"].as_array().unwrap().iter().map(f64_of).collect();
        let arg = |i: usize| a.get(i).copied().unwrap();
        let fun = c["fn"].as_str().unwrap();
        let got: Result<f64> = match fun {
            "RegIncBeta" => reg_inc_beta(arg(0), arg(1), arg(2)),
            "InvRegIncBeta" => inv_reg_inc_beta(arg(0), arg(1), arg(2)),
            "GammaIncReg" => gamma_inc_reg(arg(0), arg(1)),
            "GammaIncRegComp" => igam_c(arg(0), arg(1)),
            "GammaIncRegInv" => gamma_inc_reg_inv(arg(0), arg(1)),
            "GammaIncRegCompInv" => igam_i(arg(0), arg(1)),
            "Lbeta" => Ok(lbeta(arg(0), arg(1))),
            "FProb" => Ok(f_prob(arg(0), arg(1), arg(2))),
            "StudentsTCDF" => students_t_cdf(arg(0), 0.0, 1.0, arg(1)),
            "StudentsTQuantile" => students_t_quantile(arg(0), 0.0, 1.0, arg(1)),
            other => panic!("unknown function {other}"),
        };
        total += 1;
        let ok = match (&got, c.get("out"), c.get("panic")) {
            (Ok(g), Some(w), _) => {
                let w = f64_of(w);
                g.to_bits() == w.to_bits() || (g.is_nan() && w.is_nan())
            }
            (Err(e), _, Some(p)) => e.code == ErrorCode::Panic && e.message == p.as_str().unwrap(),
            _ => false,
        };
        if !ok && failures.len() < 20 {
            let want = c.get("out").map_or_else(
                || format!("panic {}", c["panic"]),
                |w| format!("{:?}", f64_of(w)),
            );
            failures.push(format!("{fun}{a:?}: got {got:?}, want {want}"));
        }
        if !ok && failures.len() >= 20 {
            failures.push(String::new());
        }
    }
    let shown: Vec<&String> = failures.iter().filter(|f| !f.is_empty()).collect();
    assert!(
        failures.is_empty(),
        "{} of {total} differ from gonum:\n{}",
        failures.len(),
        shown
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
}
