//! Go's `math` package, ported: the functions xlib calls whose results
//! aren't exactly defined by IEEE 754 (and the helpers they use).
//!
//! Rust's `f64::exp`, `ln`, `powf`, `sin`, … call the platform's C library,
//! which differs from Go's algorithms in the last bits, and from one target
//! to another (glibc on Linux, a musl port on wasm32). These ports give
//! Go's bits on every target. `sqrt`, `abs`, `floor`, `ceil`, `trunc`,
//! `round` and `copysign` are exact in both languages, so Rust's are used.
//!
//! Go uses assembly for `Exp`, `Log` and `Hypot` on amd64, with different
//! results from its pure-Go fallbacks; `exp.rs` ports the assembly. Every
//! function is checked against Go's own answers in
//! `tests/data/go/math/*.bin` (recorded by `tools/goprobe`).
//!
//! Ported from Go 1.27's `src/math` (BSD-3, see NOTICE), which in turn
//! comes mostly from FreeBSD's msun and Cephes.

// Constants are kept digit for digit as Go's source writes them, so they
// can be checked against it, even where an f64 holds fewer digits or Rust
// has a named constant with the same value.
#![allow(clippy::excessive_precision, clippy::approx_constant)]

mod atan;
mod bits;
pub(crate) mod cmplx;
mod erf;
mod exp;
mod gamma;
mod hyper;
mod j0;
mod j1;
mod jn;
mod log1p;
mod pow;
mod trig;

// The xlib ports (X3 onwards) call these; until then only the tests do.
#[allow(unused_imports)]
pub(crate) use atan::{acos, asin, atan, atan2};
#[allow(unused_imports)]
pub(crate) use bits::{fmod, frexp, inf, is_inf, ldexp, max, min, modf, nan};
#[allow(unused_imports)]
pub(crate) use erf::{erf, erfc, erfcinv, erfinv};
#[allow(unused_imports)]
pub(crate) use exp::{exp, hypot, log, log10};
#[allow(unused_imports)]
pub(crate) use gamma::{gamma, lgamma};
#[allow(unused_imports)]
pub(crate) use hyper::{acosh, asinh, atanh, cosh, sinh, tanh};
#[allow(unused_imports)]
pub(crate) use j0::{j0, y0};
#[allow(unused_imports)]
pub(crate) use j1::{j1, y1};
#[allow(unused_imports)]
pub(crate) use jn::{jn, yn};
#[allow(unused_imports)]
pub(crate) use log1p::{expm1, log1p};
#[allow(unused_imports)]
pub(crate) use pow::{pow, pow10};
#[allow(unused_imports)]
pub(crate) use trig::{cos, sin, sincos, tan};

#[cfg(test)]
mod tests;
