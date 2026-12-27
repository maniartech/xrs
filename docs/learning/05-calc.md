# Step X4: `calc`

Files:
- `src/calc/`: all 69 functions: rounding (`Round`, `MRound`, `Ceiling*`, `Floor*`, `Even`,
  `Odd`, `Int`, `Trunc`), trigonometry and logs, `Sum`/`Product`/`SumProduct`/`SumSQ`,
  combinatorics (`Fact`, `FactDouble`, `Combin`, `CombinA`, `MultiNomial`), `GCD`, `LCM`,
  `Roman`, `Arabic`, `Base`, the matrix functions, `Sequence`, `SeriesSum`, and the random
  functions
- `src/calc/limits.rs`: the size limits #33 added for `MUnit` and `Sequence`
- `src/host.rs`: the hook that supplies random numbers
- `tests/host.rs`: checks for the functions vectors can't check
- uexl-rs `xlib-ffi/cases/calc.jsonl`: 37 curated cases

Before the port, uexl-rs switched to building xlib from PR #33's branch, and the vectors
were recorded again (§6 at the end). Then all 827 calc vectors passed on the first run, and
270,000 random calls in the differential test (66 functions × 4,096) matched Go. Most of calc is one line of Go
over `math`. The interesting parts are where Go's integers, Go's zero, and gonum do
something Rust wouldn't do by default.

## 1. Go's `int` wraps; Rust's doesn't

Go's integer arithmetic wraps silently on overflow. `SUMXMY2` sums squares in `int`:

```go
val := 0
for i := 0; i < xLen; i++ {
	val += (x[i] - y[i]) * (x[i] - y[i])
}
```

With `x = 3037000500` the square is just above `MaxInt64` and wraps to a negative number.
Go returns that wrong number, and so must xrs. In Rust, `a * b` on `i64` panics on overflow
in a debug build and wraps in a release build, so neither is a faithful copy. Rust's
`wrapping_*` methods always wrap:

```rust
let val = x.iter().zip(y).fold(0_i64, |acc, (&a, &b)| {
    let d = a.wrapping_sub(b);
    acc.wrapping_add(d.wrapping_mul(d))
});
```

The same goes for `GCD`, `LCM`, `MultiNomial` (factorials in `int`) and `CombinA`
(factorials in `uint64`). The curated cases include an overflow for each of the `SUM*`
functions, so the vectors would catch a plain `*`.

Remainder is the subtle one. Go defines `MinInt64 % -1` as 0 (and `MinInt64 / -1` as
`MinInt64`). In Rust, both `%` and `/` panic on that overflow, even in release builds.
`wrapping_rem` and `wrapping_div` give Go's answers.

Division by zero is the opposite case: Go panics, and Rust panics too. Every division in
the port checks for zero first.

## 2. Go's zero is `+0`; Rust's float `sum()` is `-0`

```rust
let e: [f64; 0] = [];
e.iter().sum::<f64>()          // -0.0
e.iter().fold(0.0, |s, x| s + x)  // 0.0
```

Rust's `Sum` for floats starts from `-0.0`, because that's the true additive identity
(`-0.0 + x` is `x` for every `x`, even `-0.0`, while `0.0 + -0.0` is `0.0`). Go's
`var sum float64` starts from `+0`. So `Sum([])`, or a sum of nothing but `-0`s, is `0` in
Go and `-0` in Rust, and the vectors print the sign. Every sum in xrs is a
`fold(0.0, ..)`, and `clippy.toml` now forbids `Iterator::sum`, so a later step can't
bring it back by accident.

## 3. `MMult`: copying gonum without gonum

`MMult` is the only calc function that uses gonum (`mat.Dense.Mul`). PORT-PLAN §7.2 said a
triple loop in the right order would give the same bits. Reading gonum's pure-Go `Dgemm`
showed two more details:

```go
for l, v := range a[i*lda : i*lda+k] {
	tmp := alpha * v
	if tmp != 0 {
		f64.AxpyUnitary(tmp, b[l*ldb:l*ldb+n], ctmp)  // c[i][:] += tmp * b[l][:]
	}
}
```

- **It skips a zero `a[i][k]`.** So `[[0, 1]] × [[Inf, 2], [3, 4]]` is `[[3, 4]]`, where a
  plain loop gives `0 × Inf = NaN` in the first cell. A NaN `a[i][k]` isn't skipped
  (`NaN != 0` is true), but `-0` is (`-0 != 0` is false). Rust's `v != 0.0` behaves the
  same in all three cases.
- **Large products run in parallel without changing the order.** Above 4 blocks of 64×64,
  gonum gives each block of `c` to a goroutine, and each goroutine still walks `k` from low to
  high. Every cell gets the same additions in the same order, so the result doesn't depend
  on scheduling. A curated 65×70 by 70×65 case runs that path in Go.

The assembly behind `AxpyUnitary` multiplies and adds separately (no FMA), as Rust's
`*o += v * x` does. Rust never fuses unless you call `mul_add`.

Then `NewDense(rows, cols, flatten(m))` checks only that the number of values is
`rows × cols`. Ragged rows that add up to the right count (`[[1, 2], [3], [4, 5, 6]]` as
3×2) are quietly reshaped, row-major. xrs does the same, and a curated case pins it down.
Any other ragged input makes gonum panic.

## 4. The panics that are left

#33 removed every panic in the recorded vectors, but some calls still panic in Go:
`MultiNomial([70])` (66! wraps to 0 in `int`, then `f / d` divides by zero), `CombinA(70, 3)`,
`MMult` with input gonum rejects, and `RandArray` with a negative size (Go's `make`). The
cgo backend reports these as an error with code `panic` and Go's message. xrs now returns
the same, through `Error::go_panic`:

```rust
if d == 0 {
    return Err(Error::go_panic("runtime error: integer divide by zero"));
}
```

The differential test accepts any error where Go panics. Matching the message as well means
uexl's `XL_MULTINOMIAL` prints the same text whichever backend is in use.

## 5. Matrices without indexing

`indexing_slicing` is denied in xrs, and `MDeterm`'s Gaussian elimination in Go is all
`a[r][c] -= factor * a[i][c]`. The row being subtracted (`i`) and the row being changed (`r`)
are different rows of the same `Vec`, and Rust won't hand out a shared and a mutable borrow
of one `Vec` at once. `split_at_mut` splits it into two slices that can be borrowed
separately:

```rust
let (above, below) = a.split_at_mut(i + 1);
let Some(pivot_row) = above.last() else { break };
for row in below {
    let factor = at(row) / piv;
    if factor == 0.0 { continue; }
    for (x, &p) in row.iter_mut().zip(pivot_row.iter()).skip(i) {
        *x -= factor * p;
    }
}
```

`zip(...).skip(i)` is Go's `for c := i; c < n; c++`. `a.swap(i, pivot)` swaps two rows
(it moves pointers, not values, like Go's `a[i], a[pivot] = a[pivot], a[i]`).

For the 1×1 and 2×2 shortcuts, slice patterns read better than indexing:

```rust
match matrix {
    [[x]] => Ok(*x),
    [[a, b], [c, d]] => Ok(a * d - b * c),
    _ => Ok(eliminate(matrix.iter().map(|row| row.to_vec()).collect())),
}
```

## 6. Loops that Go runs nearly forever

`Combin(1e18, 5e17)` loops 5×10¹⁷ times in Go: effectively forever. So do `FactDouble` and
`CombinA` on big arguments. The differential test keeps such arguments away from Go (its
`too_big` list), but xrs shouldn't hang either. Each of these loops reaches a point after
which nothing can change the result:

- `Combin` and `FactDouble` multiply by positive numbers, and once the product is +Inf it
  stays +Inf;
- `CombinA`'s wrapping `uint64` factorial becomes 0 at 66! (64 factors of 2) and stays 0.

So xrs stops there and returns the answer Go would eventually return. This isn't a
divergence: the result is exactly the same, only sooner.

## 7. A table computed at compile time

Go fills `factTable` (0! to 170!) on first use behind a `sync.Once`. Rust can compute it while
compiling: float arithmetic in a `const` is the same IEEE arithmetic as at run time, so the
table has the same bits Go's has:

```rust
const FACTORIALS: [f64; 171] = {
    let mut t = [0.0; 171];
    t[0] = 1.0;
    let mut i = 1;
    while i <= 170 {
        t[i] = t[i - 1] * i as f64;
        i += 1;
    }
    t
};
```

`for` loops aren't allowed in `const` yet (they use iterators), so it's a `while`. The
`indexing_slicing` allow on it is safe: a bad index in `const` code is a compile error.

## 8. Random numbers: a hook

Go's `rand.Float64` is seeded from the operating system. `wasm32-unknown-unknown` has none:
`SystemTime::now()` panics there, and there's no OS randomness to ask. PORT-PLAN §4.4's
answer is `xrs::host`:

```rust
static RNG: RwLock<Option<fn() -> f64>> = RwLock::new(None);

pub fn set_rng(rng: fn() -> f64) { ... }
pub(crate) fn random() -> f64 {
    let hook = *RNG.read().unwrap_or_else(PoisonError::into_inner);
    hook.map_or_else(splitmix, |f| f())
}
```

- `fn() -> f64` is a plain function pointer: `Copy`, `Send` and `Sync`, so it can sit in a
  `static`. A closure that captures nothing coerces to it, so `set_rng(|| 0.5)` works, and so
  will `set_rng(js_sys::Math::random)` in the browser.
- `RwLock::new` is `const`, so the static needs no lazy initialisation.
- `unwrap_or_else(PoisonError::into_inner)` uses the value even if a thread panicked while
  holding the lock. Nothing that can panic runs under this lock, but it keeps `unwrap` out.
- The default is SplitMix64 over an atomic counter, so no lock is needed. It's seeded once from
  `RandomState`, which is the operating system's randomness where there is one, and a fixed
  key on `wasm32-unknown-unknown`.

Vectors can't check these functions, so `tests/host.rs` checks the range, the shape, Go's
"0 rows means 1", the truncation of whole numbers, and the hook. `set_rng` affects the
whole process, so those checks are one test in their own test binary. Separate tests
run on parallel threads and would replace each other's hook.

## 9. `Arabic` and Unicode case

Go upper-cases the text with `strings.ToUpper`, then rejects any byte that isn't
`IVXLCDM`. Go uses Unicode's *simple* case mapping, one character to one character.
Rust's `to_uppercase` uses the *full* mapping, where `ß` becomes `SS` and `ﬁ` becomes
`FI`. Rather than reason about every case, I listed every character either language
uppercases into one of those seven letters. Apart from ASCII, there is exactly one:
`ı` (U+0131, dotless i) becomes `I` in both. (`ﬁ` becomes `FI` in Rust, but its `F` is
rejected anyway.) So the port checks ASCII plus that one character, and a curated case
(`"ıv"` is 4) records Go's answer.

## 10. Curated cases, and two changes to the gate

Nine calc functions had fewer than 3 success vectors in the grid, including `MMult` and the
three `SUM*` functions, which had none. `cases/calc.jsonl` adds 37 cases, with notes on
the ones that pin down a quirk (gonum's zero skip and reshape, int overflow, zeros before a
minus sign in `Base`, accumulated steps in `Sequence`).

- **Nullary functions.** `Aggregate` takes no arguments and always returns
  `not-implemented`, so it can never have a success vector. A function with no parameters
  has one possible call, so the gate now accepts one vector of either kind.
- **`PermutationA` is back in the grid.** It used to loop forever on an infinite argument,
  so the recorder skipped those calls. #33 computes it as `n^r`, so the grid now records
  them (7 vectors), and the differential test drops its limit. `Combin` and `CombinA` get a
  limit there instead (§6).

## 11. Before X4: re-recording from #33

uexl-rs now builds xlib from `../x-fixes`, PR #33's branch, through `go.mod`'s `replace`,
`xlib-sys`'s default path, and `cmd/gen`'s `-x`. All of them go back to `../x` when #33
merges. The re-recorded vectors changed 126 answers in 28 functions, every one from a #33
fix. No recorded call panics any more (65 did), and nothing varies between runs, so the
`varies` list is empty. #33 also adds 7 correctly spelled names. `tools/skeleton.py
--add-missing` wrote their stubs without touching ported code. The X3 code needed its
four-line `not-available` change (note 04).
