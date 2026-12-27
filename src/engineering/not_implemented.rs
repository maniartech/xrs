//! Go `engineering/not_implemented.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `engineering.BesselK`. BesselK is not yet implemented.
///
/// Go signature: `func BesselK() error`
pub fn bessel_k() -> Result<()> {
    Err(Error::not_ported("engineering.BesselK"))
}
