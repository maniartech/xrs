# Step X1a: Go's runtime behaviour, in Rust

Files:
- `src/go/fmt.rs`: Go's float formatting, `%v` and `%T` of a Go `any`
- `src/go/parse.rs`: `strconv.ParseFloat`, `ParseInt`, `Atoi` (ported from Go's source)
- `src/go/int.rs`: Go's `int(f)` on amd64
- `src/go/time.rs`: Unix ms ⇄ calendar date, and `time.Time`'s `String()`
- `src/error.rs`: `core.NewError`, `NewErrorWithContext` and the sentinel errors
- `src/internal/utils.rs`: `ToFloat64`, `ToInt`, `ToString`, `Sort`, `NotDigit`
- `tools/goprobe/`: a Go program that records Go's answers into `tests/data/go/`
- `src/go/tests.rs`: checks the Rust against those answers

xlib's answers don't only come from its own code. They also depend on how Go prints a
float, parses a string, converts a float to an int, and prints an `any` in an error
message. Rust does each of those differently, so this step copies Go's behaviour before
any xlib function is ported.

## 1. The differences, with examples

| Operation | Go | Rust's default |
|---|---|---|
| print `1234567.0` | `1.234567e+06` | `1234567` |
| print `+∞` | `+Inf` | `inf` |
| `int(NaN)` / `NaN as i64` | `-9223372036854775808` (amd64) | `0` |
| `int(1e19)` / `1e19 as i64` | `-9223372036854775808` (amd64) | `9223372036854775807` |
| parse `"0x1p-2"` | `0.25` | error |
| parse `"1_000"` | `1000` (`_` separates digits, as in Go source) | error |
| parse `"1e400"` | `+Inf` **and** a range error | `inf`, no error |
| `%v` of `map[string]any{"b":2,"a":"x"}` | `map[a:x b:2]` | (no equivalent) |

One more difference turned up while testing, which the next section covers.

## 2. Testing against Go itself

`tools/goprobe` is a small Go program. It runs each operation in Go on a few thousand
inputs, some fixed edge cases and some random from a fixed seed, and writes the answers
as JSON lines:

```json
{"bits":"4120000000000000","g":"1.048576e+06","f":"1048576","v":"1.048576e+06", ...}
```

`src/go/tests.rs` reads each file, runs the Rust version, and lists every case that
differs. The same idea as the vectors, one level down. Floats are stored as their 64 bits
in hex, so nothing is lost converting through decimal.

The first run found **20 floats printed differently**, and they show what this testing is
for. Take `597144756041918.25`. Sixteen digits are enough to identify it, and two
sixteen-digit strings, `597144756041918.2` and `597144756041918.3`, are exactly equally
close. Go picks the one whose last digit is even, and Rust picks the larger. `fmt.rs`
now detects that exact-halfway case and picks the even one. The probe adds 400 such ties
on purpose; without the fix, 180 of them fail.

uexl-rs's `fmt_go.rs`, which this module came from, had the same bug, in UExL's own
number printing: `str(597144756041918.25)`. Its fix (uexl-rs `1a84ee6`) detects the tie
from the bits instead of printing the exact value: with f = m·2^p and m odd, f is exactly
halfway at n digits when p < 0 and p = exp − n. That is up to 200× faster than the
800-digit `format!` here, on the floats that need checking.

`xutils/` in the probe is a **verbatim copy** of xlib's `internal/utils`, because Go
won't let another module import an `internal` package. The probe compares the copy with
the xlib checkout on every run and refuses to continue if they differ.

## 3. `pub(crate)`: visible in the crate, not outside

```rust
pub(crate) fn parse_float(s: &str) -> (f64, Option<NumError>)
```

Go has two visibility levels, set by the first letter's case. Rust has more, and you
choose them explicitly:
- nothing: private to the module;
- `pub(crate)`: anywhere in this crate, but not to users;
- `pub`: public API.

All of `go::` and `internal::` is `pub(crate)`. It's machinery for porting xlib, not
part of xlib's API.

Until a ported function calls them, the compiler warns that these items are unused.
`#[allow(dead_code)]` on `mod go;` and `mod internal;` silences that for now. It comes
off once the packages use them.

## 4. Returning a value *and* an error

Go's `ParseInt` returns both a value and an error, and on a range error the value is
meaningful (the clamped limit). xlib's engineering functions ignore the error and use it:

```go
val, _ := strconv.ParseInt(x, 16, 64)
```

A Rust `Result` is *either* a value *or* an error, so it can't say that. Here the
function returns a tuple instead:

```rust
pub(crate) fn parse_int(s: &str, base: u32) -> (i64, Option<NumError>)
```

`Option<T>` is `Some(value)` or `None`, Rust's way of saying "maybe absent" with no nil
pointers. So `(i64::MAX, Some(NumError::Range))` reads like Go's
`(9223372036854775807, ErrRange)`.

## 5. Reading bytes without indexing

Go's parser indexes everywhere (`s[i]`, `s[1:]`). With `indexing_slicing` denied, the Rust
has three replacements:

```rust
let at = |i: usize| s.get(i).copied();       // Option<u8> instead of a panic
while let Some(c) = at(i) { ... }            // loop until past the end

match b.first()? { b'+' => ..., _ => ... }   // `?` on an Option returns None early

if let [b'0', rest @ ..] = s { ... }         // slice patterns: "starts with '0'"
```

- **`.get(i)`** returns `Option<&T>`.
- **`?` works on `Option`** inside a function that returns `Option`, the same way it
  works on `Result`.
- **Slice patterns** destructure a slice by shape. `[p, more @ ..]` means "first element
  `p`, the rest named `more`". They replace Go's `len(s) >= 3 && s[1] == 'x'` checks, and
  can't go out of bounds.

## 6. `as` casts and Go's `int(f)`

`f as i64` in Rust never panics: it truncates, saturates at the limits, and turns NaN into
0. Go on amd64 compiles `int(f)` to the `CVTTSD2SQ` instruction, which returns
`0x8000000000000000` for anything it can't represent. `go_int` checks the range first and
copies that:

```rust
if (-LIMIT..LIMIT).contains(&f) { f as i64 } else { i64::MIN }
```

NaN fails every comparison, so it lands in the `else` branch with no special case.
`(-LIMIT..LIMIT)` is a range value, and `.contains` checks `-LIMIT <= f && f < LIMIT`.

## 7. Unit tests inside the crate

```rust
// src/go/mod.rs
#[cfg(test)]
mod tests;
```

`#[cfg(test)]` compiles the module only for `cargo test`. Being inside the crate, it can
call `pub(crate)` items, like a Go `_test.go` file in the same package. The tests under
`tests/` are like `package foo_test`: they only see the public API.

## 8. A quirk carried over on purpose

`utils.ToFloat64` turns anything it doesn't recognise into text with `%v` and then parses
that. So a date passed where a number belongs gives this error:

```
[unsupported-type] cannot convert value to float64: map[type:time.Time value:2024-01-01 00:00:00 +0000 UTC]
```

To match the vectors, xrs builds exactly that message: `time.rs` prints Go's time format,
and `fmt.rs` prints the context map with sorted keys.
