package main

import (
	"math"
	"math/rand/v2"
	"time"
)

// ----- time: what xlib's datetime package relies on -----

// trng is separate from rng, so these tables don't move the other files' inputs.
var trng = rand.New(rand.NewPCG(20261227, 3))

var intEdges = []int64{0, 1, -1, 2, 12, 13, -12, 24, 59, 60, 1e9, -1e9, 1 << 31, 1 << 62, math.MaxInt64, math.MinInt64, math.MinInt64 + 1}

// anInt is small, calendar-sized, year-sized, any int64, or an edge.
func anInt() int64 {
	switch trng.IntN(6) {
	case 0:
		return trng.Int64N(101) - 50
	case 1:
		return trng.Int64N(2_000_001) - 1_000_000
	case 2:
		return trng.Int64N(600_000_001) - 300_000_000
	case 3:
		return int64(trng.Uint64())
	case 4:
		return intEdges[trng.IntN(len(intEdges))]
	default:
		return trng.Int64N(3000)
	}
}

// aMs is a time as the API passes it: mostly 1600–2400, sometimes anything.
func aMs() int64 {
	switch trng.IntN(4) {
	case 0:
		return int64(trng.Uint64())
	case 1:
		return intEdges[trng.IntN(len(intEdges))]
	default:
		return trng.Int64N(25_000_000_000_000) - 11_000_000_000_000
	}
}

func fields(t time.Time) []int64 {
	y, m, d := t.Date()
	h, mi, s := t.Clock()
	iy, iw := t.ISOWeek()
	return []int64{int64(y), int64(m), int64(d), int64(h), int64(mi), int64(s), int64(t.Nanosecond()),
		int64(t.Weekday()), int64(t.YearDay()), int64(iy), int64(iw), t.UnixMilli()}
}

func dateOf(in []int64) time.Time {
	return time.Date(int(in[0]), time.Month(in[1]), int(in[2]), int(in[3]), int(in[4]), int(in[5]), int(in[6]), time.UTC)
}

func aDateTuple() []int64 {
	in := make([]int64, 7)
	for i := range in {
		in[i] = anInt()
	}
	if trng.IntN(2) == 0 { // a sensible date most of the time
		in[0], in[1], in[2] = trng.Int64N(800)+1600, trng.Int64N(14), trng.Int64N(33)
		in[3], in[4], in[5], in[6] = trng.Int64N(25), trng.Int64N(61), trng.Int64N(61), trng.Int64N(2e9)-5e8
	}
	return in
}

// timeLayouts are TimeValue's, plus a few around them.
var timeLayouts = []string{"15:04:05", "15:04", "3:04:05 PM", "3:04 PM", "03:04:05 PM", "03:04 PM"}

var timeTexts = []string{
	"", "0", "12", "12:30", "12:30:45", "1:05", "01:05", "9:5", "23:59:59", "24:00", "24:00:00", "00:60",
	"12:30:60", "12:30:45.5", "12:30:45,123456789123", "12:30:45.", "12:30:45.x", "12:30.5", "1:05 PM",
	"01:05 PM", "12:00 AM", "12:00 PM", "12:00:01 AM", "11:59:59 PM", "13:00 PM", "0:30 AM", "1:05PM",
	"1:05  PM", "1:05 pm", "1:05 P", "1:05 PMX", "1:05 AM ", "123:45", "1:2:3", "07:08:09 AM", "7:08:09 am",
	" 7:08", "7:08 ", "١:٠٥", "12:30:45 PM", "3:04:05 PM", "15:04:05",
}

func gotimes() []obj {
	var out []obj
	for i := 0; i < 3000; i++ {
		in := aDateTuple()
		out = append(out, obj{"op": "date", "in": in, "out": fields(dateOf(in))})
	}
	for i := 0; i < 2000; i++ {
		ms := aMs()
		out = append(out, obj{"op": "ms", "in": []int64{ms}, "out": fields(time.UnixMilli(ms).UTC())})
	}
	for i := 0; i < 2000; i++ {
		in := []int64{aMs(), anInt(), anInt(), anInt()}
		if trng.IntN(2) == 0 {
			in[1], in[2], in[3] = trng.Int64N(21)-10, trng.Int64N(41)-20, trng.Int64N(801)-400
		}
		t := time.UnixMilli(in[0]).UTC().AddDate(int(in[1]), int(in[2]), int(in[3]))
		out = append(out, obj{"op": "adddate", "in": in, "out": fields(t)})
	}
	for i := 0; i < 2000; i++ {
		a, b := aDateTuple(), aDateTuple()
		ta, tb := dateOf(a), dateOf(b)
		d := ta.Sub(tb)
		out = append(out, obj{"op": "sub", "a": a, "b": b, "sub": int64(d), "before": ta.Before(tb)})
		dd := anInt()
		out = append(out, obj{"op": "add", "a": a, "d": dd, "out": fields(ta.Add(time.Duration(dd)))})
	}
	for _, layout := range timeLayouts {
		for _, text := range timeTexts {
			t, err := time.Parse(layout, text)
			c := obj{"op": "parse", "layout": layout, "text": text, "ok": err == nil}
			if err == nil {
				c["out"] = []int{t.Hour(), t.Minute(), t.Second()}
			}
			out = append(out, c)
		}
	}
	return out
}
