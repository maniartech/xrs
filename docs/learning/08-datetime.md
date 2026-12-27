# Step X7: `datetime`

Files:
- `src/datetime/`: all 28 functions
- `src/go/time.rs`: Go's `time.Time` arithmetic (`Date`, `AddDate`, `Add`, `Sub`, the calendar
  fields, `ISOWeek`) and the bit of `time.Parse` that `TimeValue` uses
- `src/host.rs`: `set_clock`, for `Now`, `Today` and `DateValue("5-mar")`
- `tools/goprobe/gotime.go`: Go's answers, in `tests/data/go/gotime.jsonl` (11,252 cases)
- uexl-rs `xlib-ffi/cases/datetime.jsonl`: 99 curated cases

## 1. A `time.Time` is not Unix milliseconds

The xlib API passes every time as `i64` Unix milliseconds. Inside Go, though, xlib works on
`time.Time` values, which hold two fields:
- seconds since January 1 of year 1 (`ext`, an `int64`);
- nanoseconds (`wall`).

The calendar functions convert those seconds into an "absolute" count that starts 292 billion
years ago, then split it into centuries, years and days with `uint64` arithmetic. That covers
every `int64` second, so Go never fails on a date. It just wraps.

That matters because xlib passes floats straight into `time.Date`:

```go
func Date(year, month, day float64) time.Time {
	return time.Date(int(year), time.Month(int(month)), int(day), 0, 0, 0, 0, time.UTC)
}
```

`Date(1e9, NaN, 10)`: `int(NaN)` is `MinInt64` on amd64. `time.Date` normalizes the month with
`norm`, which subtracts wrapped multiples of 12 from the year. The day count overflows
`uint64` and the seconds overflow `int64`. The result is a valid `time.Time`, and its
`UnixMilli()` is -5336598316549471232. That's the vector xrs has to match.

So `src/go/time.rs` ports Go's code rather than using a date library. `Time` holds the same
`ext` and `nsec` fields. Every operation is Go's line, with `wrapping_add`, `wrapping_mul` and
`as u64` wherever Go's `int` or `uint64` would wrap. A date library like `chrono` would reject
these values, or panic on them, where Go doesn't.

Not everything wraps:
- **`Add` saturates.** When the seconds overflow, Go pins them to ±(2^63 − 1).
- **`Sub` saturates too,** but differently. It computes the difference in wrapping
  nanoseconds, then checks whether `u.Add(d) == t`. If not, it returns the most negative or
  most positive `Duration`. A `Duration` covers only ±292 years, so the
  `DateValue` of a date more than 292 years from 1900 is "wrong" in Go, and xrs copies that.

## 2. Checking against Go first

Before porting any datetime function, I added `tools/goprobe/gotime.go`. It records:
- `time.Date` with random fields: sensible dates, and huge or edge `int64`s (`MinInt64`,
  `2^62`, …). For each result, every calendar field: year, month, day, clock, weekday, year
  day, ISO week, `UnixMilli`;
- the same fields for `time.UnixMilli(ms)` over the whole `int64` range;
- `AddDate`, `Add` and `Sub` (with its saturation) on random pairs;
- `time.Parse` with TimeValue's six layouts, on 42 tricky strings.

The probe uses its own random source, so adding it didn't change the other files' inputs (the
lesson from X5). All 11,252 cases matched on the first run, before I wrote any datetime
function. After that, all 252 recorded vectors passed on the first run too.

## 3. `time.Parse`, just enough of it

`TimeValue` tries six layouts (`15:04:05`, `3:04 PM`, …). Go's `Parse` rules for those are
less obvious than they look:
- **A fraction after the seconds is accepted** even though the layout has none:
  `12:30:45.75` parses with `15:04:05`. It's a special case in Go's `stdSecond` branch.
- **A space in the layout matches any run of spaces** in the value, including none at the end.
  So `1:05  PM` (two spaces) matches `3:04 PM`, but `1:05PM` doesn't.
- **`AM`/`PM` must be upper case.** Month and day names are case-insensitive in Go, but
  `AM`/`PM` are compared byte for byte.
- `getnum` reads at most two digits, and exactly two for `04` and `05`. So `1:5` fails, and
  `123:45` leaves `3:45` over.

`parse_clock` implements those elements and nothing else. It returns `None` for any other
layout element, so it can't silently parse a layout it doesn't understand.

## 4. The clock

`SystemTime::now()` panics on `wasm32-unknown-unknown`. So, as with `set_rng` in X4, the clock
is a hook, `xrs::host::set_clock`:
- by default it reads the system clock;
- on wasm32 without a hook, the three calls that need it return an error instead of
  panicking.

`DateValue("5-mar")` is one of those calls: a day and month with no year use the current
year. That's why no curated case can record it: its vector would change every January.

## 5. xlib's quirks, kept

- **`WorkDay` drops the wrong holiday.** When a day is a holiday, it removes the *first*
  holiday from its list, not the one that matched. With holidays `[Feb 5, Feb 2]`, skipping
  Feb 2 drops Feb 5. Feb 5 then counts as a working day.
- **`WorkDay` never steps backwards:** a negative count returns the start date.
- **`WorkDayIntl` returns days since 1900-01-01,** not a serial number, so it's one less than
  `DATEVALUE` from March 1900 on. It keeps the time of day as a fraction.
- **`WeekNumIso` isn't ISO 8601.** It counts weeks from the year's first Monday, so days
  before it are in week 0. `IsoWeekNum` is the real ISO week.
- **Weekend masks are byte-indexed.** In `NetworkDaysIntl`'s seven-character mask, Go's
  `for i, c := range weekend` gives byte offsets. `"1é1000"` is seven bytes, and the `1`
  after `é` sits at byte 3, so it marks Thursday, not Wednesday. The curated case counts a
  single Wednesday, which is 1 in Go; a character index would make it a weekend day (0). My
  first version of that case used `"1é10000"`, which is eight bytes and just
  `invalid-input`. My second counted two whole weeks, where both readings happen to give 10.
- **`DateValue` slices the month name by bytes** (`monthS[:3]`). The port slices bytes too,
  repairs them with `lossy`, and lowers them with Go's case mapping from X5.

## 6. A fix to the differential test

The differential test skips arguments that would make a loop run for ages (`too_big`). Its
rule for `WorkDay` checked every argument, including the dates, which are Unix
milliseconds around 10^12. So it skipped nearly every `WorkDay` case. The rule now ignores
`time.Time` arguments, as the Go recorder's rule already did. It also has a new entry for
`WorkDayIntl`: a NaN `days` becomes `MinInt64`, and the loop would then take 2^63 steps in
Go too.
