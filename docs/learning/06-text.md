# Step X5: `text`

Files:
- `src/text/`: all 29 functions
- `src/go/strings.rs`: Go's byte strings repaired into UTF-8 (`lossy`), `string(rune)`, and
  Go's case mapping
- `src/go/int.rs`: `go_int32`, Go's `rune(f)` for a float
- `tools/goprobe/strings.go`: Go's answers for those, in `tests/data/go/case.jsonl` and
  `strings.jsonl`
- uexl-rs `xlib-ffi/cases/text.jsonl`: 39 curated cases

The text package is small (about 1,200 lines of Go) and every function is short. The work is
in the difference between a Go `string` and a Rust `str`. All 373 vectors passed on the
first run, because the Go behaviour was checked in isolation first (§5).

## 1. A Go string is bytes; a Rust `str` is UTF-8

A Go `string` is any sequence of bytes. UTF-8 is only a convention: `s[i]` is a byte,
`len(s)` counts bytes, and `s[:n]` cuts at byte `n` even in the middle of a character.
A Rust `str` is always valid UTF-8. `&s[..n]` panics if `n` isn't on a character
boundary, so you can't build a broken string by slicing.

xlib slices by bytes all the time, even where Excel counts characters:

```go
func Left(input string, num float64) string {
	numInt := int(num)
	...
	return utils.ToUTF16String(input[:numInt])
}
```

`Left("Héllo", 2)` takes the bytes `H` and the first byte of `é` (`0xC3`). Then
`ToUTF16String` repairs that with `[]rune(s)`, which turns each byte that isn't part of a
valid sequence into U+FFFD. The result is `"H�"`. That's not what Excel does
(`LEFT("Héllo", 2)` is `"Hé"`), but it's what Go does, and xrs matches Go.

In Rust, the slice has to be a byte slice (`&[u8]`), which can be cut anywhere. Then
`lossy` repairs it:

```rust
pub(crate) fn lossy(b: &[u8]) -> String {
    let mut out = String::with_capacity(b.len());
    for chunk in b.utf8_chunks() {
        out.push_str(chunk.valid());
        for _ in chunk.invalid() {
            out.push(char::REPLACEMENT_CHARACTER);
        }
    }
    out
}
```

Why not `String::from_utf8_lossy`? It follows the WHATWG rule: a cut-off sequence such as
`E6 97` (the first two bytes of `日`) becomes *one* U+FFFD. Go's decoder rejects it one byte
at a time and gives two. `utf8_chunks` hands over the invalid run, and pushing one U+FFFD
per byte reproduces Go. Go never joins bytes inside such a run into a valid character,
because each run is a cut-off start or a stray continuation byte.

Each function counts in its own way, and the port copies each one:

| Function | Counts in |
|---|---|
| `Left`, `Mid`, `Search` | bytes |
| `Right` | starts at the UTF-16 length minus `num`, used as a byte offset |
| `Len`, `Replace` | UTF-16 units (Rust: `encode_utf16`) |
| `Find`, `Code`, `Unicode` | characters |

`Right("👍", 3)` is a fun one: 4 bytes, but 2 UTF-16 units, so the start is `2 − 3 = −1`,
and Go panics with `slice bounds out of range [-1:]`. xrs returns that panic as an error
(`ErrorCode::Panic`, as in X4).

`Replace` works on UTF-16 units and can split a surrogate pair. Go's `utf16.Decode` turns
each lone half into U+FFFD, and so does Rust's `String::from_utf16_lossy`.

## 2. `Proper` and the first byte

```go
split[i] = strings.ToUpper(word[0:1]) + strings.ToLower(word[1:])
```

`word[0:1]` is the first *byte*. For `élan`, that's half of `é`. `strings.ToUpper` maps each
invalid byte to U+FFFD (inside `strings.Map`), and so does `ToLower` for the other half. So
`PROPER("élan")` is `"��lan"` in xlib. In Rust that's
`to_upper(&lossy(first)) + &to_lower(&lossy(rest))`, where `first` comes from
`split_first` on the bytes.

## 3. Case mapping: simple, not full

Go's `strings.ToUpper` applies `unicode.ToUpper` to each character. That's Unicode's
*simple* mapping, always one character to one. Rust's `str::to_uppercase` and
`char::to_uppercase` use the *full* mapping, which can give several characters, and
`str::to_lowercase` also handles the final sigma:

| | Go | Rust `str::to_*case` |
|---|---|---|
| `"ß".upper` | `ß` | `SS` |
| `"ᾳ".upper` | `ᾼ` | `ΑΙ` |
| `"İ".lower` | `i` | `i̇` (two characters) |
| `"ΣΑΣ".lower` | `σασ` | `σας` (final sigma) |

So xrs maps character by character and keeps a full mapping only when it is one character.
To find the exceptions, I dumped Go's mapping for every code point and compared it with
that rule. 28 characters differ: `İ`, plus 27 Greek letters with a subscript iota that Go
maps to their single titlecase letter. `go::strings::upper` and `lower` list them.

Case tables also depend on the Unicode version, and Go and Rust update theirs on
different schedules. Right now they agree. `case_mapping_matches_go` compares every code
point (all 1,114,112) with Go's table in `case.jsonl`, so a toolchain update that changes
a mapping fails a test.

`strings.Fields` and `TrimSpace` use `unicode.IsSpace`, which the probe also dumps. It's
exactly Rust's `char::is_whitespace` set, so `split_whitespace` and `trim` are faithful.

## 4. Two float-to-rune conversions

```go
func Char(input float64) string    { return string(rune(input)) }
func Unichar(code float64) string  { return string(rune(int64(code))) }
```

They look alike, but they aren't:
- `rune(f)` converts the float straight to 32 bits. On amd64 that's `CVTTSD2SL`, which gives
  `MinInt32` for anything out of range, so `Char(2^32 + 65)` is U+FFFD.
- `rune(int64(f))` converts to 64 bits first (`go_int`), then keeps the low 32 bits.
  `Unichar(2^32 + 65)` is `A`, and `Unichar(NaN)` is U+0000, because `MinInt64`'s low
  bits are 0.

`go_int32` is the first. Rust's `i64 as i32` keeps the low bits, which is the second.

## 5. Checking Go's string behaviour before the port

Calc's helpers came from X1, already checked against Go. For text I added a probe first.
`tools/goprobe/strings.go` records:
- the case table and the space set;
- `string(rune(f))` and `string(rune(int64(f)))` on 1,206 floats;
- `ToUTF16String`, `ToUpper` and `ToLower` of every byte prefix and suffix of 14 sample
  strings (ASCII, 2-, 3- and 4-byte UTF-8, `ß`, `İ`, `ᾳ`, `Σ`, `ǅ`).

The probe writes its new files last. goprobe takes all its inputs from one seeded random
source, so adding a table earlier would have changed the inputs, and so the outputs, of
every file after it. My first run did exactly that to the math data.

With the helpers checked, each text function is a few lines over them. Their 373
vectors, including 39 curated cases for the quirks above, passed on the first run.

## 6. Smaller Go details

- **`strings.Repeat("", n)` with a negative `n` panics**, even though the result would be
  empty. `Rept("", Inf)` gets past xlib's length check (0 × Inf is NaN, and `NaN > 32767` is
  false), and `int(Inf)` is negative.
- **`strconv.ParseFloat` accepts more than you'd guess:** `0x1p-2` (hex), `inf`, `nan`, and
  underscores only after a base prefix. `Value` and `NumberValue` use X1's port of it.
- **`Text`'s thousands separators treat any text as digits**, so `TEXT(+Inf, "#,##0")`
  is `+,Inf`. The input is `%.Nf` output, always ASCII, so counting bytes is fine.
- **Rust's `str::replace` with an empty pattern** inserts before and after every
  character, exactly like Go's `strings.ReplaceAll`.
- **`check.sh` now fails on doc warnings,** with `--document-private-items`. X4 had left an
  ambiguous link (`floor` is both a module and a function) that only showed up with that
  flag.
