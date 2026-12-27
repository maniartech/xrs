module xrs/goprobe

go 1.23.0

require (
	github.com/maniartech/x v0.0.0
	github.com/shopspring/decimal v1.4.0
)

// The local checkout of xlib (PR #33 branch). Override with a go.work if yours
// is elsewhere.
replace github.com/maniartech/x => ../../../x-fixes
