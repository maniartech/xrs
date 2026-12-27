//! Go `datetime/now.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `datetime.Now`. Now returns the current date and time.
///
/// Go signature: `func Now() time.Time`
pub fn now() -> Result<i64> {
    Err(Error::not_ported("datetime.Now"))
}
