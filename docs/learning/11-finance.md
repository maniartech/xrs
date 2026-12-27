# Step X9: finance

Files:
- `src/finance/`: 62 functions, plus `solver_helpers.rs` (shared day counts, Newton's method) and
  `compute.rs` (number words, with `init.go`'s tables)
- `src/datetime/days.rs`: `days_t` and `days360_t`, the `Time` versions of `Days` and `Days360`
- `src/go/time.rs`: `Time::after` and `Time::is_zero`
- uexl-rs `xlib-ffi/cases/finance.jsonl`: 193 curated cases

With finance, every one of xlib's 360 functions is ported.

## 1. Times made inside a function

Until now, a time came in from the API as Unix milliseconds and went straight to a datetime
function, which converts it with `Time::from_ms`. Finance makes its own times too. The coupon
functions step from the maturity date back to the settlement date with `AddDate`, and pass
the dates they find to `datetime.Days`:

```go
prevCoupon := findPreviousCouponDate(settlement, maturity, frequency)
nextCoupon := findNextCouponDate(settlement, maturity, frequency)
days := datetime.Days(nextCoupon, prevCoupon)
```

The xrs datetime functions take `i64` milliseconds, so finance could convert each coupon date
back with `unix_milli()`. That round trip is exact only while the time fits in milliseconds,
and Go's `time.Time` has a much wider range. So days.rs now keeps the body in a `Time` version,
and the public function only converts and calls it:

```rust
pub fn days(date1: i64, date2: i64) -> Result<f64> {
    Ok(days_t(Time::from_ms(date1), Time::from_ms(date2)))
}

pub(crate) fn days_t(date1: Time, date2: Time) -> f64 {
    serial(date1) - serial(date2)
}
```

`pub(crate)` keeps `days_t` out of the public API, and `pub use days::*` in datetime/mod.rs
re-exports it inside the crate, so finance writes `use crate::datetime::days_t`.

Go's `time.Time` methods map one-to-one: `t.Before(u)` is `t.before(u)` (already there),
`t.After(u)` is the new `t.after(u)`, `t.Equal(u)` is `t == u` (all times are UTC, so equal
fields mean equal instants), and `t.IsZero()` is `t.is_zero()`, which is January 1 of year 1,
or `-62135596800000` milliseconds.

## 2. Closures for Go's function values

Go's yields hand a price function to a solver:

```go
func solveBondYield(priceFn func(float64) (float64, error), target float64) (float64, error) {
	return newtonSolve(0.1, func(yield float64) (float64, float64, error) { ... })
}
```

In Rust, a parameter can be any closure with the right signature: `impl Fn(f64) -> Result<f64>`.
The closures capture the dates and rates around them, as Go's do:

```rust
solve_bond_yield(
    |yield_| bond_price(settlement, maturity, rate, yield_, redemption, frequency, basis),
    pr,
)
```

`newton_solve` takes `impl FnMut(f64) -> Result<(f64, f64)>`: Go's `(float64, float64, error)`
becomes a `Result` of a pair. The solver copies Go exactly (tolerance 1e-12, 100 steps, the
restart at 0.1 for a guess at or below -0.999999999, and a stop when the derivative is 0, NaN or
infinite), so it takes the same steps and lands on the same bits.

`yield` is a reserved word in Rust (for generators), so the parameter is `yield_`. The
skeleton generator already did that.

## 3. Go's `switch basis` compares floats

The same five-way switch appears in five places:

```go
switch basis {
case 0, 2, 4:
	B = 360
case 1:
	...
default:
	return 0, core.ErrInvalidInput
}
```

`basis` is a `float64`, so `case 0` means `basis == 0`. A basis of 0.5 or NaN is invalid here,
even though other functions in the same file pass 0.5 through `int(basis)` and treat it as 0.
The port keeps the distinction: `year_days` compares floats with `==`, and the coupon functions
use `go_int(basis)`. Rust can't `match` on floats this way anyway, so it's an `if` chain.

## 4. Loops: copy or compute?

`TBillEq` counts days on a 30-day month by adding 30 once for each month:

```go
for i < months {
	dsm += 30
	i++
}
```

For dates 200 million years apart, that's billions of additions. The port writes
`dsm += 30 * (months - 1)` instead. With integers, that gives the same answer, as long as nothing
overflows, and the range of `time.Time` years keeps it far from that.

Most finance loops are different: they add or multiply floats (`for i := 1.0; i <= period;
i++`). There the order of the steps decides the last bits of the answer. Those are copied as
loops, endless cases included: `DB`, `DDB`, `Amordegrc`, `CumIPMT` and `VDB` never return in
Go for a period of `+Inf`, or past 2^53, where `i++` stops changing `i`. The differential
test's `too_big` skips those arguments, as it does for `Effect` and the statistics loops.

## 5. What xlib does differently from Excel

The curated cases record these, with notes:
- `Disc` and `PriceMat` take the actual day count as earlier minus later date, so for basis 1–3
  the answers have the wrong sign (the arguments of Excel's `DISC` example give -0.00069).
- `YieldDisc` is `Disc`.
- `Num2Word` reads the cents through `Atoi`, which drops a leading zero: "12.05" reads "twelve
  and fifty cent". A zero group keeps its separator's trailing space ("one million ").
  Numbers of 10^18 and more panic on `powerInternational[6]`, and `Num2WordInd` panics from
  10^13 on `power[6]`.
- `Amordegrc` ignores both dates, and its depreciation goes negative after the book value
  reaches salvage.
- `Received` passes the basis to `YearFrac`, which rejects 4. The error is dropped (`_`), so
  the year fraction is 0, and the answer is the investment.
- `Duration` and `OddFPrice` count periods their own way (`365 / freq` days a period, or
  whole coupons from `first_coupon`), not Excel's way.

## 6. Results

- gate: all 1,035 finance vectors, 62 of 62 functions. All 360 xlib functions and all 4,903
  vectors pass.
- differential: 62 functions × 4,096 random calls × 3 seeds, all match Go
- REPL: the cgo and native backends print the same results for coupon dates, prices, yields,
  `Xirr`, `Rate`'s convergence failure and `Num2WordInd`'s panic
