package main

import (
	"encoding/binary"
	"flag"
	"fmt"
	"math"
	"os"
	"path/filepath"
)

var mathN = flag.Int("n", 1024, "cases per math function")

// A math function as the probe calls it: inputs and outputs as float64
// (ints converted), so every file is a flat run of little-endian float64s:
// in[0..nin], out[0..nout], in[0..nin], ...
type mathFn struct {
	name     string
	nin      int
	nout     int
	call     func(in []float64) []float64
	gen      func() []float64 // random inputs
	special  [][]float64      // fixed inputs, tried first
	rangeMin float64          // the "core" range used by the default generator
	rangeMax float64
}

// mathEdges are inputs every one-argument function is tried on.
var mathEdges = []float64{
	0, math.Copysign(0, -1), 1, -1, 0.5, -0.5, 2, -2, 3, 10, -10, 0.1, 1e-5, 1e-10, 1e-300,
	math.SmallestNonzeroFloat64, -math.SmallestNonzeroFloat64, 2.2250738585072014e-308,
	1e-310, math.MaxFloat64, -math.MaxFloat64, math.Inf(1), math.Inf(-1), math.NaN(),
	math.Pi, math.Pi / 2, math.Pi / 4, 2 * math.Pi, -math.Pi, 3 * math.Pi / 2, 100, 1000, 1e10,
	1e15, 1e20, 1e22, 1 << 29, 1 << 30, 1<<53 + 1, 1e300, 709.78, 709.79, -745.13, -745.14,
	-708.4, 0.9999999, 1.0000001, 171.6, 171.7, -170.5, 0.7071067811865476, 2.5, -2.5, 4.5,
	6, 7, 8, 1e-8, 5e-8, 0.25, 0.75, 0.999, -0.999, 1.5, 26, 27, 28, -6, 30, 1e5,
}

func uniform(lo, hi float64) float64 { return lo + rng.Float64()*(hi-lo) }

func logUniform(maxExp float64) float64 {
	f := math.Pow(10, uniform(-maxExp, maxExp))
	if rng.IntN(2) == 0 {
		return -f
	}
	return f
}

// mixed draws from four distributions: the function's core range, wide
// magnitudes, the whole float64 range, and random bit patterns.
func mixed(lo, hi float64) float64 {
	switch rng.IntN(4) {
	case 0, 1:
		return uniform(lo, hi)
	case 2:
		return logUniform(12)
	default:
		if rng.IntN(2) == 0 {
			return logUniform(307)
		}
		return math.Float64frombits(rng.Uint64())
	}
}

func one(f func(float64) float64, lo, hi float64) (func([]float64) []float64, func() []float64) {
	return func(in []float64) []float64 { return []float64{f(in[0])} },
		func() []float64 { return []float64{mixed(lo, hi)} }
}

func randInt(lo, hi int) float64 { return float64(lo + rng.IntN(hi-lo+1)) }

func mathFns() []mathFn {
	var fns []mathFn
	add1 := func(name string, f func(float64) float64, lo, hi float64) {
		call, gen := one(f, lo, hi)
		fns = append(fns, mathFn{name: name, nin: 1, nout: 1, call: call, gen: gen})
	}
	add1("exp", math.Exp, -750, 750)
	add1("log", math.Log, 0, 1e6)
	add1("log10", math.Log10, 0, 1e6)
	add1("log1p", math.Log1p, -1, 10)
	add1("expm1", math.Expm1, -50, 50)
	add1("gamma", math.Gamma, -200, 200)
	add1("erf", math.Erf, -6, 6)
	add1("erfc", math.Erfc, -6, 30)
	add1("erfinv", math.Erfinv, -1, 1)
	add1("erfcinv", math.Erfcinv, 0, 2)
	add1("j0", math.J0, -100, 100)
	add1("j1", math.J1, -100, 100)
	add1("y0", math.Y0, 0, 100)
	add1("y1", math.Y1, 0, 100)
	add1("sin", math.Sin, -10, 10)
	add1("cos", math.Cos, -10, 10)
	add1("tan", math.Tan, -10, 10)
	add1("sinh", math.Sinh, -30, 30)
	add1("cosh", math.Cosh, -30, 30)
	add1("tanh", math.Tanh, -30, 30)
	add1("asin", math.Asin, -1.1, 1.1)
	add1("acos", math.Acos, -1.1, 1.1)
	add1("atan", math.Atan, -10, 10)
	add1("asinh", math.Asinh, -100, 100)
	add1("acosh", math.Acosh, 0.5, 100)
	add1("atanh", math.Atanh, -1.1, 1.1)

	fns = append(fns, mathFn{
		name: "lgamma", nin: 1, nout: 2,
		call: func(in []float64) []float64 {
			l, s := math.Lgamma(in[0])
			return []float64{l, float64(s)}
		},
		gen: func() []float64 { return []float64{mixed(-200, 200)} },
	})
	fns = append(fns, mathFn{
		name: "frexp", nin: 1, nout: 2,
		call: func(in []float64) []float64 {
			f, e := math.Frexp(in[0])
			return []float64{f, float64(e)}
		},
		gen: func() []float64 { return []float64{mixed(-10, 10)} },
	})
	fns = append(fns, mathFn{
		name: "modf", nin: 1, nout: 2,
		call: func(in []float64) []float64 {
			i, f := math.Modf(in[0])
			return []float64{i, f}
		},
		gen: func() []float64 { return []float64{mixed(-1e6, 1e6)} },
	})
	fns = append(fns, mathFn{
		name: "pow10", nin: 1, nout: 1,
		call: func(in []float64) []float64 { return []float64{math.Pow10(int(in[0]))} },
		gen:  func() []float64 { return []float64{randInt(-400, 400)} },
	})
	pair := func(lo, hi float64) func() []float64 {
		return func() []float64 {
			x := mixed(lo, hi)
			y := mixed(lo, hi)
			switch rng.IntN(4) {
			case 0:
				y = math.Trunc(y) // an integer exponent/divisor
			case 1:
				y = randInt(-20, 20)
			}
			return []float64{x, y}
		}
	}
	add2 := func(name string, f func(x, y float64) float64, gen func() []float64) {
		fns = append(fns, mathFn{
			name: name, nin: 2, nout: 1, gen: gen,
			call: func(in []float64) []float64 { return []float64{f(in[0], in[1])} },
		})
	}
	add2("pow", math.Pow, pair(-10, 10))
	add2("atan2", math.Atan2, pair(-10, 10))
	add2("mod", math.Mod, pair(-100, 100))
	add2("max", math.Max, pair(-10, 10))
	add2("min", math.Min, pair(-10, 10))
	add2("hypot", math.Hypot, pair(-10, 10))
	add2("ldexp", func(f, e float64) float64 { return math.Ldexp(f, int(e)) }, func() []float64 {
		return []float64{mixed(-10, 10), randInt(-1100, 1100)}
	})
	nx := func() []float64 { return []float64{randInt(-10, 60), mixed(-100, 100)} }
	add2("jn", func(n, x float64) float64 { return math.Jn(int(n), x) }, nx)
	add2("yn", func(n, x float64) float64 { return math.Yn(int(n), x) }, nx)
	return fns
}

func writeMath(dir string) {
	dir = filepath.Join(dir, "math")
	must(os.MkdirAll(dir, 0o755))
	specials2 := [][]float64{}
	for _, x := range []float64{0, math.Copysign(0, -1), 1, -1, 2, -2, 0.5, 10, math.Inf(1), math.Inf(-1), math.NaN(), 1e300, -1e-300, 3} {
		for _, y := range []float64{0, math.Copysign(0, -1), 1, -1, 2, -2, 0.5, -0.5, 3, 1e300, math.Inf(1), math.Inf(-1), math.NaN(), 1.5} {
			specials2 = append(specials2, []float64{x, y})
		}
	}
	for _, fn := range mathFns() {
		var inputs [][]float64
		switch fn.nin {
		case 1:
			for _, e := range mathEdges {
				inputs = append(inputs, []float64{e})
			}
		case 2:
			if fn.name == "jn" || fn.name == "yn" || fn.name == "ldexp" {
				for _, n := range []float64{-3, -1, 0, 1, 2, 5, 20} {
					for _, x := range []float64{0, math.Copysign(0, -1), 1, -1, 2.5, 30, 1e10, math.Inf(1), math.Inf(-1), math.NaN(), 1e-300} {
						inputs = append(inputs, []float64{n, x})
					}
				}
				if fn.name == "ldexp" {
					for i := range inputs {
						inputs[i][0], inputs[i][1] = inputs[i][1], inputs[i][0]*200
					}
				}
			} else {
				inputs = append(inputs, specials2...)
			}
		}
		if fn.name == "pow10" {
			inputs = nil
			for n := -330; n <= 330; n += 7 {
				inputs = append(inputs, []float64{float64(n)})
			}
		}
		for len(inputs) < *mathN {
			inputs = append(inputs, fn.gen())
		}
		inputs = inputs[:*mathN]

		buf := make([]byte, 0, len(inputs)*8*(fn.nin+fn.nout))
		for _, in := range inputs {
			for _, x := range in {
				buf = binary.LittleEndian.AppendUint64(buf, math.Float64bits(x))
			}
			for _, y := range fn.call(in) {
				buf = binary.LittleEndian.AppendUint64(buf, math.Float64bits(y))
			}
		}
		must(os.WriteFile(filepath.Join(dir, fn.name+".bin"), buf, 0o644))
	}
	fmt.Printf("math/: %d functions × %d cases\n", len(mathFns()), *mathN)
}
