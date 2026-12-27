//! xlib, maniartech's Go library of Excel functions, ported to Rust.
//!
//! The public API is the same as uexl-rs's `xlib` crate, which calls the Go
//! code through cgo, so the two are interchangeable: each Go package is a
//! module, and each function keeps its Go name in snake_case. Go
//! `calc.Round` is [`calc::round`], `statistics.StdevP` is
//! [`statistics::stdev_p`].
//!
//! Every function returns [`Result`], with xlib's errors as [`Error`]. The
//! answers must match Go's bit for bit: `tests/vectors.rs` replays calls
//! recorded in Go against every ported function.
//!
//! **Work in progress.** A function that hasn't been ported yet returns an
//! error with code [`ErrorCode::NotImplemented`]. `tests/ported.txt` lists
//! the ported ones, and `PORT-PLAN.md` has the plan and the status.
//!
//! Types, as in the `xlib` crate:
//!
//! | Go | Rust |
//! |---|---|
//! | `float64`, `int`, `int64`, `bool` | `f64`, `i64`, `i64`, `bool` |
//! | `string` | `&str` in, `String` out |
//! | `[]float64`, `...float64` | `&[f64]` in, `Vec<f64>` out |
//! | `[][]float64` | `&[&[f64]]` in, `Vec<Vec<f64>>` out |
//! | `time.Time` | `i64` Unix milliseconds, UTC |
//! | `complex128` | [`Complex`] |
//! | `error` | `Err(`[`Error`]`)` |
//! | `any`, `[]any`, `...any` | [`Value`], `&[Value]` |

pub mod calc;
pub mod datetime;
pub mod engineering;
mod error;
pub mod finance;
// Used by the packages as they're ported; until then some items are unused.
#[allow(dead_code)]
mod go;
pub mod host;
pub mod information;
#[allow(dead_code)]
mod internal;
pub mod logical;
mod special;
pub mod statistics;
pub mod text;
mod value;

pub use error::{Error, ErrorCode, Result};
pub use value::{Complex, Value};
