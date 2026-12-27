package main

import (
	"math"
	"math/rand/v2"
	"slices"
)

// ----- slices.Sort on float64: unstable, so the order of -0 and 0 (and of
// NaNs) depends on its swaps -----

var srng = rand.New(rand.NewPCG(20261227, 4))

func slicesorts() []obj {
	pool := []float64{0, math.Copysign(0, -1), math.NaN(), 1, -1, 2, math.Inf(1), math.Inf(-1)}
	var out []obj
	for c := 0; c < 600; c++ {
		n := srng.IntN(13)
		if c >= 200 {
			n = 13 + srng.IntN(300)
		}
		in := make([]float64, n)
		mode := srng.IntN(4)
		for i := range in {
			switch {
			case mode == 1: // ascending with zeros mixed in
				in[i] = float64(i / 3)
				if i%3 == 0 {
					in[i] = math.Copysign(0, -1)
				}
			case mode == 2: // descending
				in[i] = float64(n - i/2)
			default:
				in[i] = pool[srng.IntN(len(pool))]
				if srng.IntN(3) == 0 {
					in[i] = float64(srng.IntN(20))
				}
			}
			if srng.IntN(10) == 0 {
				in[i] = math.Copysign(0, float64(srng.IntN(2))-0.5)
			}
		}
		inBits := make([]string, n)
		for i, f := range in {
			inBits[i] = bits(f)
		}
		slices.Sort(in)
		outBits := make([]string, n)
		for i, f := range in {
			outBits[i] = bits(f)
		}
		out = append(out, obj{"in": inBits, "out": outBits})
	}
	return out
}
