//! Go `calc/not_implemented.go`.

use crate::{Error, Result};

/// Go `calc.Aggregate`. Aggregate is not yet implemented.
///
/// Go signature: `func Aggregate() error`
pub fn aggregate() -> Result<()> {
    Err(Error::not_implemented())
}
