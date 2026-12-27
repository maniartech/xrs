//! Go's `fmt` and `strconv` formatting, as far as xlib uses them.
//!
//! Rust's `{}` prints floats differently from Go: never in exponent form, and
//! `inf` instead of `+Inf`. xlib's text results and error messages come from
//! Go's formatting, so they're reproduced here. Adapted from uexl-rs's
//! `fmt_go.rs`.
//!
//! | Go | Here |
//! |---|---|
//! | `strconv.FormatFloat(f, 'g', -1, 64)`, `%v`, `%g` | [`float_g`] |
//! | `strconv.FormatFloat(f, 'f', -1, 64)` | [`float_f_shortest`] |
//! | `strconv.FormatFloat(f, 'f', prec, 64)`, `%.Nf` | [`float_f`] |
//! | `strconv.FormatInt(i, base)` | [`format_int`] |
//! | `fmt.Sprintf("%v", x)` of a Go `any` | [`value_v`] |
//! | `fmt.Sprintf("%T", x)` | [`type_name`] |
//!
//! `tests/data/go/floats.jsonl` and `values.jsonl` hold Go's own answers
//! (recorded by `tools/goprobe`); the tests below compare against them.

use std::fmt::Write as _;

use crate::Value;

/// The shortest decimal digits that round-trip a finite, non-negative `f`,
/// as `0.DIGITS × 10^dp` (Go's `decimalSlice`). Zero has no digits.
struct Shortest {
    digits: Vec<u8>,
    dp: i32,
}

impl Shortest {
    fn new(f: f64) -> Self {
        // `{:e}` gives Rust's shortest round-trip digits, e.g. "1.234567e6".
        let (digits, exp) = sci_digits(&format!("{f:e}"));
        if digits == b"0" {
            return Self {
                digits: Vec::new(),
                dp: 0,
            };
        }
        // Rust and Go agree on the shortest length and, nearly always, the
        // digits. They differ when two candidates of that length are exactly
        // equally close to `f`: Go takes the one ending in an even digit,
        // Rust the larger. That can only happen at 16 or 17 digits.
        let digits = if digits.len() >= 16 {
            even_tie(f, &digits, exp).unwrap_or(digits)
        } else {
            digits
        };
        Self {
            digits,
            dp: exp + 1,
        }
    }
}

/// Splits Rust's `{:e}` output ("1.25e-3") into its digits and exponent.
fn sci_digits(s: &str) -> (Vec<u8>, i32) {
    let (mantissa, exp) = s.split_once('e').unwrap_or((s, "0"));
    let digits = mantissa.bytes().filter(u8::is_ascii_digit).collect();
    (digits, exp.parse().unwrap_or(0))
}

/// If `f` lies exactly halfway between two `digits.len()`-digit decimals,
/// returns the one Go prints: the one ending in an even digit, provided it
/// still parses back to `f`.
fn even_tie(f: f64, digits: &[u8], exp: i32) -> Option<Vec<u8>> {
    let n = digits.len();
    // An f64's exact decimal value has at most 767 significant digits, so
    // 800 gives all of them.
    let (exact, exact_exp) = sci_digits(&format!("{f:.800e}"));
    if exact_exp != exp {
        return None;
    }
    let (head, tail) = (exact.get(..n)?, exact.get(n..)?);
    let (first, rest) = tail.split_first()?;
    if *first != b'5' || rest.iter().any(|&d| d != b'0') {
        return None; // not exactly halfway
    }
    let lo = head.to_vec();
    let mut hi = lo.clone();
    for d in hi.iter_mut().rev() {
        if *d == b'9' {
            *d = b'0';
        } else {
            *d += 1;
            break;
        }
    }
    if hi.first() == Some(&b'0') {
        return None; // 99…9 + 1 carries into a new digit
    }
    let even = if lo.last().is_some_and(|d| d % 2 == 0) {
        lo
    } else {
        hi
    };
    if even == digits {
        return None;
    }
    let text: String = even.iter().map(|&b| char::from(b)).collect();
    let back: f64 = format!("0.{text}e{}", exp + 1).parse().ok()?;
    (back == f).then_some(even)
}

fn push_digits(out: &mut String, digits: &[u8]) {
    out.extend(digits.iter().map(|&b| char::from(b)));
}

fn push_zeros(out: &mut String, n: usize) {
    out.extend(std::iter::repeat_n('0', n));
}

/// `d[.ddd]e±XX`, with at least two exponent digits.
fn push_exponent_form(out: &mut String, s: &Shortest) {
    let (first, rest) = s.digits.split_first().unwrap_or((&b'0', &[]));
    out.push(char::from(*first));
    if !rest.is_empty() {
        out.push('.');
        push_digits(out, rest);
    }
    let exp = if s.digits.is_empty() { 0 } else { s.dp - 1 };
    out.push('e');
    out.push(if exp < 0 { '-' } else { '+' });
    let abs = exp.unsigned_abs();
    if abs < 10 {
        out.push('0');
    }
    let _ = write!(out, "{abs}");
}

/// The digits laid out without an exponent (Go's `fmtF`).
fn push_fixed_form(out: &mut String, s: &Shortest) {
    let d = &s.digits;
    if s.dp <= 0 {
        out.push('0');
        if !d.is_empty() {
            out.push('.');
            push_zeros(out, s.dp.unsigned_abs() as usize);
            push_digits(out, d);
        }
        return;
    }
    let dp = s.dp.unsigned_abs() as usize;
    match (d.get(..dp), d.get(dp..)) {
        (Some(int), Some(frac)) if !frac.is_empty() => {
            push_digits(out, int);
            out.push('.');
            push_digits(out, frac);
        }
        _ => {
            push_digits(out, d);
            push_zeros(out, dp.saturating_sub(d.len()));
        }
    }
}

/// Writes NaN/±Inf the way Go does, and returns whether `f` was one.
fn push_non_finite(out: &mut String, f: f64) -> bool {
    if f.is_nan() {
        out.push_str("NaN");
    } else if f == f64::INFINITY {
        out.push_str("+Inf");
    } else if f == f64::NEG_INFINITY {
        out.push_str("-Inf");
    } else {
        return false;
    }
    true
}

/// Go's `strconv.FormatFloat(f, 'g', -1, 64)`, which is also `%v` and `%g`.
///
/// Shortest round-trip digits, in exponent form when the decimal exponent is
/// below -4 or at least 6 (for the shortest form, Go's `ftoa` decides with
/// precision 6): `123456` and `0.0001`, but `1e+06`, `1.234567e+06`, `1e-05`.
pub(crate) fn write_float_g(out: &mut String, f: f64) {
    if push_non_finite(out, f) {
        return;
    }
    if f.is_sign_negative() {
        out.push('-');
    }
    let s = Shortest::new(f.abs());
    let exp = s.dp - 1;
    if (-4..6).contains(&exp) {
        push_fixed_form(out, &s);
    } else {
        push_exponent_form(out, &s);
    }
}

/// [`write_float_g`] into a new `String`.
pub(crate) fn float_g(f: f64) -> String {
    let mut s = String::new();
    write_float_g(&mut s, f);
    s
}

/// Go's `strconv.FormatFloat(f, 'f', -1, 64)`: shortest digits, never an exponent.
pub(crate) fn float_f_shortest(f: f64) -> String {
    let mut out = String::new();
    if push_non_finite(&mut out, f) {
        return out;
    }
    if f.is_sign_negative() {
        out.push('-');
    }
    push_fixed_form(&mut out, &Shortest::new(f.abs()));
    out
}

/// Go's `strconv.FormatFloat(f, 'f', prec, 64)` and `%.{prec}f`.
///
/// Both languages round the exact binary value, half to even, so Rust's
/// `{:.prec$}` agrees; only NaN and ±Inf need Go's spelling.
pub(crate) fn float_f(f: f64, prec: usize) -> String {
    let mut out = String::new();
    if !push_non_finite(&mut out, f) {
        let _ = write!(out, "{f:.prec$}");
    }
    out
}

/// Go's `strconv.FormatInt(i, base)` for a base from 2 to 36 (lowercase
/// letters). Returns `None` for any other base, where Go panics.
pub(crate) fn format_int(i: i64, base: u32) -> Option<String> {
    if !(2..=36).contains(&base) {
        return None;
    }
    let mut n = i.unsigned_abs();
    let mut digits = Vec::new();
    loop {
        let d = u32::try_from(n % u64::from(base)).unwrap_or(0);
        digits.push(char::from_digit(d, base).unwrap_or('?'));
        n /= u64::from(base);
        if n == 0 {
            break;
        }
    }
    if i < 0 {
        digits.push('-');
    }
    Some(digits.iter().rev().collect())
}

/// Go's `fmt.Sprintf("%v", x)` (and `%+v`, which only differs for structs)
/// for the Go value a [`Value`] stands for:
///
/// | Value | Go value | `%v` |
/// |---|---|---|
/// | `Null` | `nil` | `<nil>` |
/// | `Number` | `float64` | [`float_g`] |
/// | `Int` | `int` | decimal |
/// | `Bool` | `bool` | `true`/`false` |
/// | `Str` | `string` | the string |
/// | `DateTime` | `time.Time` (UTC) | `2024-01-01 00:00:00.5 +0000 UTC` |
/// | `Error` | `*core.Error` or plain `error` | `Error()`: `[code] message`, or the plain message |
/// | `Array` | `[]any` | `[a b c]` |
/// | `Map` | `map[string]any` | `map[k1:v1 k2:v2]`, keys sorted |
/// | `Other` | anything else | its recorded text |
pub(crate) fn value_v(v: &Value) -> String {
    let mut out = String::new();
    write_value_v(&mut out, v);
    out
}

/// [`value_v`], appending to `out`.
pub(crate) fn write_value_v(out: &mut String, v: &Value) {
    match v {
        Value::Null => out.push_str("<nil>"),
        Value::Number(f) => write_float_g(out, *f),
        Value::Int(i) => {
            let _ = write!(out, "{i}");
        }
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Str(s) => out.push_str(s),
        Value::DateTime(ms) => super::time::write_time_string(out, *ms),
        // `%v` calls Error(): `[code] message` for a *core.Error (whose
        // Message the Value holds), the bare message for a plain error.
        Value::Error { code, message } if *code == crate::ErrorCode::Unspecified => {
            out.push_str(message);
        }
        Value::Error { code, message } => {
            let _ = write!(out, "[{}] {message}", code.as_go());
        }
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                write_value_v(out, item);
            }
            out.push(']');
        }
        Value::Map(pairs) => {
            // fmt prints maps sorted by key.
            let mut sorted: Vec<&(String, Value)> = pairs.iter().collect();
            sorted.sort_by(|a, b| a.0.cmp(&b.0));
            out.push_str("map[");
            for (i, (k, v)) in sorted.into_iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                out.push_str(k);
                out.push(':');
                write_value_v(out, v);
            }
            out.push(']');
        }
        Value::Other { text, .. } => out.push_str(text),
    }
}

/// Go's `fmt.Sprintf("%T", x)` for the Go value a [`Value`] stands for.
pub(crate) fn type_name(v: &Value) -> &str {
    match v {
        Value::Null => "<nil>",
        Value::Number(_) => "float64",
        Value::Int(_) => "int",
        Value::Bool(_) => "bool",
        Value::Str(_) => "string",
        Value::DateTime(_) => "time.Time",
        Value::Error { code, .. } if *code == crate::ErrorCode::Unspecified => {
            "*errors.errorString"
        }
        Value::Error { .. } => "*core.Error",
        Value::Array(_) => "[]interface {}",
        Value::Map(_) => "map[string]interface {}",
        Value::Other { go_type, .. } => go_type,
    }
}
