# Step X0: the scaffold

Files:
- `Cargo.toml`, `clippy.toml`: the crate and its lint rules
- `src/lib.rs`, `src/error.rs`, `src/value.rs`: the crate root and the shared types
- `src/<package>/`: 353 stub functions, one file per xlib Go file (written by `tools/skeleton.py`)
- `tests/vectors.rs`, `tests/vectors/`: the vector replay and its gate
- `tests/ported.txt`, `tests/divergences.toml`: what the gate reads
- `scripts/check.sh`, `scripts/sync-vectors.sh`

This step ports no functions. It builds the frame they go into. Every public function
exists with its final signature and returns a `not-implemented` error. A test replays
the 4,130 Go-recorded calls and says which functions are done. From here on, porting a
function means replacing one stub body and adding one line to `ported.txt`.

## 1. Modules: where Go and Rust differ most

In Go, a directory is a package, and every `.go` file in it is automatically part of it.
Rust has no such rule. The compiler starts at `src/lib.rs`, and only reads the files that
are declared from there:

```rust
// src/lib.rs
pub mod calc;          // reads src/calc/mod.rs (or src/calc.rs)
mod error;             // reads src/error.rs; private, not part of the API
```

```rust
// src/calc/mod.rs
mod matrix;            // reads src/calc/matrix.rs; private
mod round;
pub use matrix::*;     // but its public items appear as xrs::calc::*
pub use round::*;
```

- **`mod x;` declares a file.** A file not declared anywhere isn't compiled at all, which
  is why `old/` can sit in the repo untouched. In Go, a stray file in the package
  directory would break the build.
- **`pub use x::*` re-exports.** The file modules are private, so callers never see
  `xrs::calc::matrix::m_mult`. They write `xrs::calc::m_mult`, the path the `xlib` crate
  uses, and the file layout can follow Go's files without changing the API. Go has no
  equivalent; a Go package is always flat.
- **The one naming snag.** clippy's `module_inception` lint warns about a module named
  like its parent (`text::text`), so `text/text.go` became `text/text_funcs.rs`. The
  first line of each file names the Go file it ports.

## 2. `Result` instead of `(T, error)`

```go
func Arabic(roman string) (float64, error)
```
```rust
pub fn arabic(roman: &str) -> Result<f64> {
    Err(Error::not_ported("calc.Arabic"))
}
```

`Result<f64>` is our alias (`src/error.rs`) for `std::result::Result<f64, xrs::Error>`. That
type is an enum, either `Ok(value)` or `Err(error)`. You can't get the `f64` out without
deciding what to do about the error, so the compiler does the job of Go's
`if err != nil` habit.

Every function returns `Result`, even those whose Go version returns a bare `float64`
(`Abs`). The `xlib` crate does the same, because any cgo call could panic in Go, and
xrs must keep that API. In Rust code calling xrs, `?` passes an error up:

```rust
let x = xrs::calc::abs(v)?;   // like: x, err := Abs(v); if err != nil { return err }
```

## 3. Enums that carry data

`ErrorCode` and `Value` are Rust enums. Each variant can hold its own data:

```rust
pub enum Value {
    Null,
    Number(f64),
    Str(String),
    Array(Vec<Value>),
    Error { code: ErrorCode, message: String },
    // …
}
```

Go's `any` plus a type switch does the same job. The difference: `match` on a Rust enum
has to handle every variant, or the program doesn't compile. Go's type switch silently
skips the cases you forgot.

`#[non_exhaustive]` on `ErrorCode` means code outside this crate must always have a
`_ =>` arm, so adding a code later (#33 adds `not-available` for `NA`) isn't a breaking
change.

These two files are copied from the `xlib` crate, without the parts that talk to Go. They
have to stay identical, or a program couldn't switch between the two crates.

## 4. Lints: making Go's runtime panics compile errors

```toml
[lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
indexing_slicing = "deny"
```

- **`s[i]` panics if `i` is out of range,** just like Go. Many of xlib's bugs were exactly
  that (`Max` of an empty slice). With `indexing_slicing` denied, xrs code has to write
  `s.get(i)`. That returns `Option<&T>`, `Some(&value)` or `None`, so the empty case
  must be handled.
- **`unwrap()`/`expect()` mean "panic on error",** so they're denied too.
- **Tests may do all three.** `clippy.toml` allows them in `#[test]` functions, and
  `tests/vectors.rs` allows them for its helper files with a crate-level
  `#![allow(...)]`.
- **Two allows in the stubs.** `#![allow(unused_variables)]` at the top of a stub file
  keeps the compiler from flagging every parameter a stub ignores; delete it when the
  last stub in the file is ported. `too_many_arguments` is allowed crate-wide because
  the signatures copy Go's.

A `#![...]` attribute (with `!`) applies to the thing it's inside: the whole file or
crate. A `#[...]` attribute applies to the next item only.

## 5. The replay and its gate

`tests/` is compiled as separate programs that use xrs from outside, like a Go
`package foo_test`. `tests/vectors.rs` pulls in three helper files with `#[path]`, and
names the crate under test:

```rust
use xrs as xl;
```

The helper files only ever write `xl::calc::round(…)`. uexl-rs includes the same files
with `use xlib as xl` (cgo) or `use xlib::wire as xl` (JSON). It's an import alias, like
Go's `import xl "…"`, chosen per test program.

The gate itself (`tests/vectors/replay.rs`):
- **Listed in `ported.txt`:** each vector must give exactly Go's answer, down to the
  float's bits (`to_bits()`, so even `0.1 + 0.2` rounding must agree).
- **Not listed:** it must still return `not-implemented`.
- **Real code that isn't listed fails, and so does a listed stub.** The stubs' message
  (`… is not ported to xrs yet`) differs from Go's own `not-implemented` errors.

Then:
- **A Rust panic is caught and reported** with `std::panic::catch_unwind`, like Go's
  `recover`, used only in the test.
- **A function needs 3 success vectors before it can be listed.** 58 functions have none
  yet, so they get hand-picked cases first.
- **`divergences.toml` holds the exceptions.** Each one names a vector and gives a
  reason. The replay also fails on an entry that's never used or no longer needed.

I checked each rule by breaking it on purpose: a listed stub, a port that isn't listed,
an unknown name, a duplicate, `MMult` with no success vectors, a stale exception, a
1-ulp exception, a wrong `result`.

## 6. Reading TOML with serde

```rust
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Allow {
    #[serde(rename = "fn")]
    func: String,
    want: Option<String>,
    // …
}
```

`#[derive(Deserialize)]` generates the decoding code at compile time, like Go's
`encoding/json` with struct tags, but with no reflection at run time. A missing field is
an error unless its type is `Option`. `deny_unknown_fields` turns a typo (`reasn =`) into
an error instead of silently ignoring it, which Go's decoder would do. `fn` is a Rust
keyword, hence the rename.

serde, serde_json and toml are dev-dependencies, so only the tests use them. The library
has no dependencies at all.

## 7. Building for the browser

```bash
cargo build --lib --target wasm32-unknown-unknown
```

The same code compiles to WebAssembly, because xrs is plain Rust with no Go, no C and no
operating system calls. That's the point of the port: in the playground, xlib calls
become ordinary function calls instead of JSON sent to a TinyGo module. `check.sh` builds
for wasm32 every time, so nothing OS-specific slips in.

Watch for one trap later: `std::time::SystemTime::now()` compiles for wasm32 but panics
when called there. `Now` and `Today` will need a clock the host provides
(PORT-PLAN.md §4.4).

## 8. How a function gets ported from now on

1. **Check its vectors:** `grep -c '"fn":"calc.Round"' tests/data/vectors.jsonl`, and
   how many are `"ok"`. Fewer than 3 means adding curated cases in uexl-rs first.
2. **Read the Go,** from the PR #33 branch (`../x-fixes`) once the vectors are recorded
   from it.
3. **Replace the stub body** in the matching `src/<pkg>/<file>.rs`.
4. **Add the name to `tests/ported.txt`.**
5. **Run `scripts/check.sh`.** A mismatch prints Go's answer next to Rust's.
