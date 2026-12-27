//! Go's strings are bytes, Rust's are UTF-8: the conversions between them
//! that xlib's `text` package depends on, and Go's case mapping.
//!
//! Go slices strings at byte offsets (`s[:n]`), which can cut a character
//! in half. xlib then repairs the result with `utils.ToUTF16String`, which
//! turns each byte that isn't part of a valid UTF-8 sequence into U+FFFD.
//! [`lossy`] does the same. (Rust's `String::from_utf8_lossy` differs: it
//! replaces a cut-off sequence with one U+FFFD, not one per byte.)
//!
//! Checked against Go's answers in `tests/data/go/strings.jsonl` and
//! `case.jsonl` (recorded by `tools/goprobe`).

/// Go's `string([]rune(string(b)))`, which is also what xlib's
/// `utils.ToUTF16String` returns: valid UTF-8 kept, and each other byte
/// replaced by U+FFFD.
pub(crate) fn lossy(b: &[u8]) -> String {
    let mut out = String::with_capacity(b.len());
    for chunk in b.utf8_chunks() {
        out.push_str(chunk.valid());
        // An invalid chunk is a cut-off sequence or a stray byte; Go's
        // decoder rejects it one byte at a time.
        for _ in chunk.invalid() {
            out.push(char::REPLACEMENT_CHARACTER);
        }
    }
    out
}

/// Go's `string(r)` for a rune: U+FFFD for a negative number, a surrogate,
/// or anything above U+10FFFF.
pub(crate) fn rune_string(r: i32) -> String {
    u32::try_from(r)
        .ok()
        .and_then(char::from_u32)
        .unwrap_or(char::REPLACEMENT_CHARACTER)
        .to_string()
}

/// Go's `strings.ToUpper`: `unicode.ToUpper` on each character.
pub(crate) fn to_upper(s: &str) -> String {
    s.chars().map(upper).collect()
}

/// Go's `strings.ToLower`: `unicode.ToLower` on each character.
pub(crate) fn to_lower(s: &str) -> String {
    s.chars().map(lower).collect()
}

/// Go's `unicode.ToUpper`: Unicode's *simple* uppercase mapping, one
/// character to one. Rust's `char::to_uppercase` gives the *full* mapping,
/// which is several characters for some (`ß` → `SS`); Go leaves most of
/// those unchanged, except 27 Greek letters with a subscript iota, which it
/// maps to their single titlecase letter (`ᾳ` → `ᾼ`).
pub(crate) fn upper(c: char) -> char {
    let greek = match c {
        '\u{1F80}'..='\u{1F87}' | '\u{1F90}'..='\u{1F97}' | '\u{1FA0}'..='\u{1FA7}' => {
            char::from_u32(u32::from(c) + 8)
        }
        '\u{1FB3}' => Some('\u{1FBC}'),
        '\u{1FC3}' => Some('\u{1FCC}'),
        '\u{1FF3}' => Some('\u{1FFC}'),
        _ => None,
    };
    greek.unwrap_or_else(|| single(c.to_uppercase(), c))
}

/// Go's `unicode.ToLower`: the simple lowercase mapping. The one character
/// whose full mapping is longer but whose simple mapping isn't itself is
/// `İ` (U+0130), which Go lowers to a plain `i`.
pub(crate) fn lower(c: char) -> char {
    if c == '\u{130}' {
        return 'i';
    }
    single(c.to_lowercase(), c)
}

/// The mapping if it's one character, else `c` unchanged.
fn single(mut it: impl Iterator<Item = char>, c: char) -> char {
    match (it.next(), it.next()) {
        (Some(m), None) => m,
        _ => c,
    }
}
