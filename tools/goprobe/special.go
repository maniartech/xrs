package main

import (
	"fmt"
	"math"
	"math/rand/v2"

	"gonum.org/v1/gonum/mathext"
	"gonum.org/v1/gonum/stat/distuv"
)

// ----- gonum v0.16.0 mathext and distuv: the special functions behind
// xlib's distributions (src/special) -----

var sprng = rand.New(rand.NewPCG(20261227, 5))

// shape draws a distribution parameter: mostly positive, from tiny to large,
// with the occasional edge value.
func shape() float64 {
	switch sprng.IntN(10) {
	case 0:
		return []float64{0, -1, 0.5, 1, 2, math.NaN(), math.Inf(1), 1e-300, 170, 171.7, 1e6}[sprng.IntN(11)]
	case 1, 2:
		return float64(1 + sprng.IntN(40)) // whole numbers, as degrees of freedom
	case 3:
		return float64(1+sprng.IntN(40)) + 0.5
	default:
		return math.Exp(sprng.Float64()*16 - 6) // e^-6 .. e^10
	}
}

// shapeNotNaN is shape without NaN: gonum's IgamI never returns for a NaN
// shape (x becomes NaN, and its search for an upper bound loops forever), so
// the inverse gamma functions can't be asked.
func shapeNotNaN() float64 {
	for {
		if a := shape(); !math.IsNaN(a) {
			return a
		}
	}
}

// unit draws a probability or a point in [0, 1], with edge values.
func unit() float64 {
	switch sprng.IntN(12) {
	case 0:
		return []float64{0, 1, 0.5, 0.25, 0.75, -0.1, 1.1, math.NaN(), 5e-324, 1 - 1.0/(1<<53), 1e-20, 0.95}[sprng.IntN(12)]
	case 1:
		return math.Pow(10, -sprng.Float64()*30) // near 0
	case 2:
		return 1 - math.Pow(10, -sprng.Float64()*15) // near 1
	default:
		return sprng.Float64()
	}
}

// unitNotNaN is unit without NaN, for IgamI, which never returns for a NaN
// probability either.
func unitNotNaN() float64 {
	for {
		if p := unit(); !math.IsNaN(p) {
			return p
		}
	}
}

// positive draws an x for a CDF on [0, ∞).
func positive() float64 {
	switch sprng.IntN(10) {
	case 0:
		return []float64{0, -1, math.NaN(), math.Inf(1), 1e-300, 1e300}[sprng.IntN(6)]
	default:
		return math.Exp(sprng.Float64()*20 - 8)
	}
}

// anyReal draws an x for a CDF on the whole line.
func anyReal() float64 {
	if sprng.IntN(10) == 0 {
		return []float64{0, math.Copysign(0, -1), math.NaN(), math.Inf(1), math.Inf(-1)}[sprng.IntN(5)]
	}
	x := math.Exp(sprng.Float64()*14 - 7)
	if sprng.IntN(2) == 0 {
		x = -x
	}
	return x
}

// call runs f, returning its result's bits or its panic message.
func call(f func() float64) (out obj) {
	defer func() {
		if r := recover(); r != nil {
			out = obj{"panic": fmt.Sprint(r)}
		}
	}()
	return obj{"out": bits(f())}
}

func specials() []obj {
	type gen struct {
		name string
		args func() []float64
		f    func(a []float64) float64
	}
	gens := []gen{
		{"RegIncBeta", func() []float64 { return []float64{shape(), shape(), unit()} },
			func(a []float64) float64 { return mathext.RegIncBeta(a[0], a[1], a[2]) }},
		{"InvRegIncBeta", func() []float64 { return []float64{shape(), shape(), unit()} },
			func(a []float64) float64 { return mathext.InvRegIncBeta(a[0], a[1], a[2]) }},
		{"GammaIncReg", func() []float64 { return []float64{shape(), positive()} },
			func(a []float64) float64 { return mathext.GammaIncReg(a[0], a[1]) }},
		{"GammaIncRegComp", func() []float64 { return []float64{shape(), positive()} },
			func(a []float64) float64 { return mathext.GammaIncRegComp(a[0], a[1]) }},
		{"GammaIncRegInv", func() []float64 { return []float64{shapeNotNaN(), unit()} },
			func(a []float64) float64 { return mathext.GammaIncRegInv(a[0], a[1]) }},
		{"GammaIncRegCompInv", func() []float64 { return []float64{shapeNotNaN(), unitNotNaN()} },
			func(a []float64) float64 { return mathext.GammaIncRegCompInv(a[0], a[1]) }},
		{"Lbeta", func() []float64 { return []float64{shape(), shape()} },
			func(a []float64) float64 { return mathext.Lbeta(a[0], a[1]) }},
		{"FProb", func() []float64 { return []float64{shape(), shape(), positive()} },
			func(a []float64) float64 { return distuv.F{D1: a[0], D2: a[1]}.Prob(a[2]) }},
		{"StudentsTCDF", func() []float64 { return []float64{shape(), anyReal()} },
			func(a []float64) float64 { return distuv.StudentsT{Nu: a[0], Mu: 0, Sigma: 1}.CDF(a[1]) }},
		{"StudentsTQuantile", func() []float64 { return []float64{shape(), unit()} },
			func(a []float64) float64 { return distuv.StudentsT{Nu: a[0], Mu: 0, Sigma: 1}.Quantile(a[1]) }},
	}
	var out []obj
	for _, g := range gens {
		for i := 0; i < 1500; i++ {
			a := g.args()
			argBits := make([]string, len(a))
			for j, x := range a {
				argBits[j] = bits(x)
			}
			o := call(func() float64 { return g.f(a) })
			o["fn"] = g.name
			o["args"] = argBits
			out = append(out, o)
		}
	}
	return out
}
