// Package gobench times xlib's functions with the inputs that
// benches/vs_go.rs gives xrs. See scripts/bench-vs-go.sh.
package gobench

import "time"

// Inputs: identical to the Rust side.
func data(n, mul, mod int) []float64 {
	v := make([]float64, n)
	for i := range v {
		v[i] = float64((i*mul)%mod)/10 + 1
	}
	return v
}

var (
	d1000 = data(1000, 7919, 1000)
	e1000 = data(1000, 104729, 997)
	d100  = data(100, 7919, 1000)
	mat   = func() [][]float64 {
		m := make([][]float64, 10)
		for i := range m {
			m[i] = make([]float64, 10)
			for j := range m[i] {
				m[i][j] = 1 / float64(i+j+1)
				if i == j {
					m[i][j] += 10
				}
			}
		}
		return m
	}()
	t2024   = time.Date(2024, 1, 31, 0, 0, 0, 0, time.UTC)
	tEnd    = time.Date(2024, 12, 31, 0, 0, 0, 0, time.UTC)
	tStart  = time.Date(2024, 1, 1, 0, 0, 0, 0, time.UTC)
	settle  = time.Date(2008, 2, 15, 0, 0, 0, 0, time.UTC)
	mature  = time.Date(2017, 11, 15, 0, 0, 0, 0, time.UTC)
	mature2 = time.Date(2016, 11, 15, 0, 0, 0, 0, time.UTC)
	hols    = func() []time.Time {
		h := make([]time.Time, 10)
		for i := range h {
			h[i] = time.Date(2024, time.Month(i+1), 15, 0, 0, 0, 0, time.UTC)
		}
		return h
	}()
	xvals  = []float64{-10000, 2750, 4250, 3250, 2750}
	xdates = []time.Time{
		time.Date(2008, 1, 1, 0, 0, 0, 0, time.UTC),
		time.Date(2008, 3, 1, 0, 0, 0, 0, time.UTC),
		time.Date(2008, 10, 30, 0, 0, 0, 0, time.UTC),
		time.Date(2009, 2, 15, 0, 0, 0, 0, time.UTC),
		time.Date(2009, 4, 1, 0, 0, 0, 0, time.UTC),
	}
)

var sinkF float64
var sinkS string
var sinkA any

// cp: these Go functions sort their argument in place, so each iteration gets
// a fresh copy (xrs takes &[f64] and copies inside).
func cp(v []float64) []float64 { return append([]float64(nil), v...) }

// The tiny scalar calls read package variables, so the compiler can't fold
// them at compile time (that took Go's Sqrt from 2.0 ns to 0.7 ns).
var (
	vM75, v7654, v3, v2, v20, v50, v7, v437, v15, v6, v10, v05 = -7.5, 7.6549, 3.0, 2.0, 20.0, 50.0, 7.0, 437.0, 1.5, 6.0, 10.0, 0.5
	vRate, v360, v200k, v0, vHex, vHW                          = 0.05 / 12, 360.0, 200000.0, 0.0, "FF00AB", "Hello World"
	vC1, vC2                                                   = complex(3, 4), complex(1, -2)
	vTrue                                                      = true
)
