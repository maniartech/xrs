# Step X8b: distributions and `src/special`

Files:
- `src/special/`: gonum v0.16.0's `mathext` (the Cephes port in `mathext/internal/cephes`,
  `GammaIncRegInv`'s root finder, `Lbeta`) and the `stat/distuv` methods xlib calls
- `src/statistics/`: the last 17 functions (`BetaDist`, `BetaInv`, `ChiSq*`, `ConfidenceT`,
  `FDist*`, `FInv*`, `GammaDist`, `GammaInv`, `TDist*`, `TInv`)
- `tools/goprobe/special.go`: gonum's answers, in `tests/data/go/special.jsonl` (15,000 cases)
- uexl-rs `xlib-ffi/cases/statistics.jsonl`: 88 more curated cases

## 1. Why port gonum instead of using a Rust crate

xlib computes, say, a gamma CDF as `distuv.Gamma{...}.CDF(x)`, which ends in Cephes's `igam`. A
Rust statistics crate (`statrs`, for example) has its own algorithms: different series, different
stopping rules, different switch points between methods. Its answers would agree with gonum to
12 or 14 digits and differ in the last bits, which the vectors compare. Its edge cases would
differ too: what `x = NaN` gives, where the function panics, what `a = 0` returns.

So `src/special` is gonum's code, function by function: about 2,200 lines of Rust for about
1,900 of Go. Close to 700 of the Rust lines are `igam`'s 25×25 coefficient table, which rustfmt
lays out one value per line. The same rules as
`src/go/math` apply:
- every `math.X` call is the port in `crate::go::math`, never Rust's `f64::exp`/`ln`/`powf`;
- arithmetic keeps Go's order. `a * b / c` is `(a * b) / c` in both languages, and nothing
  gets "simplified";
- loops keep their limits (`maxIter = 2000`, `incbcf`'s 300 terms, `incbi`'s 100 halvings and 8
  Newton steps).

## 2. Constants Go computes exactly

A Go constant expression is evaluated exactly at compile time, then rounded once to `float64`.
The same expression in Rust rounds every operand and every intermediate result. Usually the
answer is the same, but not always:

```go
var zetaCoefs = [...]float64{
	...
	-1.6938241367317436694528e27 / 236364091,
}
```

The numerator has more significant digits than a `float64` holds. Go divides the exact decimal
and rounds the quotient. Rust rounds the numerator first, then divides, and lands one ulp away
(`…0631` instead of `…0632`). A small Go program printed every such constant's bits, which were
compared with the Rust expression. One differed, and the port writes it as
`f64::from_bits(0xc3d8_dcd5_5548_0632)`. `Ndtri`'s `1.0 - 0.13533528323661269189` matched, but it's
written from Go's bits too, since nothing guarantees that rounding.

## 3. `goto`, as a state machine

Cephes's `incbi` (the inverse incomplete beta function) is C ported to Go, labels and all:

```go
ihalve:
	...
	if math.Abs(yp) < dithresh {
		goto newt
	}
	...
newt:
	if nflg > 0 {
		goto done
	}
	...
	goto ihalve
done:
	...
```

Rust has no `goto`. The port names each label in an enum and runs a loop that dispatches on
the current label. A jump becomes `label = Label::Newt; continue`:

```rust
let mut label = ...;
loop {
    match label {
        Label::Ihalve => { /* ...; label = Label::Newt; */ }
        Label::Newt => { /* ... */ }
        Label::Done => return Ok(x),
    }
}
```

Go's jumps can come from inside a `for` loop, so each arm's inner loop records where it wants
to go (`let mut jump = None; ... jump = Some(Label::Newt); break;`), and the code after the
loop applies it. The variables live outside the loop, starting at zero like Go's
`var a, b, y0, ... float64`, so every label sees the values Go's would.

`incbcf` and `incbd`, the two continued fractions, are the same loop with different terms and
steps. The port keeps one loop and passes the eight `k` values and their steps as arrays. The
operations, and so the bits, are the same.

## 4. Panics and hangs from gonum

Cephes panics on arguments outside its domain (`"cephes: parameter out of bounds"`), and so do
`mathext.InvRegIncBeta` (`"mathext: parameter out of range"`), every distuv `Quantile`
(`"distuv: percentile out of bounds"`) and the root finder (`"Initial interval is not a
bounding interval"`). xlib checks most arguments first, but NaN gets past checks written as
`alpha <= 0`, and some values reach gonum that xlib didn't think of. As everywhere in xrs, each
panic becomes `Err(Error::go_panic(...))`, with gonum's message, and travels up with `?`. That's
why most of `src/special` returns `Result<f64>`.

That raised a new question: xlib often ignores an error, as in `tScore, _ := TInv(...)`. In Go,
`_` drops the error value. A panic inside `TInv` isn't a value, though, and it unwinds through
the `_` as if it weren't there. A plain `.unwrap_or(0.0)` would swallow the panic too.
`internal::utils::ignore_err` does what Go does:

```rust
pub(crate) fn ignore_err(r: Result<f64>) -> Result<f64> {
    match r {
        Err(e) if e.code == ErrorCode::Panic => Err(e),
        r => Ok(r.unwrap_or(0.0)),
    }
}
```

Recording gonum's answers, and the differential test, also found **hangs** in `IgamI(a, p)`.
Its search for an upper bound multiplies `x` by a growing factor until the function value drops
below `p`. When `x` is NaN, it never does. That happens:
- when `a` or `p` is NaN;
- when `a` is subnormal (below about 6e-310), so `1 / (9a)` is +Inf;
- when `a` is near MaxFloat64 (1e300 still returns).

xlib reaches all of them except a NaN `p`. `GammaInv(0.5, NaN, 1)`, `GammaInv(0.5, 5e-324, 15)`
and `GammaInv(1e-9, 1.7976931348623157e308, 0.5)` never return in Go. The port copies that, as
it copies `BinomDistRange`'s and `NegBinomDist`'s endless loops. The differential's `too_big`
skips those arguments, and they're candidates for an upstream report.

## 5. What xlib adds on top

The distributions aren't all gonum. xlib computes several densities itself, and they behave
differently from gonum's log-space densities:
- `BetaDist`'s density is `Γ(α)Γ(β)/Γ(α+β)` directly, so it's NaN (Inf/Inf) once α + β passes
  about 171. The CDF, from gonum, carries on.
- `ChiSqDist`, `GammaDist` and `TDist` use their own density formulas the same way. `TDist`'s
  density is NaN past about 342 degrees of freedom.
- `ChiSqInv` is xlib's own bisection on [0, 100] for 50 steps, so any answer above 100 comes
  out as 99.99999999999996.
- `ChiSqTest` returns twice the chi-squared *density* at the statistic, not Excel's
  right-tail probability.
- `FInvRT(x)` is `1 - FInv(x)`, not `FInv(1 - x)`.
- `ConfidenceT` uses the left-tailed `TInv(alpha)` and takes the absolute value, so
  `ConfidenceT(0.05, 1, 50)` is 0.237 where Excel says 0.284.

The port copies all of these. The curated cases record them, with notes, so the XLIB-NOTES list
of differences from Excel can pick them up.

## 6. Results

- `special.jsonl`: 15,000 of 15,000 gonum calls match, panics included, on the first run
- gate: all 1,265 statistics vectors (91 of 91 functions)
- differential: 17 functions × 4,096 random calls × 3 seeds, all match Go
