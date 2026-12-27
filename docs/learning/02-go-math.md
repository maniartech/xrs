# Step X1b: Go's `math` package, in Rust

Files:
- `src/go/math/`: Go's `math` functions that xlib calls, ported to Rust, one file per
  Go file (or small group of them)
- `src/go/math/exp.rs`: Go's **amd64 assembly** for `Exp`, `Log` and `Hypot`, in Rust
- `src/go/math/tests.rs`: checks every function against Go's own answers
- `tools/goprobe/math.go`: records those answers into `tests/data/go/math/<name>.bin`
- `tools/wasm-math/`: replays the same answers against a wasm32 build, in Node

xlib calls 45 functions and constants from Go's `math` package: `Pow` 50 times, `Exp` 23,
`Gamma` 10, `Erf`, `Lgamma`, `Jn`, `Yn` and the trigonometric functions a few times each.
Its answers depend on the exact bits those functions return. This step makes Rust return
the same bits.

## 1. Why Rust's own functions won't do

Rust's `f64::exp`, `ln`, `powf`, `sin` and the rest don't have their own code. They call
the platform's C maths library: glibc on Linux, a port of musl's on wasm32, Apple's on
macOS. Each is accurate to within about 1 ulp (one step between neighbouring floats),
but each rounds differently from Go. For 200,000 inputs per function:

| Function | Rust std (glibc) differs from Go | Example: Go | Rust |
|---|---|---|---|
| `exp` | 7.1% | `exp(171.6)` = `3.349138399040626e74` | `3.3491383990406257e74` |
| `log` | 0.7% | `log(3)` = `1.0986122886681096` | `1.0986122886681098` |
| `log10` | 17% | `log10(3)` = `0.4771212547196624` | `0.47712125471966244` |
| `pow` | 26% | `pow(2, -0.5)` = `0.7071067811865475` | `0.7071067811865476` |
| `sin` | 22% | `sin(2)` = `0.9092974268256816` | `0.9092974268256817` |
| `tan` | 32% | `tan(1)` = `1.557407724654902` | `1.5574077246549023` |
| `asin` | 18% | `asin(0.9999999)` = `1.5703491131957785` | `1.5703491131957876` |
| `hypot` | 17% | `hypot(1, 1.5)` = `1.8027756377319948` | `1.8027756377319946` |
| `max` | 46 cases | `max(0, -0)` = `0` | `-0` |
| `%` (`Mod`) | 0 | (fmod is exact in both) | |

Rust is more accurate in some of these. `asin(0.9999999)` is about 40 ulp off in Go. But
xrs must copy Go, not fix it. xlib's answers are the reference (PORT-PLAN.md §6).

`sqrt`, `abs`, `floor`, `ceil`, `trunc`, `round` and `copysign` are exact in both
languages (IEEE 754 defines a single right answer), so xrs uses Rust's.

## 2. Go has two versions of some functions

Most of Go's `math` is plain Go code, mostly from FreeBSD's msun library and the Cephes
library. On amd64, though, Go replaces a few functions with assembly: `Exp`, `Log`,
`Hypot`, `Floor`/`Ceil`/`Trunc` (exact, so no matter), and `Max`/`Min`. The assembly
does **not** return the same bits as the Go code it replaces. xlib's vectors were recorded
on amd64, so xrs ports the assembly, in `exp.rs`.

### `Exp` depends on the CPU

`exp_amd64.s` checks at startup whether the CPU has FMA (fused multiply-add: `a*b + c`
with one rounding instead of two). If it does, it uses FMA instructions. Every x86-64 CPU
since about 2013 has it, and the machine that recorded the vectors does. So **Go's own
answers depend on the CPU**: without FMA, 4.8% of `exp` results change. One example is
`exp(π)`: `23.140692632779267` with FMA, `23.14069263277927` without.

xrs copies the FMA path, with `f64::mul_add`. That is an exact fused multiply-add on
every target: in hardware where there is one, in software where there isn't (as in
wasm32). So xrs gives the same answer everywhere, even where Go wouldn't.

### `Log` mishandles subnormals

`log_amd64.s` gets the exponent straight from the float's bits. Go's plain `log` first
scales subnormal numbers (below 2.2e-308) up into the normal range. The assembly doesn't,
so its answers for subnormals are wrong, and differ from plain Go's. xrs copies the
assembly, wrong answers included.

## 3. Details that change bits

These details mattered. Each one would make some cases fail.

**Go folds constants exactly.** `1/Ln10`, `4/Pi`, `1/SqrtPi` and `3*Pi/4` in Go source are
computed with exact arithmetic at compile time, then rounded once. In Rust, `1.0 / LN_10`
divides two already-rounded floats and can come out one bit different. Each such
constant was checked against an exact computation (Python's `fractions`/`decimal`).
Where Rust has the exact value (`LOG10_E` is exactly `1/Ln10` rounded), xrs uses it.

**`-0` is not `abs`.** Go writes `if x < 0 { x = -x; sign = true }`. That leaves `-0`
as `-0`, and `Sinh(-0)` returns `-0`. Writing `x.abs()` in Rust turns it into `+0`. The
golden tests caught this in `sinh`, `asinh` and `atanh`.

**Shifts.** Go's `x << 64` is `0`. Rust's panics in debug builds, and in release builds
it shifts by `64 % 64 = 0`, so `x` comes back unchanged. `trig_reduce` needs Go's
behaviour, so it uses `checked_shl(n).unwrap_or(0)`.

**Integer conversions.** Go's `int(f)` and `int64(f)` give `i64::MIN` for NaN and
out-of-range floats on amd64 (see 01-go-runtime.md). `Gamma` uses `int64(p)` to get a
sign, and `Expm1` uses `int(...)` to get an exponent. Both use `go_int`. Go's `int` also
wraps on overflow, so `Jn` and `Yn` use `wrapping_add`/`wrapping_neg` on `n`.

**`Max` and `Min`.** In Go, `+Inf` beats NaN in `Max`, NaN beats everything else, and
`Max(-0, +0)` is `+0`. Rust's `f64::max` ignores NaN instead.

**`switch` fallthrough.** `Lgamma`'s `case 7: … fallthrough case 6: …` became a loop.
The first version was off by one, and the golden tests caught it.

## 4. How it's checked

`tools/goprobe/math.go` calls each of the 39 functions on edge cases (0, -0, ±Inf, NaN,
subnormals, overflow thresholds, multiples of π, poles), then on random inputs up to
1,024 cases. It writes each input and output as raw little-endian float64 bits, because
bits are the point: a text format could round them.

`src/go/math/tests.rs` replays every file and compares bits (NaN equals NaN, whatever its
payload). It also fails if a recorded function has no test.

For a bigger run:

```bash
cd tools/goprobe && go run . -n 200000 -out ../../target/goprobe
```

```bash
XRS_GO_MATH_DIR=target/goprobe cargo test --release --lib math
```

All 39 functions match Go on all 200,000 cases each.

`scripts/check.sh` also builds the math module for wasm32 (`tools/wasm-math/`, which
compiles `src/go/math` in place) and replays the same files in Node. The browser has no
FMA instruction, so this shows the software `mul_add` really is exact. All 7.8 million
cases of the big run match there too.

## 5. What's left for later

- **`math/cmplx`.** Engineering (X6) uses `cmplx.Sin`, `Cos`, `Tan`, `Cot`, `Sinh`,
  `Cosh`, `Log`, `Log10` and `Conj`. They are built on these functions (`cmplx.Abs` is
  `Hypot`, which is why the `Hypot` assembly port matters).
- **gonum.** Statistics (X8) uses `gonum/stat/distuv` and `gonum/mat`. Those are pure Go
  on top of `math`, so they port the same way.
- **Functions xlib doesn't call** (`Cbrt`, `Log2`, `Remainder`, …) aren't ported.
