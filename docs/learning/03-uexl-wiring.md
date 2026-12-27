# Step X2: plugging xrs into uexl-rs

Files, all in uexl-rs:
- `xlib/Cargo.toml`, `xlib/build.rs`: the `go` and `native` features, and the build script
  that picks a backend
- `xlib/src/lib.rs`: re-exports xrs when `native` is on
- `xlib/src/uexl_lib.rs`: `from_uexl` and `to_uexl`, the conversions to and from UExL values
- `xlib/tests/vectors/codec.rs`: the vector codec, now shared by every backend
- `xlib/tests/differential/`: random calls through Go and xrs, compared
- `xlib-ffi/cmd/vectors`: the `-cases` flag, for curated cases
- `tools/uexl-repl`: the `xlib-native` feature

and in xrs, `scripts/sync-vectors.sh`, which now also copies `codec.rs`.

uexl-rs's `xlib` crate already had one API with two implementations: cgo natively, and JSON
to a TinyGo module in the browser. This step adds xrs as a third. Nothing in xrs changes,
except that from now on every step can be tried in the REPL and fuzzed against Go.

## 1. Features that pick a backend

```toml
[features]
default = ["go"]
go     = ["dep:xlib-sys"]   # xlib's Go code through cgo
native = ["dep:xrs"]        # the Rust port
```

`dep:xrs` makes the optional dependency `xrs` exist only when the feature is on, without
also creating an implicit feature named `xrs`. Go has nothing like this: a Go module's
imports are always compiled. The nearest thing is build tags (`//go:build native`), which
pick files, not dependencies.

Which backend runs depends on the features and the target, and the same three-way test
would be repeated on every module:

```rust
#[cfg(all(feature = "go", not(feature = "native"), not(target_arch = "wasm32")))]
pub mod calc;
```

So `build.rs` works it out once and hands the answer to the compiler as a custom `cfg`:

```rust
println!("cargo::rustc-check-cfg=cfg(xlib_backend, values(\"native\", \"cgo\", \"wire\"))");
...
println!("cargo::rustc-cfg=xlib_backend=\"{b}\"");
```

after which every gate reads `#[cfg(xlib_backend = "cgo")]`. The `rustc-check-cfg` line
declares the name and its values, so a typo such as `xlib_backend = "cg0"` is a warning
instead of code that silently never compiles. Cargo passes these cfgs to the crate, its
tests and its doc tests alike, so `tests/ffi.rs` can say `#![cfg(xlib_backend = "cgo")]` too.

With `native` on, `lib.rs` re-exports xrs's modules and types under the same names:

```rust
#[cfg(xlib_backend = "native")]
pub use xrs::{Complex, Error, ErrorCode, Result, Value, calc, datetime, /* … */};
```

Callers can't tell the difference: `xlib::calc::round` is xrs's function. That also means the
353 generated `XL_*` adapters in `uexl_lib_gen.rs` are type-checked against xrs. They all
compiled the first time, which confirms that xrs's stubs have exactly the xlib crate's
signatures.

## 2. The orphan rule

The `xlib` crate had

```rust
impl From<&uexl::Value> for Value { … }          // Value = xlib::Value
impl TryFrom<Value> for uexl::Value { … }
```

With `native`, `Value` is `xrs::Value`. Now both types in each impl come from other crates,
and Rust refuses: you may implement a trait only if the trait or the type is your own
crate's. This is the **orphan rule**. Without it, two crates could each write
`impl From<A> for B`, and a program using both would have two answers for `B::from(a)`.

Go has no such rule because it has no traits to implement from outside: methods can only be
declared in the type's own package. The Go answer is the same as the Rust fix, a plain
function:

```rust
pub fn from_uexl(v: &uexl::Value) -> Value { … }
pub fn to_uexl(v: Value) -> Result<uexl::Value, Error> { … }
```

They're in `uexl_lib.rs`. Only four call sites used the impls, all in that file, plus one
test.

## 3. One test file for three backends

The vector tests include the same files with `#[path]`:

```rust
#[path = "vectors/codec.rs"]
mod codec;
use xlib as xl;     // or: use xlib::wire as xl;  or: use xrs as xl;
```

`codec.rs` now imports `super::xl::{Complex, Error, ErrorCode, Value}` instead of
`xlib::{…}`, so whatever the including file calls `xl` is the backend under test. This is a
poor man's generic: Rust's generics work over types, not modules, so swapping a whole module
means compiling the same source again with a different name in scope. xrs's
`scripts/sync-vectors.sh` copies the file verbatim now.

`xlib::wire` exposes the eight modules but not the types, so `wire.rs` builds an `xl` that has
both:

```rust
mod xl {
    pub use xlib::wire::*;
    pub use xlib::{Complex, Error, ErrorCode, Result, Value};
}
```

## 4. The differential test

`xlib/tests/differential/` compiles the codec and dispatch table twice, once with
`use xlib as xl` (`go.rs`) and once with `use xrs as xl` (`rs.rs`). For each function in
xrs's `tests/ported.txt`, proptest generates arguments from the function's Go parameter types
(`PARAMS`, a new table that `cmd/gen` writes into `dispatch_gen.rs`), calls both, and
compares.

Values from the two sides have different types (`xlib::Value` and `xrs::Value`), so they
can't be compared with `==`. Go's outcome is encoded into the vector file's JSON form
(`codec::encode`), and xrs's outcome is checked against that with the same `matches` the
vector replay uses. So "differs" means exactly what it means in the replay: different float
bits, string, error code or message.

When a case fails, proptest **shrinks** it: it retries smaller versions of the arguments
(shorter vectors, simpler floats) while the failure persists, and reports the smallest. The
test prints it as a line for `xlib-ffi/cases/<pkg>.jsonl`:

```
calc.Abs:
  go:  {"ok":["0.0"]}
  xrs: {"err":{"code":"not-implemented",…}}
  add to xlib-ffi/cases/calc.jsonl:
  {"args":["0.0"],"fn":"calc.Abs"}
```

That's what happens today for any function not yet ported (`XRS_DIFF_FNS=calc.Abs`).
Pasting the line in and re-recording makes it a permanent vector.

It's `#[ignore]`d, so it runs only when asked:
`cargo test -p xlib --test differential -- --ignored`. `ported.txt` is still empty, so for
now it checks nothing. A second ignored test, `go_answers_survive_the_encoding`, checks the
harness itself: for all 348 functions, Go's own answer to random calls must match itself
after encoding.

### Calls that never return

Random arguments found calls the fixed grid never makes. `BesselJ(x, 1<<40)` is Go's
`math.Jn`, which loops once per unit of the order. `ExponDist` loops `x*lamda` times;
`PoissonDist` and `NegBinomDist` loop about `x²` times. Some are plain xlib bugs:
`BinomDistRange` runs `for x := x1; x < x2; x++`, and once `x1` is below -2^53, `x++` no
longer changes `x`.

A Go call can't be interrupted from Rust, and a faithful port would hang on the same
arguments. So the main test keeps such arguments out with `too_big`, like the recorder's
`skipArgs`, and has a watchdog for the ones nobody knew about: a thread that prints the call
and ends the process if one call runs past 10 s, instead of leaving a silent hang.

```rust
static CURRENT: Mutex<Option<(String, Instant)>> = Mutex::new(None);
```

A `static Mutex` needs no lazy initialisation (`Mutex::new` is a `const fn`), and `Once`
starts the watchdog thread on the first call. `Watch`'s `Drop` clears the slot when the
call returns, the Rust form of Go's `defer`.

The self-check works the other way round, so that one run finds every hang: each Go call
runs on its own thread, and the test waits on a channel with `recv_timeout`. A call that
doesn't answer in time is listed, its thread is abandoned, and that function's remaining
cases are skipped. In Go that would be a `select` on the result channel and
`time.After(10 * time.Second)`. The list tells the step that ports a function which
`too_big` rule it needs first.

## 5. Curated cases

`go run ./cmd/vectors` now also reads `xlib-ffi/cases/<pkg>.jsonl` (or `-cases DIR`): one call
per line, arguments only. Go computes the answers, which are recorded after the grid and
tagged `"src":"curated"`. The recorder refuses mistakes with the file and line: unknown
functions or fields, wrong argument counts or types, a case in the wrong package's file, a
call the grid already makes. The files don't exist yet. X4 (calc) starts them, beginning with
`MMult`.

## 6. Trying it

```bash
cargo run -p uexl-repl --features xlib-native     # no Go needed
uexl> XL_ROUND(7.6549, 3)
error: … XL_ROUND: [not-implemented] calc.Round is not ported to xrs yet
```

`--features xlib` is the Go version, as before. `cargo build -p xlib --no-default-features
--features native` builds without Go, for wasm32 too.

**A cost:** uexl-rs now needs xrs checked out beside it (`../xrs`). Cargo reads every path
dependency's manifest when it resolves the workspace, even an optional one that's turned
off, so uexl-rs won't build without it. That's fine while both stay local, but it has to be
solved before uexl-rs is pushed anywhere: a git dependency once xrs's license allows it to
be pushed, or keeping this wiring on a local branch until then.
