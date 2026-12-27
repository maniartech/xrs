//! Go `text/contains.go`.

use crate::Result;

/// Go `text.Contains`.
///
/// Go signature: `func Contains(a []string, x string) bool`
pub fn contains(a: &[&str], x: &str) -> Result<bool> {
    Ok(a.contains(&x))
}
