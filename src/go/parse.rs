//! Go's `strconv` parsing: `ParseFloat`, `ParseInt` and `Atoi`.
//!
//! Ported from Go 1.27's `internal/strconv` (atof.go, atoi.go; BSD-3, see
//! NOTICE). Go accepts things Rust's `str::parse` doesn't (hex floats,
//! `_` separators, `0x`/`0o`/`0b` prefixes with base 0) and rejects things
//! Rust accepts, and its errors carry a value that xlib sometimes uses.

/// Why a parse failed (Go's `strconv.ErrSyntax` / `ErrRange`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NumError {
    /// Not a number in the requested syntax.
    Syntax,
    /// A valid number outside the type's range.
    Range,
}

/// Go's `strconv.ParseFloat(s, 64)`.
///
/// Like Go, a range error comes with ±Inf. Values too small to represent
/// round to ±0 without an error.
pub(crate) fn parse_float(s: &str) -> (f64, Option<NumError>) {
    if let Some((f, n)) = special(s) {
        return if n == s.len() {
            (f, None)
        } else {
            (0.0, Some(NumError::Syntax))
        };
    }
    let Some(r) = read_float(s.as_bytes()) else {
        return (0.0, Some(NumError::Syntax));
    };
    if r.end != s.len() {
        return (0.0, Some(NumError::Syntax));
    }
    if r.hex {
        return atof_hex(r.mantissa, r.exp, r.neg, r.trunc);
    }
    // A valid decimal literal. Rust's parser rounds correctly, as Go's
    // does, so the bits agree; it only needs Go's separators removed.
    let digits: String = s.chars().filter(|&c| c != '_').collect();
    match digits.parse::<f64>() {
        Ok(f) if f.is_infinite() => (f, Some(NumError::Range)),
        Ok(f) => (f, None),
        Err(_) => (0.0, Some(NumError::Syntax)),
    }
}

/// Go `special`: a prefix of `s` that is `[+-]inf`, `[+-]infinity` or `nan`
/// (any case), with its length.
fn special(s: &str) -> Option<(f64, usize)> {
    let b = s.as_bytes();
    let (sign, nsign, rest) = match b.first()? {
        b'+' => (1.0, 1, b.get(1..)?),
        b'-' => (-1.0, 1, b.get(1..)?),
        b'n' | b'N' => {
            return (common_prefix_ignore_case(b, b"nan") == 3).then_some((f64::NAN, 3));
        }
        _ => (1.0, 0, b),
    };
    match rest.first() {
        Some(b'i' | b'I') => {}
        _ => return None,
    }
    let mut n = common_prefix_ignore_case(rest, b"infinity");
    if 3 < n && n < 8 {
        n = 3;
    }
    (n == 3 || n == 8).then_some((sign * f64::INFINITY, nsign + n))
}

fn common_prefix_ignore_case(s: &[u8], prefix: &[u8]) -> usize {
    s.iter()
        .zip(prefix)
        .take_while(|(a, b)| a.eq_ignore_ascii_case(b))
        .count()
}

fn lower(c: u8) -> u8 {
    c | (b'x' - b'X')
}

/// What Go's `readFloat` found.
struct ReadFloat {
    mantissa: u64,
    exp: i64,
    neg: bool,
    trunc: bool,
    hex: bool,
    /// How many bytes form the number.
    end: usize,
}

/// Go `readFloat`: scans a decimal or hex float literal at the start of `s`.
fn read_float(s: &[u8]) -> Option<ReadFloat> {
    let at = |i: usize| s.get(i).copied();
    let mut i = 0;
    let mut neg = false;
    let mut underscores = false;
    match at(i)? {
        b'+' => i += 1,
        b'-' => {
            i += 1;
            neg = true;
        }
        _ => {}
    }

    let mut base: u64 = 10;
    let mut max_mant_digits = 19; // 10^19 fits in u64
    let mut exp_char = b'e';
    let mut hex = false;
    if i + 2 < s.len() && at(i) == Some(b'0') && at(i + 1).map(lower) == Some(b'x') {
        base = 16;
        max_mant_digits = 16; // 16^16 fits in u64
        i += 2;
        exp_char = b'p';
        hex = true;
    }
    let (mut sawdot, mut sawdigits) = (false, false);
    let (mut nd, mut nd_mant, mut dp) = (0_i64, 0_i64, 0_i64);
    let mut mantissa: u64 = 0;
    let mut trunc = false;
    while let Some(c) = at(i) {
        if c == b'_' {
            underscores = true;
        } else if c == b'.' {
            if sawdot {
                break;
            }
            sawdot = true;
            dp = nd;
        } else if c.is_ascii_digit() {
            sawdigits = true;
            if c == b'0' && nd == 0 {
                // Leading zeros don't count.
                dp -= 1;
            } else {
                nd += 1;
                if nd_mant < max_mant_digits {
                    mantissa = mantissa * base + u64::from(c - b'0');
                    nd_mant += 1;
                } else if c != b'0' {
                    trunc = true;
                }
            }
        } else if base == 16 && (b'a'..=b'f').contains(&lower(c)) {
            sawdigits = true;
            nd += 1;
            if nd_mant < max_mant_digits {
                mantissa = mantissa * 16 + u64::from(lower(c) - b'a' + 10);
                nd_mant += 1;
            } else {
                trunc = true;
            }
        } else {
            break;
        }
        i += 1;
    }
    if !sawdigits {
        return None;
    }
    if !sawdot {
        dp = nd;
    }
    if base == 16 {
        dp *= 4;
        nd_mant *= 4;
    }

    if at(i).map(lower) == Some(exp_char) {
        i += 1;
        let mut esign = 1;
        match at(i)? {
            b'+' => i += 1,
            b'-' => {
                i += 1;
                esign = -1;
            }
            _ => {}
        }
        if !at(i)?.is_ascii_digit() {
            return None;
        }
        let mut e: i64 = 0;
        while let Some(c) = at(i) {
            if c == b'_' {
                underscores = true;
            } else if c.is_ascii_digit() {
                if e < 10_000 {
                    e = e * 10 + i64::from(c - b'0');
                }
            } else {
                break;
            }
            i += 1;
        }
        dp += e * esign;
    } else if base == 16 {
        // A hex float needs its p exponent.
        return None;
    }

    let exp = if mantissa == 0 { 0 } else { dp - nd_mant };
    if underscores && !underscore_ok(s.get(..i)?) {
        return None;
    }
    Some(ReadFloat {
        mantissa,
        exp,
        neg,
        trunc,
        hex,
        end: i,
    })
}

/// Go `atofHex` for float64: rounds `mantissa × 2^exp` to the nearest
/// float64, ties to even.
fn atof_hex(mut mantissa: u64, mut exp: i64, neg: bool, trunc: bool) -> (f64, Option<NumError>) {
    const MANTBITS: u32 = 52;
    const EXPBITS: u32 = 11;
    const BIAS: i64 = -1023;
    const MAX_EXP: i64 = (1 << EXPBITS) + BIAS - 2;
    const MIN_EXP: i64 = BIAS + 1;
    exp += i64::from(MANTBITS);

    // Shift mantissa and exponent to bring the representation into range.
    while mantissa != 0 && mantissa >> (MANTBITS + 2) == 0 {
        mantissa <<= 1;
        exp -= 1;
    }
    if trunc {
        mantissa |= 1;
    }
    while mantissa >> (1 + MANTBITS + 2) != 0 {
        mantissa = (mantissa >> 1) | (mantissa & 1);
        exp += 1;
    }
    // A denormal: shift right until the exponent is in range.
    while mantissa > 1 && exp < MIN_EXP - 2 {
        mantissa = (mantissa >> 1) | (mantissa & 1);
        exp += 1;
    }
    // Round using the two low bits.
    let mut round = mantissa & 3;
    mantissa >>= 2;
    round |= mantissa & 1; // round to even
    exp += 2;
    if round == 3 {
        mantissa += 1;
        if mantissa == 1 << (1 + MANTBITS) {
            mantissa >>= 1;
            exp += 1;
        }
    }
    if mantissa >> MANTBITS == 0 {
        // Denormal or zero.
        exp = BIAS;
    }
    let mut err = None;
    if exp > MAX_EXP {
        mantissa = 1 << MANTBITS;
        exp = MAX_EXP + 1;
        err = Some(NumError::Range);
    }
    let mut bits = mantissa & ((1 << MANTBITS) - 1);
    #[allow(clippy::cast_sign_loss)]
    let biased = ((exp - BIAS) & ((1 << EXPBITS) - 1)) as u64;
    bits |= biased << MANTBITS;
    if neg {
        bits |= 1 << 63;
    }
    (f64::from_bits(bits), err)
}

/// Go `underscoreOK`: underscores may only separate digits (or follow a
/// base prefix).
fn underscore_ok(s: &[u8]) -> bool {
    let mut s = s;
    if let Some((b'+' | b'-', rest)) = s.split_first() {
        s = rest;
    }
    let mut saw = b'^';
    let mut i = 0;
    let mut hex = false;
    if let [b'0', p, ..] = s {
        if matches!(lower(*p), b'b' | b'o' | b'x') {
            i = 2;
            saw = b'0'; // the base prefix counts as a digit
            hex = lower(*p) == b'x';
        }
    }
    for &c in s.iter().skip(i) {
        if c.is_ascii_digit() || (hex && (b'a'..=b'f').contains(&lower(c))) {
            saw = b'0';
            continue;
        }
        if c == b'_' {
            if saw != b'0' {
                return false;
            }
            saw = b'_';
            continue;
        }
        if saw == b'_' {
            return false;
        }
        saw = b'!';
    }
    saw != b'_'
}

/// Go's `strconv.ParseUint(s, base, 64)`, for base 0 or 2–36.
fn parse_uint(s: &[u8], base: u32) -> (u64, Option<NumError>) {
    if s.is_empty() {
        return (0, Some(NumError::Syntax));
    }
    let base0 = base == 0;
    let s0 = s;
    let (mut digits, mut base) = (s, base);
    if base0 {
        base = 10;
        if let [b'0', rest @ ..] = s {
            match rest {
                [p, more @ ..] if !more.is_empty() && lower(*p) == b'b' => {
                    (base, digits) = (2, more)
                }
                [p, more @ ..] if !more.is_empty() && lower(*p) == b'o' => {
                    (base, digits) = (8, more)
                }
                [p, more @ ..] if !more.is_empty() && lower(*p) == b'x' => {
                    (base, digits) = (16, more)
                }
                _ => (base, digits) = (8, rest),
            }
        }
    } else if !(2..=36).contains(&base) {
        // Go returns ErrBase; no xlib caller passes such a base.
        return (0, Some(NumError::Syntax));
    }

    let base64 = u64::from(base);
    let cutoff = u64::MAX / base64 + 1;
    let mut underscores = false;
    let mut n: u64 = 0;
    for &c in digits {
        let d = match c {
            b'_' if base0 => {
                underscores = true;
                continue;
            }
            b'0'..=b'9' => c - b'0',
            _ if lower(c).is_ascii_lowercase() => lower(c) - b'a' + 10,
            _ => return (0, Some(NumError::Syntax)),
        };
        if u32::from(d) >= base {
            return (0, Some(NumError::Syntax));
        }
        if n >= cutoff {
            return (u64::MAX, Some(NumError::Range));
        }
        n *= base64;
        let Some(n1) = n.checked_add(u64::from(d)) else {
            return (u64::MAX, Some(NumError::Range));
        };
        n = n1;
    }
    if underscores && !underscore_ok(s0) {
        return (0, Some(NumError::Syntax));
    }
    (n, None)
}

/// Go's `strconv.ParseInt(s, base, 64)`, for base 0 or 2–36.
///
/// Like Go, a range error comes with the nearest limit (`i64::MAX` or
/// `i64::MIN`), and a syntax error with 0. xlib's engineering functions
/// ignore the error and use that value.
pub(crate) fn parse_int(s: &str, base: u32) -> (i64, Option<NumError>) {
    let b = s.as_bytes();
    let (neg, digits) = match b.split_first() {
        None => return (0, Some(NumError::Syntax)),
        Some((b'+', rest)) => (false, rest),
        Some((b'-', rest)) => (true, rest),
        Some(_) => (false, b),
    };
    let (un, err) = parse_uint(digits, base);
    if err == Some(NumError::Syntax) {
        return (0, err);
    }
    const CUTOFF: u64 = 1 << 63;
    if !neg && un >= CUTOFF {
        return (i64::MAX, Some(NumError::Range));
    }
    if neg && un > CUTOFF {
        return (i64::MIN, Some(NumError::Range));
    }
    // un ≤ 2^63 here; 2^63 itself only when negative, which wraps to MIN.
    #[allow(clippy::cast_possible_wrap)]
    let n = un as i64;
    (if neg { n.wrapping_neg() } else { n }, None)
}

/// Go's `strconv.Atoi(s)` (on 64-bit: `ParseInt(s, 10, 64)`, plus a fast
/// path for short strings that gives the same answers).
pub(crate) fn atoi(s: &str) -> (i64, Option<NumError>) {
    parse_int(s, 10)
}
