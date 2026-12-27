//! The Go runtime and standard-library behaviour that xlib's answers depend
//! on, reproduced in Rust: float formatting and parsing, float-to-int
//! conversion, `time.Time` printing, and byte strings and case mapping.
//!
//! Each module says which Go code it copies. `tools/goprobe` records Go's own
//! answers into `tests/data/go/`, and `tests.rs` checks these modules
//! against them.

pub(crate) mod any;
pub(crate) mod fmt;
pub(crate) mod int;
pub(crate) mod math;
pub(crate) mod parse;
pub(crate) mod sort;
pub(crate) mod strings;
pub(crate) mod time;

#[cfg(test)]
mod tests;
