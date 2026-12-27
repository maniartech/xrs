//! Go `engineering/not_implemented.go`.

use crate::{Error, Result};

/// Go `engineering.BesselK`. BesselK is not yet implemented.
///
/// Go signature: `func BesselK() error`
pub fn bessel_k() -> Result<()> {
    Err(Error::not_implemented())
}
