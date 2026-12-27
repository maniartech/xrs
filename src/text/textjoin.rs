//! Go `text/textjoin.go`.

use crate::Result;

/// Go `text.TextJoin`. TextJoin combines text from multiple strings with a delimiter between each value.
///
/// Go signature: `func TextJoin(delimiter string, ignoreEmpty bool, texts ...string) string`
pub fn text_join(delimiter: &str, ignore_empty: bool, texts: &[&str]) -> Result<String> {
    if ignore_empty {
        let kept: Vec<&str> = texts.iter().copied().filter(|s| !s.is_empty()).collect();
        return Ok(kept.join(delimiter));
    }
    Ok(texts.join(delimiter))
}
