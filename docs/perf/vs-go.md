# xrs next to Go

The same 49 xlib calls, timed in Go (xlib at maniartech/x PR #33, `56edfeb`) and in xrs, with
the same inputs. `scripts/bench-vs-go.sh` reproduces it: `tools/gobench` is Go's side
(`go test -bench`), `benches/vs_go.rs` is xrs's (criterion).

Before timing anything, the script has both sides print every call's answer (floats as their
bits) and stops if any differ. So each row compares the same work with the same result.

Measured 2026-12-29 on an Intel i7-6700HQ (4 cores, 2.6 GHz, Linux), Go 1.27.1, Rust 1.98.

| Function | Go | xrs | xrs vs Go |
|---|---:|---:|---:|
| calc.Sum1000 | 1.34 µs | 1.33 µs | same |
| calc.GCD | 115 ns | 57 ns | **2.0× faster** |
| calc.Roman | 65 ns | 60 ns | same |
| calc.MMult10 | 3.47 µs | 1.59 µs | **2.2× faster** |
| calc.MInverse10 | 229 µs | 245 µs | same |
| calc.MDeterm10 | 1.36 µs | 991 ns | **1.4× faster** |
| text.Proper | 792 ns | 1.11 µs | 1.4× slower |
| text.Substitute | 152 ns | 21 ns | **7.1× faster** |
| text.Trim | 172 ns | 129 ns | **1.3× faster** |
| text.Concatenate | 56 ns | 36 ns | **1.6× faster** |
| text.Text | 454 ns | 276 ns | **1.6× faster** |
| datetime.Date | 52 ns | 16 ns | **3.2× faster** |
| datetime.EDate | 178 ns | 60 ns | **2.9× faster** |
| datetime.YearFrac | 365 ns | 96 ns | **3.8× faster** |
| datetime.WeekNum | 337 ns | 102 ns | **3.3× faster** |
| datetime.NetWorkDaysIntl | 6.73 µs | 2.65 µs | **2.5× faster** |
| engineering.Convert | 74 ns | 58 ns | **1.3× faster** |
| engineering.BesselJ | 73 ns | 72 ns | same |
| finance.FV | 40 ns | 44 ns | same |
| finance.Npv100 | 4.75 µs | 7.35 µs | 1.5× slower |
| finance.Rate | 2.5 µs | 2.69 µs | same |
| finance.Xirr | 11.6 µs | 4.6 µs | **2.5× faster** |
| finance.Price | 618 ns | 711 ns | 1.2× slower |
| finance.Yield | 10 µs | 9.82 µs | same |
| finance.Num2Word | 454 ns | 1.07 µs | 2.4× slower |
| statistics.Average1000 | 1.39 µs | 1.38 µs | same |
| statistics.StdevP1000 | 2.82 µs | 2.86 µs | same |
| statistics.Median1000 | 631 µs | 18.4 µs | **34.3× faster** |
| statistics.PercentileInc1000 | 915 µs | 15.2 µs | **60.1× faster** |
| statistics.Large1000 | 1.13 ms | 15.6 µs | **72.2× faster** |
| statistics.ModeSngl1000 | 86.2 µs | 44.8 µs | **1.9× faster** |
| statistics.Correl1000 | 2.89 µs | 2.87 µs | same |
| statistics.Forecast1000 | 7.01 µs | 7.17 µs | same |
| statistics.NormSInv | 46 ns | 39 ns | **1.2× faster** |
| statistics.TDist | 510 ns | 534 ns | same |
| statistics.GammaInv | 1.01 µs | 1.24 µs | 1.2× slower |
| calc.Abs | 0.615 ns | 1.53 ns | 2.5× slower |
| calc.Round | 7.95 ns | 14 ns | 1.8× slower |
| calc.Sqrt | 2.17 ns | 2.74 ns | 1.3× slower |
| calc.LN | 14 ns | 14 ns | same |
| calc.Fact | 3.54 ns | 7.13 ns | 2.0× slower |
| calc.Combin | 23 ns | 37 ns | 1.6× slower |
| text.Upper | 74 ns | 201 ns | 2.7× slower |
| engineering.Dec2Bin | 46 ns | 216 ns | 4.7× slower |
| engineering.Hex2Dec | 22 ns | 21 ns | same |
| engineering.IMDiv | 28 ns | 6.31 ns | **4.4× faster** |
| finance.PMT | 82 ns | 91 ns | same |
| statistics.NormSDist | 14 ns | 16 ns | same |
| statistics.BinomDist | 35 ns | 42 ns | 1.2× slower |

Geometric mean of Go time / xrs time: 1.45. Of 49 calls, xrs is faster on 20, about the same on 16 and slower on 13 ("same" is within 15%).

## How to read it

- **Run-to-run noise is about 10–20%** on this laptop. Two runs a few minutes apart gave Go's
  `MInverse10` as 175 µs and 229 µs. Treat "same" and the 1.2× rows as ties.
- **Under about 10 ns, the numbers say little.** At that scale the timing loop itself, inlining,
  and whether an answer is kept in a register all matter. Go's `Abs` (0.6 ns) is a single
  instruction; xrs's goes through a `Result`.
- **Go's tiny calls read package variables** (`tools/gobench/inputs_test.go`), so Go's compiler
  can't work them out at compile time: that took Go's `Sqrt` from 0.7 ns to 2.0 ns. xrs's
  inputs go through `black_box`, which does the same for Rust.
- **Some Go functions sort their argument in place,** so each Go iteration copies the input
  first (`cp`). xrs takes `&[f64]` and copies inside, so both sides pay for one copy.
- **Go's time is the median of 3 runs of 500 ms;** xrs's is criterion's estimate over 1 s.
- `ModeSngl1000` uses the input with repeats (`e1000`): every value in `d1000` is different,
  so `ModeSngl` returns `invalid-input` there.

## Where the big differences come from

- **Median, Large, PercentileInc (35–70× faster):** xlib sorts with O(n²) loops. xrs gives
  the same answers with an O(n log n) sort when the order can't show (no NaN; for `Median`,
  also not a zero in the middle with both signed zeros present) and runs Go's loop otherwise.
  See `internal/utils.rs` `sort` and `statistics/median.rs`.
- **ModeSngl (2× faster):** both count with a hash map now. Until 2026-12-29 xrs rescanned the
  array for every element: 181 µs on 1,000 values against Go's 75 µs.
- **Dates (3× faster):** Go's `time.Time` carries a location and a monotonic clock; xrs's dates
  are milliseconds (`i64`) with a minimal port of Go's calendar code.
- **Dec2Bin, Upper, Num2Word, Round (2–5× slower):** these copy Go's string and float
  formatting step by step (`go/fmt.rs`, `go/strings.rs`) to give identical text. Nobody has
  tuned them yet.
