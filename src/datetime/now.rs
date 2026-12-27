//! Go `datetime/now.go`.

use crate::Result;

/// Go `datetime.Now`. Now returns the current date and time.
///
/// Go signature: `func Now() time.Time`
///
/// The clock is [`crate::host::set_clock`]'s, or the system's.
pub fn now() -> Result<i64> {
    crate::host::now_ms()
}
