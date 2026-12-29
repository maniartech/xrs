// Go's side of xrs's Go-vs-xrs benchmark (scripts/bench-vs-go.sh). It
// benchmarks the xlib that xrs is ported from: maniartech/x PR #33, checked
// out at ../x-fixes next to xrs.
module xrs-gobench

go 1.23.0

require github.com/maniartech/x v0.0.0

require (
	github.com/shopspring/decimal v1.4.0 // indirect
	gonum.org/v1/gonum v0.16.0 // indirect
)

replace github.com/maniartech/x => ../../../x-fixes
