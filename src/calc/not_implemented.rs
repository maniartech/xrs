//! Go `calc/not_implemented.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `calc.Aggregate`. Aggregate is not yet implemented.
///
/// Go signature: `func Aggregate() error`
pub fn aggregate() -> Result<()> {
    Err(Error::not_ported("calc.Aggregate"))
}
