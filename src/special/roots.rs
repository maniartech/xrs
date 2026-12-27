//! gonum `mathext/roots.go`: `falsePosition`, the root finder behind
//! `GammaIncRegInv`.

use crate::go::math::max;
use crate::{Error, Result};

/// How [`false_position`] stopped (`fSolveResult`).
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub(super) enum Solve {
    Exact,
    Converged,
    MaxIterations,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum State {
    Bisect,
    FalseP,
}

/// `falsePosition`: the Illinois variant of regula falsi, starting with
/// bisection until the bracket is narrower than `bisect_til`. Returns
/// (how it stopped, best x, f(best x), bracket width).
#[allow(clippy::too_many_arguments)]
pub(super) fn false_position(
    mut x1: f64,
    mut x2: f64,
    mut f1: f64,
    mut f2: f64,
    abs_err: f64,
    rel_err: f64,
    mut bisect_til: f64,
    f: impl Fn(f64) -> Result<f64>,
) -> Result<(Solve, f64, f64, f64)> {
    if f1 * f2 >= 0.0 {
        return Err(Error::go_panic(
            "Initial interval is not a bounding interval",
        ));
    }
    const MAX_ITERATIONS: usize = 100;
    const BISECT_ITER: usize = 4;
    const BISECT_WIDTH: f64 = 4.0;
    let mut state = if bisect_til > 0.0 {
        State::Bisect
    } else {
        State::FalseP
    };
    let mut gamma = 1.0;
    let mut w = (x2 - x1).abs();
    let mut last_bisect_width = w;
    let mut n_false_p = 0;
    let (mut x3, mut f3) = (0.0, 0.0);
    for _ in 0..MAX_ITERATIONS {
        match state {
            State::Bisect => {
                x3 = 0.5 * (x1 + x2);
                if x3 == x1 || x3 == x2 {
                    let best_f = if x3 == x1 { f1 } else { f2 };
                    return Ok((Solve::Converged, x3, best_f, w));
                }
                f3 = f(x3)?;
                if f3 == 0.0 {
                    return Ok((Solve::Exact, x3, f3, w));
                }
                if f3 * f2 < 0.0 {
                    x1 = x2;
                    f1 = f2;
                }
                x2 = x3;
                f2 = f3;
                w = (x2 - x1).abs();
                last_bisect_width = w;
                if bisect_til > 0.0 {
                    if w < bisect_til {
                        bisect_til = -1.0;
                        gamma = 1.0;
                        n_false_p = 0;
                        state = State::FalseP;
                    }
                } else {
                    gamma = 1.0;
                    n_false_p = 0;
                    state = State::FalseP;
                }
            }
            State::FalseP => {
                let s12 = (f2 - gamma * f1) / (x2 - x1);
                x3 = x2 - f2 / s12;
                f3 = f(x3)?;
                if f3 == 0.0 {
                    return Ok((Solve::Exact, x3, f3, w));
                }
                n_false_p += 1;
                if f3 * f2 < 0.0 {
                    gamma = 1.0;
                    x1 = x2;
                    f1 = f2;
                } else {
                    let mut g = 1.0 - f3 / f2;
                    if g <= 0.0 {
                        g = 0.5;
                    }
                    gamma *= g;
                }
                x2 = x3;
                f2 = f3;
                w = (x2 - x1).abs();
                if n_false_p > BISECT_ITER {
                    if w * BISECT_WIDTH > last_bisect_width {
                        state = State::Bisect;
                    }
                    n_false_p = 0;
                    last_bisect_width = w;
                }
            }
        }
        let tol = abs_err + rel_err * max(max(x1.abs(), x2.abs()), 1.0);
        if w <= tol {
            if f1.abs() < f2.abs() {
                return Ok((Solve::Converged, x1, f1, w));
            }
            return Ok((Solve::Converged, x2, f2, w));
        }
    }
    Ok((Solve::MaxIterations, x3, f3, w))
}
