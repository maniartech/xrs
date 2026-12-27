//! Ports of xlib's `internal` packages.
//!
//! Only `internal/utils` is used by the public packages. `internal/text` and
//! `internal/information` aren't imported anywhere in xlib, so they aren't
//! ported.

pub(crate) mod utils;
