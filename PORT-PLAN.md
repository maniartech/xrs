# xrs: plan for a native Rust port of xlib

Written 2026-12-27. Steps are committed locally, one commit each; nothing is pushed.

**Decided 2026-12-27:**
- **Baseline:** port against PR maniartech/x#33 and match Go exactly (§6, option A).
- **NaN/Inf to integer:** copy amd64 (§6.3).
- **Where:** keep xrs local only; nothing is pushed to GitHub (§8).

The license itself is still deferred.

## Status

| Step | State |
|---|---|
| X0 Scaffold | done (`2f265c2`) |
| X1a Go runtime basics, `core` errors, `internal/utils` | done (`d0ef772`) |
| X1b Go's `math` package | done: 39 functions bit-exact with Go amd64, on x86-64 and wasm32 (§7.1) |
| X2 uexl-rs wiring | done: `native` backend, REPL `xlib-native`, curated cases, differential test (§3.3, §4.3) |
| X3 logical + information | done: 26 functions, all 396 vectors; 530k random calls match Go |
| Re-record from #33 | done: uexl-rs `c08b39d` builds xlib from `../x-fixes`; 4,239 vectors, 7 new names stubbed, NA's code applied |
| X4 calc | done: 69 functions, all 827 vectors; 810k random calls match Go; `xrs::host::set_rng` (§4.4) |
| X5 text | done: 29 functions, all 373 vectors; 356k random calls match Go; Go's byte strings and case mapping in `src/go/strings.rs` |
| X6 engineering | done: 55 functions, all 656 vectors; 664k random calls match Go; Go's `math/cmplx` and complex `/` in `src/go/math/cmplx.rs` |
| X7 datetime | done: 28 functions, all 351 vectors; 320k random calls match Go; Go's `time.Date`/`AddDate`/`Sub`/`Parse` in `src/go/time.rs`; `xrs::host::set_clock` |
| X8a statistics (descriptive) | done: 74 functions, all their 947 vectors; Go's `slices.Sort` (pdqsort) in `src/go/sort.rs`; the 4 callback extras |
| X8b statistics (distributions) | done: 17 functions; all 1,265 statistics vectors; gonum's mathext/Cephes and distuv in `src/special/`, checked on 15,000 gonum calls |
| X9 finance | done: 62 functions, all 1,035 vectors (193 curated); `Time`-based day counts shared with datetime; every xlib function ported |
| X10 switch over | done: `native` is uexl-rs `xlib`'s default, the REPL's `xlib` feature and the playground engine's (xrs in the same wasm module, no TinyGo); all 4,903 vectors replayed on wasm32 too |

The table from `cargo test --test vectors -- --nocapture`:

| Package | Functions ported | Vectors gated |
|---|---|---|
| calc | 69/69 | 827/827 |
| datetime | 28/28 | 351/351 |
| engineering | 55/55 | 656/656 |
| finance | 62/62 | 1035/1035 |
| information | 14/14 | 227/227 |
| logical | 12/12 | 169/169 |
| statistics | 91/91 | 1265/1265 |
| text | 29/29 | 373/373 |
| **all** | **360/360** | **4903/4903** |

The vectors are from xlib `56edfeb` (PR #33's branch), synced from uexl-rs `9da2789`
(`tests/data/VERSION`).

The goal: xrs becomes a pure-Rust copy of xlib (`maniartech/x`, the Go Excel-function
library). It has the same public API as uexl-rs's `xlib` crate, so `xlib::uexl_lib::XlLib`,
the REPL and the playground can switch from Go (cgo, or TinyGo in the browser) to Rust by
turning on a Cargo feature. Go stays as the test oracle.

Why switch:
- **No Go toolchain or cgo.** The Go runtime no longer starts with the program.
- **No TinyGo in the browser.** That drops the ~60 µs JSON round trip per call.
- **The 79 TinyGo differences go away,** and so do the process-killing calls listed in
  `uexl-rs/xlib-ffi/XLIB-NOTES.md`.

Decisions you need to make are marked **DECISION**. The two big ones come first, because
they change the work: how to handle xlib's bugs (§6), and the license (§8).

---

## 1. What's there today

| | |
|---|---|
| **xlib** (`../x`, at `4740c9c`) | 357 exported functions in 8 packages, about 14,000 lines of non-test Go. Depends on gonum (`mat`, `stat/distuv`) and shopspring/decimal. The repo is private. NOTICE: AGPL-3.0, or a commercial license. |
| **PR maniartech/x#33** (`../x-fixes`, open) | 13 commits, 55 files. Fixes issues #23–#32: no more panics, bounded allocations, `PermutationA`, `ModeSngl`, `NormSDist`, `EDate`/`EOMonth`, `NetWorkdays`, `WeekDay`, `DateValue`, `IPMT`. Adds `core.ErrCodeNA` and correctly spelled names (`Yield`, `PDuration`, …). The old names stay, deprecated. |
| **xrs** (this repo, last pushed 2024-10) | About 900 lines. Parts of calc (abs, sum*, trig, matrix, roman, arabic, base, ceiling, LCM, GCD, series) and statistics (average, count). Edition 2021, no dependencies. Its API differs from xlib's: it takes `Vec<Vec<f64>>` by value, calls `panic!` on bad input, returns `f64` with no `Result`, and has its own names. **The repo is public, with a GPL-3.0 LICENSE.** |
| **uexl-rs `xlib` crate** | The API to match. Modules `calc`, `datetime`, `engineering`, `finance`, `information`, `logical`, `statistics`, `text`, plus `Error`, `ErrorCode`, `Result`, `Value`, `Complex`. Function names are Go names in snake_case. 353 functions are bound; the 4 that take a callback are not. |
| **Vectors** (`uexl-rs/xlib-ffi/vectors.jsonl`) | 4,130 calls recorded in Go and replayed against a backend picked with `use … as xl`. They cover 348 functions. **58 functions have no success vector** (finance 24, statistics 21, calc 5, datetime 5, engineering 2, text 1), and 30 more have only 1–2. Finance has 590 error vectors and only 163 successes. |

What this means for the port:

- **Vectors gate behaviour well for about 260 functions.** For the rest (bonds, forecasting,
  `MMult`, `Covariance*`, `Slope`, …) they only check the error paths. More vectors come
  first (§4.3).
- **The old xrs code is a starting point, not a base to keep.** Its API has to change
  anyway. Its algorithms (roman, base, matrix) can be reused where they give the same
  answers as Go.

---

## 2. Crate layout in xrs

One crate, not a workspace: it's easier to work with, and nothing needs splitting yet. It
uses edition 2024 and the same lint settings as uexl-rs.

```
xrs/
  Cargo.toml            package "xrs"; no runtime dependencies
  LICENSE, NOTICE       see §8; NOTICE credits Go (BSD-3) and gonum (BSD-3)
  PORT-PLAN.md          this file, later the status table
  src/
    lib.rs              crate docs, module list, re-exports
    error.rs            Error, ErrorCode (same variants as xlib's, incl. Panic/Other for API parity)
    value.rs            Value, Complex (same enum as xlib::Value)
    calc/ datetime/ engineering/ finance/ information/ logical/ statistics/ text/
                        one module per Go package, one file per Go file where practical
                        (calc/matrix.rs ↔ calc/matrix.go), so a diff against Go stays easy
    internal/           ports of x/internal: utils (To* conversions, collection, sort), text, information
    go/                 the Go runtime behaviour the port relies on (pub(crate)):
      math.rs           Go's math functions, ported (see §7.1)
      int.rs            go_int(f64) -> i64: Go's float→int conversion on amd64 (see §6.3)
      fmt.rs            the parts of fmt/strconv xlib uses: FormatFloat 'g'/'f', %v of
                        map[string]any for error contexts
      time.rs           civil date ⇄ Unix ms, AddDate, Weekday (or reuse uexl-rs's gotime)
      unicode.rs        Go's ToUpper/ToLower/IsSpace tables (uexl-rs ported these in Phase 2)
    special/            gonum ports: incomplete beta/gamma and their inverses, distuv Prob/CDF/Quantile
  tests/
    vectors.rs          the replay (backend `use xrs as xl`)
    vectors/            codec.rs, dispatch_gen.rs, replay.rs: same files as uexl-rs, synced
    data/vectors.jsonl  copied from uexl-rs/xlib-ffi
    ported.txt          the gate: one "pkg.Func" per line (§4)
    divergences.toml    allowed differences from Go, each with a reason (§4, §6)
    data/VERSION        where the vectors came from (uexl-rs and xlib commits)
  benches/              criterion; compared with uexl-rs/xlib/benches/ffi.rs
```

Rules:
- `#![forbid(unsafe_code)]`.
- Clippy denies `unwrap_used`, `expect_used` and `indexing_slicing`. Go panics on a bad
  index; Rust must return an `Err` instead, and these lints catch the places that could
  panic.
- No runtime dependencies. `serde_json`, `criterion` and `proptest` are dev-dependencies only.
- It must build for `wasm32-unknown-unknown`, which CI checks.

---

## 3. Same public API as uexl-rs's `xlib`

### 3.1 The contract

xrs exports exactly the paths, signatures and types of uexl-rs's `xlib` crate. Examples:
`xrs::calc::round(f64, f64) -> xrs::Result<f64>`, `xrs::text::upper(&str) -> Result<String>`,
`xrs::statistics::count_a(&[Value]) -> Result<Value>`. It also keeps xlib's misspellings
(`yeild`, `p_duaration`, …), and the correct names after #33 lands.

- **Every function returns `Result`, even where Go returns a plain `float64`.** That's how
  the xlib crate does it, because a Go panic could come back as an error.
- **`ErrorCode::Panic` and `Other(String)` stay** so the type matches. xrs never produces
  `Panic`.
- **Error messages keep Go's wording.** The vectors compare `err.Error()` text exactly,
  including the `[code]` prefix and the `: map[k:v]` context suffix. That's why `go/fmt.rs`
  exists.

### 3.2 Generating the skeleton

- **Stubs.** Extend `uexl-rs/xlib-ffi/cmd/gen` with a `-native-skeleton <dir>` mode. It
  writes the 353 functions as stubs: Go signature and doc comment, body
  `Err(Error::not_implemented())`. Run it once. After that the files are edited by hand and
  never regenerated over.
- **`dispatch_gen.rs`** stays generated in uexl-rs and is copied to xrs by
  `scripts/sync-vectors.sh`, along with `codec.rs`, `replay.rs` and `vectors.jsonl`.
- **One change in uexl-rs:** `codec.rs` imports `xlib::{Complex, Error, ErrorCode, Value}`
  directly. It needs to use `super::xl::{…}` and `xl::Result`, so the same file works with
  `use xrs as xl`.

### 3.3 Switching backends in uexl-rs

Add two features to uexl-rs's `xlib` crate:

```toml
[features]
default = ["go"]
go      = ["dep:xlib-sys"]        # today's cgo backend (+ `wire` on wasm32)
native  = ["dep:xrs"]             # pure Rust; wins if both are on
```

With `native`, `lib.rs` does `pub use xrs::{calc, datetime, …, Error, ErrorCode, Result,
Value, Complex};`, the same way wasm32 today does `pub use wire::{calc, …}`.
`uexl_lib_gen.rs` already calls `crate::calc::abs(…)`, so it needs no change.

**One snag: Rust's orphan rule.** Today `value.rs` has `impl From<&uexl::Value> for
xlib::Value` and `impl TryFrom<xlib::Value> for uexl::Value`. With `native`, `Value` is
`xrs::Value`. Then both types come from other crates, and Rust doesn't allow that impl in
`xlib`. Fix: turn the two impls into free functions, `uexl_lib::from_uexl` and
`uexl_lib::to_uexl`. (Done in X2: only four call sites used the impls, all in
`uexl_lib.rs`, plus one test; the generated code never did.)

Then:
- REPL: `cargo run -p uexl-repl --features xlib-native` (no Go needed).
- Playground (X10): `uexl-wasm` uses `xlib/native` instead of `xlib/wire`, and stops
  loading the TinyGo module.

**Done in X2:** the features above, with `xlib/build.rs` turning them into one
`cfg(xlib_backend = "native" | "cgo" | "wire")`; `native` builds for wasm32 without Go.
All 353 generated `XL_*` adapters compile against xrs, so its stubs' signatures match. See
`docs/learning/03-uexl-wiring.md`. **Cost:** uexl-rs now needs `../xrs` to build at all
(Cargo reads optional path dependencies too), which has to be solved before uexl-rs is
pushed.
- **Unported functions just return `not-implemented`,** so you can turn on `native` early
  and watch it fill in.

**Done in X10:** `default = ["native"]`; `go` stays as the test oracle, run with
`--no-default-features --features go` (the vector replay and the differential test). The
REPL's `xlib` feature is xrs, and `xlib-go` is cgo. `uexl-wasm --features xlib` compiles xrs
into the engine instead of calling the TinyGo module through `setXlib`, which is gone; it
exports `hasXlib()` for the page. `cargo test -p xlib` now replays the vectors through
`xlib` → xrs as well. See `docs/learning/12-switch-over.md`.

xrs doesn't depend on uexl-rs. uexl-rs depends on xrs by path (`../xrs`) while both are
local, and by git later.

---

## 4. How the vector replay gates each function

### 4.1 The gate

`tests/ported.txt` lists the ported functions. `tests/vectors.rs` replays every line of
`vectors.jsonl`. Each call runs inside `catch_unwind`, so a Rust panic counts as a failure.

| Function is… | Its vectors must… |
|---|---|
| in `ported.txt` | match Go exactly: the same float **bits**, string, error code and message. The only exceptions are entries in `divergences.toml`. |
| not in `ported.txt` | return `not-implemented`. That catches a function that was ported but not listed, and one that was listed by mistake. |

**Coverage floor:** a function can't go into `ported.txt` unless it has at least 3 success
vectors, counting curated ones (§4.3). A function with no parameters (`True`, `False`, `NA`)
has only one possible call, so one is enough (changed in X3).

The test ends with a progress table (`calc 41/66 functions, 512/790 vectors …`), which
`PORT-PLAN.md` copies into its status section.

### 4.2 `divergences.toml`: the only way to differ from Go

```toml
[[allow]]
fn     = "datetime.EDate"
args   = '["2024-01-31T00:00:00Z", 1]'   # or: line = 1234
expect = "excel"                          # excel | any-error | ulp:2
reason = "Go rolls Jan 31 + 1 month to Mar 2; Excel clamps to Feb 29"
issue  = "maniartech/x#28"
```

Every entry needs a reason. The replay also fails on stale entries, where the vector
already matches Go. If §6 is decided as "match Go after #33", this file should stay almost
empty.

### 4.3 More vectors before the weakly covered functions

These changes are in uexl-rs, which is yours. Nothing changes in xlib.

1. **Curated cases.** Add `xlib-ffi/cases/<pkg>.jsonl`, arguments only, and a `-cases` flag
   to `cmd/vectors`. Go computes the answers, and the lines get a `"src":"curated"` tag.
   - Where the inputs come from: xlib's own `_test.go` tables (about 115 test files with
     hand-checked values, often from Excel), and Excel's documented examples.
   - Do this one package at a time, just before porting it. The 58 functions with no
     success vector come first.
2. **Differential fuzzing.** Add `uexl-rs/xlib/tests/differential.rs`. It's a dev-only test
   with xrs as a dev-dependency and the `go` backend on. For every ported function it
   generates random arguments with proptest, calls cgo xlib and xrs, and compares them
   through the same codec. A failure shrinks to a small case, which goes into
   `cases/*.jsonl` and so becomes a permanent vector. It's opt-in, since it needs Go, and
   runs locally or nightly, not on every CI run.
3. **Record the vectors the same way every time:** on amd64 with the default `GOAMD64=v1`.
   With v3, Go fuses `x*y+z` into FMA instructions and the last bits change. Rust never
   fuses. Write this down in `xlib-ffi/README.md`.

**Done in X2.** The `-cases` flag (default directory `cases`; none exist yet) and the
README note. The differential test is `xlib/tests/differential/`:
`cargo test -p xlib --test differential -- --ignored`, with `XRS_DIFF_FNS`,
`XRS_DIFF_CASES` and `XRS_DIFF_SEED`. A watchdog ends the run and names the call when a
Go call runs past 10 s. Random arguments found calls the grid never makes that take
forever: `BesselJ`/`BesselY` with a huge order, `ExponDist`, `PoissonDist` and
`NegBinomDist` with large arguments, and an xlib bug: `BinomDistRange` never returns when
`x1` is below -2^53 (`x++` stops changing it) and accepts a NaN probability. PR #33
doesn't fix that one.

### 4.4 Functions vectors can't check

`Rand`, `RandArray`, `RandBetween`, `Now` and `Today` give a different answer on every call.
Unit tests check their properties instead: the range, the shape, and that `whole_number`
gives integers.

**Design point:** `std::time::SystemTime::now()` panics on `wasm32-unknown-unknown`, so they
can't just read the system clock. Add a `xrs::host` hook:
- `set_clock(fn() -> i64)` and `set_rng(fn() -> f64)`;
- on native the defaults are the system clock and a small built-in PRNG;
- in the browser `uexl-wasm` installs `Date.now` and `Math.random`.

**Done in X4 (the RNG half):** `xrs::host::set_rng(fn() -> f64)`, defaulting to SplitMix64
seeded from `RandomState` (a fixed seed on `wasm32-unknown-unknown`), and `tests/host.rs`.
**Done in X7 (the clock half):** `xrs::host::set_clock(fn() -> i64)`, defaulting to the system
clock; on `wasm32-unknown-unknown` the calls that read it (`Now`, `Today`, and `DateValue` of a
day and month) return an error until a clock is set.
**Done in X10:** uexl-wasm's `#[wasm_bindgen(start)]` installs `Math.random` and `Date.now`.

### 4.5 The 4 callback functions

`SumIf`, `AverageIf`, `MaxIf` and `CountIf` are easy in Rust: `impl Fn(f64) -> bool`. xrs
ports them as extras. They stay out of the shared API and out of `XlLib` until UExL decides
how criteria are written (ADR-0002). Ordinary unit tests cover them.

**Done in X8a:** `calc::sum_if`, `statistics::average_if` (with `Option<&[f64]>` for Go's
nil-or-not range), `statistics::count_if` (`Fn(&Value) -> bool`) and `statistics::max_if`
(which keeps xlib's start from `v[0]`, and returns Go's index panic for an empty slice), in
`tests/extras.rs`. Since X10, `xlib`'s native backend re-exports xrs's modules, so Rust code
reaches them as `xlib::calc::sum_if` etc.; `XlLib` still leaves them out.

---

## 5. Order of work

Each step is one commit. As in uexl-rs, each can come with a `docs/learning/NN-*.md` note
that explains the Rust idioms with Go comparisons. Drop the notes if you don't want them.

| # | Step | Go lines | Notes |
|---|---|---|---|
| **X0** | **Scaffold** | – | Only after the §8 decision on where the code may live. Edition 2024, lints, `error.rs`/`value.rs` (copied from uexl-rs `xlib`, minus FFI), 353 generated stubs, vectors + replay + `ported.txt` + `divergences.toml`, CI (test, clippy, wasm32 build). Move the old xrs code to `old/` as a reference, out of the build. |
| **X1** | **Foundations** | ~1,450 | `core` (error text), `internal/utils` (`To*` conversions, decimal parsing, collections, sort), `go/int.rs`, `go/fmt.rs`, `go/unicode.rs`. Also the **math parity spike** (§7.1), which decides how `go/math.rs` is built. |
| **X2** | **uexl-rs wiring** | – | §3.3: `go`/`native` features, free-function bridge, generic `codec.rs`, curated-cases flag, `differential.rs`. Done early so every later step gets the fuzzer and the REPL. |
| **X3** | **logical + information** | ~490 | 26 functions. All 385 vectors are successes, and they test the `any`/`Value` handling every later step relies on. A good first real step. |
| **X4** | **calc** | ~2,000 | 66 functions: rounding family, trig, combinatorics, roman/base (reuse old xrs where it matches), matrix (§7.2), `Sequence`/`MUnit` size caps, rand (§4.4). Curated cases first for `MMult`, `SUMXMY2`, `SumX2MY2`, `SumX2PY2`. |
| **X5** | **text** | ~1,150 | 29 functions. Go strings are bytes; positions in xlib are runes or bytes depending on the function, so check each one. #33 turned the 33 panic vectors (Mid/Right/Replace/Search) into errors and answers. `Find` needs curated cases. |
| **X6** | **engineering** | ~1,350 | 54 functions: base conversions (`go_int` matters here: `Dec2Bin(Inf)`), bit ops, complex numbers (Go's `math/cmplx`; port the functions used), Bessel (`Jn`/`Yn` via `src/go/math/`, plus xlib's own series), `Convert`. |
| **X7** | **datetime** | ~1,350 | 26 functions. `time.Time` ⇄ Unix ms UTC, `AddDate` (overflow rules!), `DateValue`/`TimeValue` parsing, workday functions. Reuse uexl-rs's ported gotime where it fits. Curated cases for `DateDif`, `TimeValue`, `WorkDayIntl`, `NetworkDaysIntl`. |
| **X8** | **statistics** | ~3,900 + gonum | 91 functions, the biggest step. Split it in two: **X8a** descriptive, ranking, regression and forecast functions; **X8b** distributions, using `special/` (§7.3). 21 functions need curated cases first (`Forecast*`, `Slope`, `Intercept`, `Pearson`, `Covariance*`, …). |
| **X9** | **finance** | ~2,500 | 56 functions. Bonds, coupons and odd periods depend on X7. The iterative solvers (`Rate`, `Xirr`, yields) have to copy Go's start values, tolerances and iteration limits exactly, or the last bits drift. 24 functions have no success vector, so this step is mostly curated cases. |
| **X10** | **Switch over** | – | When `ported.txt` has all 353: `native` becomes the default in uexl-rs, and the playground drops the TinyGo module. Then compare benchmarks with cgo (`docs/perf/`), add a native column to `COVERAGE.md`, and update the XLIB-NOTES caveats. The `go` backend stays only as the test oracle. |

This order puts the small packages that everything else uses (logical, information, calc)
first. statistics and finance come last: they're the largest, need the most new vectors and
depend on `special/` and `datetime`. Steps X4–X7 don't depend on each other, so they can be
reordered.

Rough size: about 14,000 lines of Go plus about 1,500 lines of gonum and Go math. Over the
uexl-rs port, Rust came out at roughly the same length as Go.

---

## 6. xlib's known bugs: match Go, or match Excel?  **DECIDED: A**

### 6.1 The options

| | Port against | xrs gives | Cost |
|---|---|---|---|
| **A** *(recommended)* | **PR #33** once merged (or its branch until then). Re-record `vectors.jsonl` from it. | Exactly what Go gives after the fixes. That already matches Excel for every bug in XLIB-NOTES (EDate, NetWorkdays, WeekDay, IPMT, ModeSngl, NormSDist, DateValue, NA, panics → errors). | `divergences.toml` stays nearly empty. Go and Rust always agree, so uexl-go and uexl-rs agree. A new Excel mismatch found later gets fixed in xlib first, then re-recorded and ported, so there's one source of truth. |
| **B** | `4740c9c` (today's vectors) | Excel's answers for the known bugs, Go's everywhere else | Every bug needs an entry in `divergences.toml`, and the Go and Rust engines give different answers until #33 lands. |
| **C** | `4740c9c` | Go's answers, bugs included | Rust copies behaviour you've already decided is wrong. Panics have to become *some* error anyway, since Rust shouldn't panic. |

**Decided: A.** Start X0–X3 on the current vectors, since logical, information and
most of calc aren't touched by #33. Before X4, re-record from the #33 branch.

**Correction (X3):** #33 does touch information and logical. It adds the error code
`not-available` (`core.ErrCodeNA`) and makes `NA()` return it; `IsNa`, `IsErr`,
`ErrorType` (7) and `IfNA` learn to recognise it. X3 first ported `4740c9c`'s behaviour
(`NA()` is `out-of-range`).

**Done (re-record):** uexl-rs builds against `../x-fixes` and the vectors are recorded
from it (4,239: 126 answers changed in 28 functions, 98 new for the 7 correctly spelled
names, no call panics, nothing varies). Both crates have `ErrorCode::NotAvailable`; xrs's
`na`, `na_like`, `error_type` and `if_na` use it. The 7 new functions are stubs, added by
`tools/skeleton.py --add-missing`.

### 6.2 Panics

xrs never panics; whatever Go panicked on becomes an `Err`. Under A this needs no rule,
because #33 already returns errors with real codes and the vectors record them.

**Since X4:** a few calls still panic in Go after #33 (an integer division by zero in
`MultiNomial` and `CombinA` once a factorial wraps to 0, input gonum rejects in `MMult`, a
negative size in `RandArray`). xrs returns `ErrorCode::Panic` with Go's panic message for
them (`Error::go_panic`), as the cgo backend does, so the two backends print the same. Under B or
C, a `panic` vector allows any `Err` (`expect = "any-error"`, which the replay applies to
all panic vectors automatically).

### 6.3 Converting NaN/Inf to `int`

These are the 49 TinyGo differences. Go leaves `int(NaN)` and `int(±Inf)` to the
implementation. On amd64 it gives `i64::MIN`. Rust's `as i64` saturates and turns NaN into
0, the same as TinyGo, not amd64. For bit-exact parity, `go/int.rs::go_int` copies amd64.

Better fix: xlib rejects non-finite counts and sizes with `invalid-input` everywhere. #33
does this for some functions; a small follow-up PR in xlib could do the rest. Then
`go_int` is only a safety net.

**Decided:** copy amd64 with `go_int`. The xlib follow-up PR is still optional.

### 6.4 Names

Keep the misspelled names (they're the shared API) and add the correct ones from #33. When
uexl-go's Excel library (ADR-0002) settles the final names, both backends rename together.

---

## 7. Replacing gonum and Go's `math`

### 7.1 Go's `math` package: port it, don't use Rust's

Here's how xlib uses `math`:

| | Functions |
|---|---|
| Exact (IEEE, the same everywhere) | `Sqrt`, `Abs`, `Floor`, `Ceil`, `Trunc`, `Round`, `Modf`, `Copysign`, `Min`, `Max` |
| **Not exact** | `Pow` (47 calls), `Exp` (15), `Log` (14), `Gamma` (10), `Erf`, `Erfc`, `Erfcinv`, `Lgamma`, `Jn`, `Yn`, `Pow10`, `Log10`, `Mod`, and the trig and hyperbolic functions |

Rust's `f64::exp`, `ln`, `powf`, … call the platform's libm: glibc on Linux, a musl port on
wasm32. So **Rust would give different last bits on desktop and in the browser,** and
different bits from Go. Rust's standard library also has no `gamma`, `erf`, `jn` or
`erfcinv` at all (stable).

Plan:
1. **Spike (step X1).** A Go program computes each non-exact function on about 1M inputs:
   random ones, edge cases and every vector argument. A Rust test compares the results with
   (a) Rust std, (b) the `libm` crate, (c) a straight port of Go's pure-Go source. The
   numbers decide the approach for each function.
2. **What I expect,** to be confirmed by the spike:
   - `Erf`, `Erfc`, `Lgamma`, `J0`/`Jn`/`Yn`, `Sin`/`Cos`/`Tan`, `Asin`, … are FreeBSD
     msun code in both Go and musl, so a port matches Go bit for bit.
   - `Gamma` (Cephes in Go), `Erfinv`/`Erfcinv` (Go's own) and `Pow` (Go's own algorithm)
     need a port of Go's code.
   - `Exp` and `Log` are **assembly on amd64** in Go (`exp_amd64.s`, `log_amd64.s`). If the
     asm differs from Go's pure-Go fallback, port the asm algorithm. That's about 150 lines
     each.
3. **Result:** `go/math.rs`, pure Rust, used for every non-exact call in xrs. It gives the
   same bits on every target, and the same bits as the recorded Go. Go's source is BSD-3, so
   credit it in NOTICE.

**Result of X1b (2026-12-27).** All 39 functions are ported and match Go bit for bit on
200,000 cases each, natively and in a wasm32 build (`docs/learning/02-go-math.md`). The
expectation above was mostly right, with two changes. First, every function needed a port of
Go's own code: Rust std (glibc) differs from Go on 7–32% of inputs for most of them (`exp`
7%, `pow` 26%, `tan` 32%). Second, Go's amd64 `Exp` uses FMA when the CPU has it, so Go's
own answers depend on the CPU (4.8% of `exp` results change without FMA). xrs copies the
FMA path with `f64::mul_add`, which is exact on every target. `Hypot` is assembly on amd64
too, and was ported the same way. No `ulp:N` entries were needed.

`math/cmplx` (X6) is ported for the functions engineering calls (`Sin`, `Cos`, `Tan`,
`Cot`, `Sinh`, `Cosh`, `Log`, `Log10`), with Go's complex `*` and `/` (`runtime.complex128div`).
They are checked bit for bit against Go in `tests/data/go/math/c*.bin`, on x86-64 and
wasm32, including inputs that reach `Tan`/`Cot`'s series and its Payne–Hanek reduction.

If a function can't be made bit-exact cheaply, it gets a `ulp:N` entry in
`divergences.toml` with the spike's numbers as the reason. That's an exception for one
function, never a global tolerance.

### 7.2 The matrix functions (`gonum/mat`)

Only `MMult` uses gonum (`mat.Dense.Mul`). `MDeterm`, `MInverse` (cofactors over `MDeterm`),
`MMinor` and `MUnit` are plain Go.

For `MMult`, gonum's pure-Go `Dgemm` adds up each `c[i][j]` in ascending `k` with no FMA. A
triple loop in that order should give the same bits. It has no success vectors today, so it
needs curated cases (including sizes above gonum's 64 block size) before it can be ported.

**Done in X4.** Two more details from gonum's source: the kernel skips an `a[i][k]` of 0
(so `0 × Inf` adds nothing), and `NewDense` reshapes ragged rows whose total is
`rows × cols`. Both are copied and pinned by curated cases, including a 65×70 by 70×65
product on gonum's parallel path, which keeps the per-cell order. Learning note 05 §3.

No Rust linear-algebra crate is needed. `nalgebra` and `faer` sum in a different order, and
their results would drift.

### 7.3 Distributions and special functions (`gonum/stat/distuv`)

| xlib uses | gonum code to port |
|---|---|
| `distuv.Beta` Prob/CDF/Quantile | `mathext.RegIncBeta`, `mathext.InvRegIncBeta` (Cephes `incbet`/`incbi`) |
| `distuv.Gamma` Prob/CDF/Quantile | `mathext.GammaIncReg`, `GammaIncRegInv` (Cephes `igam`/`igamc`/`igami`) |
| `distuv.ChiSquared`, `F`, `StudentsT` | their Prob/CDF/Quantile, built on the two rows above |

Port these from **gonum v0.16.0** (the version xlib pins) into `src/special/`. Each file
names the gonum file it came from; gonum is BSD-3, so credit it in NOTICE. This is about
1,000–1,500 lines and has to be bit-exact for the vectors.

`statrs` (MIT) was considered and rejected: its algorithms differ, so the last bits and the
edge-case behaviour would both differ.

xlib's own numerical code (`integrate`, ETS forecasting, the finance solvers) gets ported
as it is, with the same step counts and tolerances. `shopspring/decimal` is used only for
parsing in `internal/utils.ToDecimal` (23 call sites through `To*`). Port only the parsing
and rounding behaviour xlib relies on; there's no need for a decimal crate.

---

## 8. License  **DEFERRED. Decided for now: xrs stays local**

### 8.1 What's true now

- xlib is **private**, and licensed **AGPL-3.0 or commercial**.
- A line-by-line port is a derivative work of xlib, so it carries xlib's license unless the
  copyright holders relicense it.
- **xrs is public, with a GPL-3.0 LICENSE file.** Pushing ported code there would publish
  xlib's logic under the wrong license. **So until this is decided, the port stays local,
  or xrs is switched to private first.**
- uexl-rs's `xlib` and `xlib-sys` crates already say
  `AGPL-3.0-only OR LicenseRef-Commercial` with `publish = false`, and the MIT `uexl` crate
  never depends on them. With `native`, `xlib` would depend on xrs, so xrs's license is
  `xlib`'s license.
- xlib's git history has three authors: two maintainers, and one outside contributor with
  7 commits.

### 8.2 Options

| | xrs license | Requires | Fits |
|---|---|---|---|
| **1** | **AGPL-3.0-only OR commercial**, the same as xlib | Nothing new: replace the GPL LICENSE with xlib's NOTICE and terms | Keeps the dual-licensing business model, and matches uexl-rs's `xlib` crates. Simplest. |
| **2** | MIT / Apache-2.0 | Every xlib copyright holder agrees (including the outside contributor, or their code is rewritten clean-room), and a business decision to give up commercial licensing of the Rust version | Could then live in the MIT `uexl` ecosystem directly, including crates.io |
| **3** | GPL-3.0 (current file) | Agreement to relicense from AGPL | **Not recommended:** weaker than AGPL for network/SaaS use, which is what xlib's NOTICE cares about, and it adds a third license |

**Either way:**
- The Go `math` ports and the gonum ports are BSD-3. That's compatible with all three
  options; NOTICE just has to carry their copyright lines.
- The recorded vectors are generated data and can ship with the tests.

**Decided for now:** xrs is developed locally only. Nothing is pushed to the public repo
and nothing is published to crates.io until the license is settled.

---

## 9. Risks

| Risk | Mitigation |
|---|---|
| Last-bit drift in transcendental, special and iterative functions | §7.1 spike before writing code; port the algorithms rather than substituting; `ulp:N` only as a per-function exception with numbers |
| Weak vectors let wrong ports through (58 functions with no success vector) | Coverage floor in the gate; curated cases from xlib's own tests; differential fuzzing against cgo |
| xlib changes under the port (#33, later fixes) | Pin the xlib commit in `tests/data/VERSION`; when re-recorded vectors fail, the diff shows what changed upstream |
| Go formatting/text semantics (bytes vs runes, `%v`, `FormatFloat`) | `go/fmt.rs` and `go/unicode.rs`, reused from uexl-rs where possible; error-message vectors compare the text exactly |
| Publishing under the wrong license | §8: nothing pushed to the public repo before the decision |

---

## 10. Questions

Answered 2026-12-27:
1. **Bug policy:** A, port against PR #33 and match Go exactly.
2. **`int(NaN/Inf)`:** copy amd64 with `go_int`.
3. **Where X0 lives:** local only; the license stays deferred.

Still open:
4. **Learning notes:** a `docs/learning/` note per step, as in uexl-rs: yes or no?
5. **The xlib follow-up PR** that rejects non-finite counts everywhere (§6.3): open it, or
   not?
