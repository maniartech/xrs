# Step X6: `engineering`

Files:
- `src/engineering/`: all 55 functions
- `src/go/math/cmplx.rs`: Go's `math/cmplx` (the 8 functions xlib calls) and Go's complex
  `*` and `/`
- `tools/goprobe/cmplx.go`: Go's answers for those, in `tests/data/go/math/c*.bin`
- uexl-rs `xlib-ffi/cases/engineering.jsonl`: 53 curated cases

Most of engineering is short functions over pieces that earlier steps ported:
- Go's `int(x)` (X1): `go_int`.
- `strconv.ParseInt` (X1): `parse_int`.
- `math.Erf`, `Jn`, `Yn`, `Gamma`, `Pow` (X1b).
- `calc.Base` (X4).

The new piece is complex numbers.

## 1. Complex division is a function call in Go

In Go, `x / y` on two `complex128` values doesn't compile to a few float operations. The
compiler emits a call to `runtime.complex128div`. That function uses Smith's algorithm:
divide by whichever part of `y` is bigger, so the intermediate values don't overflow. When
both parts of the result come out NaN, it then applies C99's corrections:

```go
case m == 0 && (!isNaN(a) || !isNaN(b)):
	e = copysign(inf, c) * a
	f = copysign(inf, c) * b
```

So `1 / (0+0i)` in Go is `(+Inf, NaN)`, not `(NaN, NaN)`. xlib's `IMCSC` is `1 / cmplx.Sin(x)`,
so `IMCSC(0)` is exactly that. `IMDiv` checks for a zero divisor first, so it never gets
there.

Multiplication is different: Go compiles `x * y` inline with the schoolbook formula,
`(ac − bd) + (ad + bc)i`. There's no C99 infinity recovery, and on amd64 no fused
multiply-add. `(+Inf + 0i) * (0 + 1i)` is `(NaN, +Inf)`, because `Inf × 0` is NaN.

Rust has no built-in complex type. The `num-complex` crate exists, but its `/` uses a
different formula, so its bits would differ. `cmplx.rs` ports Go's two operators line by
line.

## 2. `math/cmplx` is short

Go's `cmplx.Sin` is a switch over the special cases (an infinite or NaN part), followed by:

```go
s, c := math.Sincos(real(x))
sh, ch := sinhcosh(imag(x))
return complex(s*ch, c*sh)
```

With `Sincos`, `Sinh`, `Cosh` and `Exp` already bit-exact from X1b, porting `Sin`, `Cos`,
`Sinh` and `Cosh` meant copying the switches carefully. One detail: Go's `switch` doesn't fall
through. In `Sin`, when `im` is infinite but `re` is a finite non-zero number, the nested
switch matches nothing. Go then leaves the whole switch and computes the general formula,
without testing the third case. An `if … else if` chain in Rust does the same.

`Log` is `(log|x|, arg x)` with Go's `Hypot` and `Atan2`. `Log10` multiplies both parts by
`math.Log10E`. That's Go's untyped constant `1/Ln10`, rounded once, which is the same `f64`
as Rust's `LOG10_E`.

## 3. `Tan` and `Cot` near their poles

`tan(x+iy) = (sin 2x + i·sinh 2y) / (cos 2x + cosh 2y)`. When the denominator is small,
the sum cancels: `cos 2x ≈ −1` and `cosh 2y ≈ 1`. Go (following Cephes) then switches to a
Taylor series, `tanSeries`. Before summing, the series reduces `2x` modulo π. For huge
arguments (≥ 2^30), it uses a Payne–Hanek reduction: multiply by 1/π held as 1,280 bits,
using 128-bit products.

Go writes that with `bits.Mul64` and `bits.Add64`. In Rust:
- `bits.Mul64` is a `u128` product split into halves.
- `bits.Add64` is `overflowing_add`.
- Go's `x << 64` is 0. Rust's `<<` by 64 overflows instead: it panics in debug builds and
  wraps the shift amount in release. So the shifts go through `checked_shl(...).unwrap_or(0)`.

The probe's random inputs include multiples of π/2 plus a tiny offset, and values up to
2^930, so they reach both paths. Of the 1,465 `ctan` cases, 55 use the series, and 13 of
those use the big reduction. All of them, and all 10 complex tables, matched Go bit for bit
on the first run.

`check.sh` also replays these tables on wasm32 (`tools/wasm-math`), like the other math
tables. That matters most for `*`: a compiler that fused `a*c − b*d` into one FMA would change
the last bit. The wasm tool compiles `src/go/math` into its own crate, so it defines its own
`Complex` (the same struct) for `cmplx.rs` to use. It also has a second export, `call4`, for
the operators' four inputs.

## 4. Go maps return 0 for a missing key

```go
func ConvertMass(number float64, fromUnit, toUnit string) float64 {
	return ((1.0 / toGram[toUnit]) * (number * toGram[fromUnit]))
}
```

`ConvertMass` is public and doesn't check its units. In Go, `toGram["x"]` is 0, not an error,
so:
- `ConvertMass(1, "x", "g")` is `1 × 0 = 0`;
- `ConvertMass(1, "g", "x")` is `(1/0) × 1 = +Inf`.

The Rust port looks units up with `.find(...).map_or(0.0, ...)` to get the same zero.

`ConvertForce`, `ConvertPressure` and `ConvertTemperature` return the number unchanged when
the units are equal, even unknown ones. `ConvertTemperature` reads an unknown source unit as
0 °C, and converts to Réaumur for an unknown target (the `default:` of its switch).

xlib's volume table maps `"m3"` to the cubic light-year factor (`l2Ly3`), not to `l2M3`
(1000). That's a bug, but the port keeps it, and a curated case records it.

## 5. Base conversions through decimal digits

```go
func Bin2Dec(x float64) int64 {
	val, _ := strconv.ParseInt(strconv.Itoa(int(x)), 2, 64)
	return val
}
```

`Bin2Dec(101)` prints the float's integer as decimal (`"101"`), then reads those digits as
binary: 5. A digit of 2 or more is a syntax error, and the ignored error leaves `val` at 0. So
`Bin2Dec(12)` is 0, and so is `Bin2Dec(NaN)`: `int(NaN)` is `MinInt64`, whose digits aren't
binary.

The chained conversions, such as `Oct2Hex = Dec2Hex(float64(Oct2Dec(x)))`, go through a
`float64` in the middle. Octal numbers with 18 digits are bigger than 2^53, so that step can
round. The port keeps the same `as f64` step (`via_float`).

## 6. Smaller details

- **`BitLShift` loses high bits:** `int64 << 52` in Go drops whatever is shifted out, and so
  does Rust's `wrapping_shl`. `BitLShift(2^47 − 1, 52)` is negative.
- **`ImAbs` is `sqrt(re² + im²)`**, not `Hypot`, so `ImAbs(1e200 + 1e200i)` is `+Inf`.
- **`ErfPrecise` is less precise than `Erf`:** it's the Abramowitz–Stegun 7.1.26
  approximation, good to about 1.5e-7.
- **`BesselK` is not implemented** in xlib. It returns `not-implemented`.
- **Curated cases:** random strings never spell a unit name, so `Convert` had no success
  vectors. The 53 curated cases cover every unit category, unknown units, the `m3` bug, base
  conversion edges, bit shifts, complex division and both `Tan` series paths.
