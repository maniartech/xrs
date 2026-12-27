# Step X8a: `statistics` without distributions

Files:
- `src/statistics/`: 74 of the 91 functions. Everything except the distributions built on
  gonum's `distuv` (beta, chi-squared, F, gamma, t) and `ConfidenceT`, which calls `TInv`. Those
  are X8b.
- `src/go/sort.rs`: Go's `slices.Sort` for floats (pattern-defeating quicksort)
- `tools/goprobe/slicesort.go`: Go's answers, in `tests/data/go/slicesort.jsonl` (600 cases)
- `tests/extras.rs`: `SumIf`, `AverageIf`, `CountIf`, `MaxIf` (PORT-PLAN.md §4.5)
- uexl-rs `xlib-ffi/cases/statistics.jsonl`: 148 curated cases

Most of this step is arithmetic loops that port line for line. The rules from earlier steps
still apply: sums start at `+0` with `fold(0.0, ..)` (never `Iterator::sum`), every `math.X`
is the bit-exact port in `src/go/math`, and `int(x)` is `go_int(x)`. This note is about the
four places where Go's behaviour isn't obvious from the source.

## 1. Go's float sort is unstable, and that shows

`QuartileInc`, `Frequency`, `RankAvg` and `ModeMult` call `sort.Float64s`. Since Go 1.22
that's `slices.Sort`, a pattern-defeating quicksort ("pdqsort"):
- up to 12 elements it's an insertion sort, which is stable;
- above that, it partitions around pivots, picks pivots by median of three (or of nine, from
  50 elements), and swaps elements across the slice.

To the sort, `-0` and `0` are equal (`-0 < 0` is false), so it doesn't keep them in input order.
Usually nobody can tell. But `QuartileInc` returns one element of the sorted slice when the
position is a whole number:

```go
pos := k * (n - 1)
lowerIndex := int(math.Floor(pos))
upperIndex := int(math.Ceil(pos))
if lowerIndex == upperIndex {
	return array[lowerIndex], nil
}
```

With 13 values, 7 of them zeros of mixed sign, `QuartileInc(v, 2)` returns `array[6]`. Whether
that's `0` or `-0` depends on exactly which swaps pdqsort made. Go answers `-0`, and the
vector records it.

Rust's `sort_by` is a stable merge sort and `sort_unstable_by` is a different quicksort, so
neither gives Go's order. The goprobe table shows how often that matters: in 388 of its 600
cases, Go's output differs from a stable sort's in the sign of some zero or the position of
some NaN.

So `src/go/sort.rs` ports Go's `zsortordered.go`: `insertionSortOrdered`, `heapSortOrdered`,
`pdqsortOrdered`, `partitionOrdered`, `partitionEqualOrdered`, `partialInsertionSortOrdered`,
`breakPatternsOrdered` (with its xorshift generator, seeded by the length), `choosePivotOrdered`
and the median helpers. It's about 300 lines and has no `unsafe`.

Two details carried over:

**NaN is less than everything.** `cmp.Less` for floats is:

```go
func Less[T Ordered](x, y T) bool {
	return (isNaN(x) && !isNaN(y)) || x < y
}
```

So NaNs sort first, and two NaNs are equal. `less` in `sort.rs` is the same expression.

**Indices stay signed.** Go's loops count with `int` and test things like `j >= 1` or
`i <= j` after `j--`. Porting them to `usize` would turn those tests into underflow panics. The
port keeps `isize` and reads and writes through a small `Data` wrapper, which converts each
index with `usize::try_from` and checks it against the length. Go's own invariants keep every
index in range, and the wrapper means clippy's `indexing_slicing` ban still holds.

Not every sort is Go's `sort.Float64s`:
- `Median` has its own exchange sort (`for i { for j > i { if v[i] > v[j] { swap } } }`),
  copied as it is.
- `PercentileInc`, `PercentileExc`, `TrimMean`, `Large` and `Small` use xlib's `utils.Sort`,
  ported in X1 as `internal::utils::sort`.
- `RankAvg` descending uses `sort.Reverse(sort.Float64Slice(v))`, which puts NaNs *last*
  (`Reverse` swaps the arguments of `Less`, and `Float64Slice.Less` also has NaN first). Its
  order among equal values can't change a rank, so a plain `sort_by` with NaN last is enough.

## 2. Go maps with float keys

`ModeSngl` and `ModeMult` count with `map[float64]int`. Map keys compare with `==`, which
gives three rules:
1. `-0 == 0`, so both zeros are one key.
2. `NaN != NaN`, so every `counts[NaN]++` adds a new key, and `counts[NaN]` reads 0.
3. When `-0` is stored under a `0` key that already exists, Go *replaces the key* with the new
   one. The runtime calls this `NeedKeyUpdate`, and it exists for exactly this case.

Rule 3 is the surprising one. A tiny program shows it:

```go
m := map[float64]int{}
for _, v := range []float64{0, -0.0, 0, -0.0} { m[v]++ }   // (with math.Copysign for -0)
// one key, count 4, and math.Signbit(key) is true
```

`ModeMult` returns map keys, so `ModeMult([0, -0, 2, 2])` is `[-0, 2]` and
`ModeMult([-0, 0, 2, 2])` is `[0, 2]`. Curated cases record both.

A Rust `HashMap<u64, usize>` keyed by `to_bits()` would get rules 1 and 3 wrong. The port
keeps a `Vec<(f64, usize)>`, finds keys with `==` (so NaN never matches, rule 2), and
overwrites the stored key on every hit (rule 3):

```rust
match unique.iter_mut().find(|(k, _)| *k == value) {
    Some(entry) => *entry = (value, entry.1 + 1),
    None => unique.push((value, 1)),
}
```

That's quadratic, where Go's map is linear. These functions see spreadsheet ranges, not
millions of values, so the simple version wins.

PR #33 fixed the run-to-run randomness these functions used to have (maniartech/x#26).
`ModeSngl` now walks the input in order and keeps the first value with the highest count.
`ModeMult` collects the tied keys in map order, which is random, then sorts them. The keys are
distinct, so the sort removes the randomness. The uexl-rs differential test still skipped value
checks for these two functions and `NormSDist`, a leftover from before PR #33. This step
removed that, so it compares their values too.

## 3. `int(NaN)` as an index

Several functions check their argument with `<` and `>`, which NaN gets past:

```go
if k < 0 || k > 1 || n == 0 {      // false for NaN
	return 0, core.ErrInvalidInput
}
pos := k * float64(n-1)            // NaN
integerPart := int(pos)            // MinInt64 on amd64
if integerPart >= n-1 { ... }      // false
return v[integerPart] + ...        // panic: index out of range [-9223372036854775808]
```

The port follows Go to the index. Then `usize::try_from` fails for the negative value, and it
returns `Error::go_panic` with Go's message:

```rust
let Ok(i) = usize::try_from(integer_part) else {
    return Err(Error::go_panic(&format!("runtime error: index out of range [{integer_part}]")));
};
```

`QuartileInc`, `QuartileExc` (where `lower - 1` wraps to `MaxInt64` and the message reads
"with length n") and `TrimMean` (a slice bounds panic) work the same way. Curated cases
record each panic, and the REPL shows the same message on both backends.

## 4. Smaller things

**`_` on an error is Go's zero value.** `HypGeomDist`, `BinomDist` and `NegBinomDist` call
`comb, _ := calc.Combin(...)`. When `Combin` fails, it returns `0`, and xlib carries on with that.
The port writes `combin(..).unwrap_or(0.0)`, which is the same thing. (`unwrap_or` is allowed:
it can't panic.) For `NegBinomDist` with `r = 0`, every term is `Combin(i - 1, -1)`, which fails,
so the answer is 0.

**Variadic arguments are slices.** `Prob(x, p, lower, upper ...float64)` and
`RankAvg(number, values, order ...float64)` take `&[f64]` as the last argument, as the shared
API does. Only the first element is read, and an empty slice means the argument was left out.

**`nil` versus empty.** `AverageIf(v, criteria, averageRange []float64)` tests
`averageRange != nil`. An empty but non-nil slice is still a range, and its length must match.
The xrs extra takes `Option<&[f64]>`: `None` is `nil` and `Some(&[])` is the empty range.

**Callbacks are closures.** The four extras take `impl Fn(f64) -> bool` (or `Fn(&Value)` for
`CountIf`) where Go takes `func(float64) bool`. They stay out of the shared API until UExL
decides how criteria are written. `tests/extras.rs` checks them against values from running
xlib, including `MaxIf` on an empty slice, which panics in Go.

**Unused arguments.** The four `ForecastETS*` functions take `dataCompletion` and
`aggregation` and never read them. `let _ = (data_completion, aggregation);` says so, where an
underscore prefix would change the parameter names that rustdoc shows.

## 5. The vectors

The recorder's grid draws each array argument's length on its own, so two arrays almost never
have the same length. Every function of two arrays (`Correl`, `Pearson`, `Slope`, `Intercept`,
`STEYX`, `Forecast*`, `Covariance*`, `RSq`, `Growth`, `Prob`) had no successful vector. The 148
curated cases cover those, and they record:
- which zero pdqsort leaves at a chosen index (13, 61 and 121 values);
- the map-key sign in `ModeMult`;
- the NaN panics;
- `Prob` with a NaN probability, which passes both its checks (`|NaN − 1| > 1e-9` is false);
- `PermutationA`'s `numeric-overflow`.

Results:
- gate: 947 of statistics' 1,177 vectors (all of X8a's)
- `slicesort.jsonl`: 600 of 600 cases match Go
- differential: 74 functions × 4,096 random calls × 3 seeds, all match Go
