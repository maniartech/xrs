# Step X10: switching uexl-rs to xrs

With every function ported (X9), uexl-rs's `xlib` crate now uses xrs by default. Go stays as the
test oracle.

Files, in uexl-rs:
- `xlib/Cargo.toml`: `default = ["native"]`
- `xlib/src/lib.rs`: the crate docs, and `pub use xrs::host`
- `xlib/tests/vectors.rs`, `uexl_lib.rs`: also run against the native backend
- `tools/uexl-repl`: `--features xlib` is xrs, `--features xlib-go` is cgo
- `uexl-wasm`: xrs compiled into the engine; `setXlib` is gone, `hasXlib()` is new
- `xlib-ffi/cmd/gen`: COVERAGE.md gets an xrs column

In xrs: `tools/wasm-vectors`, which replays every vector on wasm32.

In the playground (uncommitted, like its other engine changes): `src/lib/wasm.ts` and
`StatusBar.tsx` no longer load `xlib-host.js` and `xlib.wasm`.

## 1. Defaults, and the oracle

Cargo features add up: a crate's defaults are on unless the dependent says
`default-features = false`. So `default = ["native"]` gives xrs to anyone who writes
`xlib = { path = "../xlib" }`. To get Go, turn the default off:

```text
cargo test -p xlib --no-default-features --features go,uexl,wire   # the Go bindings
cargo test -p xlib --features uexl                                 # xrs
```

`xlib/build.rs` turns the features into one `cfg(xlib_backend = "...")`. `native` wins when
more than one is on. That's why the Go tests need `--no-default-features`: with `native` still on,
`xlib::calc` would be xrs, and the differential test would compare xrs with itself. The test files
are gated `#![cfg(xlib_backend = "cgo")]`, so under `native` they compile to nothing instead of
testing the wrong thing.

`vectors.rs` and `uexl_lib.rs` are written against the `xlib` API, not against cgo, so they now
run for both backends: `#![cfg(any(xlib_backend = "cgo", xlib_backend = "native"))]`. For
native, that's a second replay of the vectors (after xrs's own), through the re-exports. It
would catch a module that `lib.rs` forgot to re-export, for example.

## 2. One wasm module instead of two

Before, the playground loaded two WebAssembly modules: the UExL engine (Rust) and the TinyGo
build of xlib. Each `XL_*` call crossed from one to the other as JSON, through JavaScript
(`wire::set_host`). Now xrs is an ordinary Rust dependency of the engine, so an `XL_*` call is a
function call:

| | before | now |
|---|---|---|
| modules | `uexl_wasm_bg.wasm` 1.17 MB + `xlib.wasm` 0.95 MB | `uexl_wasm_bg.wasm` 1.29 MB |
| `XL_PRICE(…)` in the playground | a JSON round trip per call | 1.6 µs to run the whole expression |
| answers | 79 vectors differ (TinyGo's `int`, its libm, its panic text) | none differ |

The page needs to know whether the engine it loaded has the `XL_*` functions, for the status bar.
A flag exported from Rust answers that. `cfg!(feature = "xlib")` is a `bool` constant at compile
time:

```rust
#[wasm_bindgen(js_name = hasXlib)]
pub fn has_xlib() -> bool {
    cfg!(feature = "xlib")
}
```

## 3. Hooks as function pointers

xrs's `host::set_rng` takes `fn() -> f64`, a plain function pointer, not a closure. A pointer
can't capture anything, so it fits in a `static` with no allocation. In the browser, the
functions come from JavaScript through wasm-bindgen imports, and an imported function is an
ordinary Rust `fn`:

```rust
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Math, js_name = random)]
    fn math_random() -> f64;
}

#[wasm_bindgen(start)]
pub fn start() {
    xlib::host::set_rng(math_random);
    xlib::host::set_clock(xlib_clock); // Date.now() as i64
}
```

`#[wasm_bindgen(start)]` makes the function run when the module is instantiated, before the page
can call anything. Go's `main` plays the same role in the Go engine.

## 4. Replaying on wasm32

xrs's port of Go's `math` was already checked on wasm32 (`tools/wasm-math`). The browser now runs
all of xrs there, so `tools/wasm-vectors` replays all 4,903 vectors through a wasm32 build in
Node. It compiles the replay's own `codec.rs` and `dispatch_gen.rs` in place with `#[path]`, so
there's nothing to keep in sync. Node copies `vectors.jsonl` into the module's memory and calls
`replay()`.

One trap: a wasm module's memory can grow, and when it does, JavaScript's old `ArrayBuffer` for it
is *detached* and unusable. `alloc` grows the memory, so the view has to be made after the call:

```js
const at = alloc(input.length);                       // may grow memory
new Uint8Array(memory.buffer, at, input.length).set(input);   // fresh buffer
```

Result: 4,903 vectors, 0 differ. `scripts/check.sh` runs it.

## 5. Benchmarks

See uexl-rs `docs/perf/xlib-ffi.md`, which now has an xrs column next to Go and cgo.
