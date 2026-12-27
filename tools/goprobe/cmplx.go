package main

import (
	"encoding/binary"
	"fmt"
	"math"
	"math/cmplx"
	"math/rand/v2"
	"os"
	"path/filepath"
)

// ----- math/cmplx and Go's complex arithmetic: what engineering uses -----

// cmplxEdges are combined with each other for every complex function.
var cmplxEdges = []float64{
	0, math.Copysign(0, -1), 1, -1, 0.5, 2, -3, math.Pi / 2, -math.Pi, math.Pi,
	1e-10, 1e-300, 20, 400, 711, 1e10, 1 << 30, 1e300, math.Inf(1), math.Inf(-1), math.NaN(),
}

// crng is separate from rng, so these tables don't move the other files' inputs.
var crng = rand.New(rand.NewPCG(20261227, 2))

// cpart is one random part of a complex number: small, big, tiny, or a
// multiple of π/2 (where Tan and Cot switch to their series).
func cpart() float64 {
	sign := 1.0
	if crng.IntN(2) == 0 {
		sign = -1
	}
	switch crng.IntN(6) {
	case 0, 1:
		return sign * crng.Float64() * 10
	case 2:
		return sign * math.Pow(10, crng.Float64()*600-300)
	case 3:
		return sign * math.Pow(2, 30+crng.Float64()*900) // reducePi's big-number path
	case 4:
		return float64(crng.IntN(41)-20)*math.Pi/2 + sign*math.Pow(10, -crng.Float64()*16)
	default:
		return sign * crng.Float64() * 1e-3
	}
}

func c1(f func(complex128) complex128) func([]float64) []float64 {
	return func(a []float64) []float64 {
		z := f(complex(a[0], a[1]))
		return []float64{real(z), imag(z)}
	}
}

func c2(f func(x, y complex128) complex128) func([]float64) []float64 {
	return func(a []float64) []float64 {
		z := f(complex(a[0], a[1]), complex(a[2], a[3]))
		return []float64{real(z), imag(z)}
	}
}

func writeCmplx(dir string) {
	dir = filepath.Join(dir, "math")
	fns := []struct {
		name string
		nin  int
		call func([]float64) []float64
	}{
		{"csin", 2, c1(cmplx.Sin)},
		{"ccos", 2, c1(cmplx.Cos)},
		{"csinh", 2, c1(cmplx.Sinh)},
		{"ccosh", 2, c1(cmplx.Cosh)},
		{"ctan", 2, c1(cmplx.Tan)},
		{"ccot", 2, c1(cmplx.Cot)},
		{"clog", 2, c1(cmplx.Log)},
		{"clog10", 2, c1(cmplx.Log10)},
		{"cdiv", 4, c2(func(x, y complex128) complex128 { return x / y })},
		{"cmul", 4, c2(func(x, y complex128) complex128 { return x * y })},
	}
	for _, fn := range fns {
		var inputs [][]float64
		if fn.nin == 2 {
			for _, re := range cmplxEdges {
				for _, im := range cmplxEdges {
					inputs = append(inputs, []float64{re, im})
				}
			}
		} else {
			e := cmplxEdges[:8]
			e = append(e[:8:8], math.Inf(1), math.NaN())
			for _, a := range e {
				for _, b := range e {
					for _, c := range e {
						for _, d := range e {
							inputs = append(inputs, []float64{a, b, c, d})
						}
					}
				}
			}
		}
		for n := len(inputs) + *mathN; len(inputs) < n; {
			in := make([]float64, fn.nin)
			for i := range in {
				in[i] = cpart()
			}
			inputs = append(inputs, in)
		}
		buf := make([]byte, 0, len(inputs)*8*(fn.nin+2))
		for _, in := range inputs {
			for _, x := range append(in, fn.call(in)...) {
				buf = binary.LittleEndian.AppendUint64(buf, math.Float64bits(x))
			}
		}
		must(os.WriteFile(filepath.Join(dir, fn.name+".bin"), buf, 0o644))
	}
	fmt.Printf("math/: %d complex functions\n", len(fns))
}
