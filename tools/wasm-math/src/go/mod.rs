//! xrs's `go` module, reduced to what the math port needs. Paths are
//! relative to this directory.

#[path = "../../../../src/go/int.rs"]
pub(crate) mod int;
#[path = "../../../../src/go/math/mod.rs"]
pub(crate) mod math;
