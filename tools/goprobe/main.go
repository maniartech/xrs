// Command goprobe records what Go's runtime does, for xrs's unit tests.
//
// xlib relies on Go behaviour that Rust does differently: how floats are
// printed (fmt, strconv), how strings are parsed, how a float converts to
// an int, how fmt prints an `any`, the math package's last bits, and how
// byte strings and case mapping work (strings.go), math/cmplx with Go's
// complex division (cmplx.go), time.Date, AddDate, Sub and Parse
// (gotime.go), slices.Sort on floats (slicesort.go), and gonum's special
// functions and distributions (special.go). This
// program runs those operations in Go on many inputs and writes the
// answers to tests/data/go/, where src/go/*'s tests compare against them.
//
//	cd tools/goprobe && GOWORK=off go run . -out ../../tests/data/go
//
// The inputs come from a fixed seed, so the files only change when Go or
// xlib does. Run it on amd64 with the default GOAMD64=v1, as the vectors are
// (see PORT-PLAN.md §4.3).
//
// xutils/ is a verbatim copy of xlib's internal/utils (Go won't let another
// module import an internal package). The program refuses to run if the
// copy no longer matches the xlib checkout.
package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"log"
	"math"
	"math/rand/v2"
	"os"
	"path/filepath"
	"runtime"
	"strconv"
	"time"

	"github.com/maniartech/x/core"

	xutils "xrs/goprobe/xutils"
)

var rng = rand.New(rand.NewPCG(20261227, 1))

func main() {
	out := flag.String("out", "../../tests/data/go", "output directory")
	xlib := flag.String("x", "../../../x-fixes", "xlib checkout (to check xutils/ against)")
	flag.Parse()
	if runtime.GOARCH != "amd64" {
		log.Fatalf("run on amd64: the vectors and xrs follow Go's amd64 behaviour (this is %s)", runtime.GOARCH)
	}
	checkCopy(*xlib)
	must(os.MkdirAll(*out, 0o755))

	write(*out, "floats.jsonl", floats())
	write(*out, "ints.jsonl", ints())
	write(*out, "parse.jsonl", parses())
	write(*out, "values.jsonl", values())
	write(*out, "times.jsonl", times())
	write(*out, "sort.jsonl", sorts())
	writeMath(*out)
	// Last, so the shared random source gives the earlier files the same inputs.
	write(*out, "case.jsonl", cases())
	write(*out, "strings.jsonl", strs())
	writeCmplx(*out)                             // its own random source
	write(*out, "gotime.jsonl", gotimes())       // its own random source
	write(*out, "slicesort.jsonl", slicesorts()) // its own random source
	write(*out, "special.jsonl", specials())     // its own random source
}

// checkCopy fails if xutils/ differs from xlib's internal/utils.
func checkCopy(xlib string) {
	src := filepath.Join(xlib, "internal", "utils")
	files, err := filepath.Glob("xutils/*.go")
	must(err)
	for _, f := range files {
		a, err := os.ReadFile(f)
		must(err)
		b, err := os.ReadFile(filepath.Join(src, filepath.Base(f)))
		must(err)
		if !bytes.Equal(a, b) {
			log.Fatalf("%s differs from %s: copy it again", f, src)
		}
	}
}

type obj = map[string]any

func write(dir, name string, lines []obj) {
	var buf bytes.Buffer
	for _, l := range lines {
		b, err := json.Marshal(l)
		must(err)
		buf.Write(b)
		buf.WriteByte('\n')
	}
	must(os.WriteFile(filepath.Join(dir, name), buf.Bytes(), 0o644))
	fmt.Printf("%s: %d\n", name, len(lines))
}

func must(err error) {
	if err != nil {
		log.Fatal(err)
	}
}

func bits(f float64) string { return fmt.Sprintf("%016x", math.Float64bits(f)) }

// ----- floats: FormatFloat, %v, %g, %.Nf -----

// edgeFloats are the values every float table starts with.
func edgeFloats() []float64 {
	fs := []float64{
		0, math.Copysign(0, -1), 1, -1, 0.5, 2, 3, 10, 0.1, 0.2, 0.3, 1.5, 2.5, -2.5,
		1.005, 2.675, 1e-4, 1e-5, 9.999e-5, 123456, 999999, 1e6, 1234567, 1e20, 1e21, 1e22,
		1e-7, 1e15, 1e16, 9007199254740992, 9007199254740993, 1 << 62, 1 << 63,
		math.MaxFloat64, -math.MaxFloat64, math.SmallestNonzeroFloat64, 2.2250738585072014e-308,
		math.Pi, math.E, 1.0 / 3, 2.0 / 3, 100, 1e100, 1e-100, 5e-324, 0.000123456789,
		math.Inf(1), math.Inf(-1), math.NaN(),
	}
	for e := -30; e <= 30; e++ {
		p := math.Pow10(e)
		fs = append(fs, p, math.Nextafter(p, 0), math.Nextafter(p, math.Inf(1)), -p)
	}
	return fs
}

// randFloat mixes random bit patterns, wide magnitudes and short decimals.
func randFloat() float64 {
	switch rng.IntN(4) {
	case 0:
		return math.Float64frombits(rng.Uint64())
	case 1:
		return (rng.Float64()*2 - 1) * math.Pow(10, float64(rng.IntN(60)-30))
	case 2:
		return float64(rng.IntN(2000000)-1000000) / math.Pow(10, float64(rng.IntN(8)))
	default:
		return float64(rng.Int64N(1<<53) - 1<<52)
	}
}

func floats() []obj {
	var out []obj
	fs := edgeFloats()
	for range 1000 {
		fs = append(fs, randFloat())
	}
	// Exact ties between two shortest candidates (Go picks the even one, Rust
	// the larger): k/8, k/4 and k/2 for 15–17 digit k.
	for range 400 {
		k := float64(rng.Int64N(9e15) + 1e14)
		fs = append(fs, k/float64(int(2)<<rng.IntN(3)))
	}
	for _, f := range fs {
		fixed := []string{}
		for _, p := range []int{0, 1, 2, 3, 6, 10} {
			fixed = append(fixed, strconv.FormatFloat(f, 'f', p, 64))
		}
		out = append(out, obj{
			"bits":  bits(f),
			"g":     strconv.FormatFloat(f, 'g', -1, 64),
			"f":     strconv.FormatFloat(f, 'f', -1, 64),
			"v":     fmt.Sprintf("%v", f),
			"pct_g": fmt.Sprintf("%g", f),
			"fixed": fixed, // 'f' with precision 0, 1, 2, 3, 6, 10
		})
	}
	return out
}

// ----- ints: float64 → int conversion at run time -----

//go:noinline
func toInt(f float64) int { return int(f) }

func ints() []obj {
	fs := edgeFloats()
	fs = append(fs, 9.2233720368547748e18, 9.223372036854775e18, -9.223372036854775808e18,
		-9.2233720368547779e18, 1e19, -1e19, 2147483647.5, -2147483648.9, 0.9999999, -0.9999999)
	for range 2000 {
		fs = append(fs, randFloat())
	}
	var out []obj
	for _, f := range fs {
		out = append(out, obj{"bits": bits(f), "int": toInt(f)})
	}
	return out
}

// ----- parse: ParseFloat, ParseInt, Atoi -----

func parseStrings() []string {
	ss := []string{
		"", "0", "1", "-1", "+1", "12", " 12", "12 ", "1.5", "-1.5", ".5", "5.", ".", "+", "-",
		"1e3", "1E3", "1e+3", "1e-3", "1e", "e5", "1.e5", ".5e-3", "1e400", "-1e400", "4e-400",
		"1_000", "1__0", "_1", "1_", "0x10", "0X1F", "0x_1", "0x", "0b101", "0B11", "0o17", "017",
		"0x1p-2", "0x1.8p1", "0x1P+3", "0x.8p1", "0x1", "0x1.8", "inf", "Inf", "+Inf", "-inf",
		"infinity", "-Infinity", "INFINITY", "nan", "NaN", "+NaN", "-nan", "infi", "in",
		"9223372036854775807", "9223372036854775808", "-9223372036854775808",
		"-9223372036854775809", "18446744073709551616", "00012", "-0", "1,000", "１２", "12a",
		"abc", "ff", "FF", "7fffffffffffffff", "8000000000000000", "-8000000000000000", "101",
		"777", "2", "9", "z", "Z", "1.7976931348623157e308", "1.7976931348623159e308",
		"2.2250738585072011e-308", "5e-324", "2e-324", "0.000000000000000000000000001",
		"123456789012345678901234567890", "0.1", "3.14159", "  ", "\t1", "1\n",
	}
	const alphabet = "0123456789+-._eExXpPabcdfinINF o"
	for range 2000 {
		n := rng.IntN(9)
		b := make([]byte, n)
		for i := range b {
			b[i] = alphabet[rng.IntN(len(alphabet))]
		}
		ss = append(ss, string(b))
	}
	return ss
}

func numErr(err error) string {
	var ne *strconv.NumError
	if errors.As(err, &ne) {
		switch ne.Err {
		case strconv.ErrSyntax:
			return "syntax"
		case strconv.ErrRange:
			return "range"
		}
		return "other: " + ne.Err.Error()
	}
	return "other: " + err.Error()
}

func parses() []obj {
	var out []obj
	for _, s := range parseStrings() {
		l := obj{"s": s}
		f, err := strconv.ParseFloat(s, 64)
		l["float"] = obj{"bits": bits(f)}
		if err != nil {
			l["float"] = obj{"bits": bits(f), "err": numErr(err)}
		}
		for _, base := range []int{0, 2, 8, 10, 16} {
			i, err := strconv.ParseInt(s, base, 64)
			r := obj{"v": i}
			if err != nil {
				r["err"] = numErr(err)
			}
			l[fmt.Sprintf("int%d", base)] = r
		}
		a, err := strconv.Atoi(s)
		r := obj{"v": a}
		if err != nil {
			r["err"] = numErr(err)
		}
		l["atoi"] = r
		out = append(out, l)
	}
	return out
}

// ----- values: %v, %T and xlib's To* conversions of a Go any -----

// valueCases are Go `any` values in the tagged JSON form the vectors use
// (xlib-ffi/internal/wire): null, true, "text", {"num":"2.5"}, {"int":3},
// {"time":ms}, {"error":{"code","message"}}, [...], {"map":[[k,v]...]}.
var valueCases = []string{
	`null`, `true`, `false`, `""`, `"abc"`, `"12"`, `" 12"`, `"1e3"`, `"0x10"`, `"1_000"`,
	`"inf"`, `"NaN"`, `"-0"`, `"12.5"`, `"9223372036854775808"`, `"１２"`, `"1e400"`,
	`{"num":"0"}`, `{"num":"-0"}`, `{"num":"2.5"}`, `{"num":"-2.5"}`, `{"num":"1e21"}`,
	`{"num":"1e20"}`, `{"num":"123456789"}`, `{"num":"1e-7"}`, `{"num":"0.1"}`, `{"num":"NaN"}`,
	`{"num":"+Inf"}`, `{"num":"-Inf"}`, `{"num":"9.3e18"}`, `{"num":"-9.3e18"}`,
	`{"num":"3.99"}`, `{"num":"-3.99"}`,
	`{"int":0}`, `{"int":-7}`, `{"int":9223372036854775807}`, `{"int":-9223372036854775808}`,
	`{"time":0}`, `{"time":1704067200000}`, `{"time":1704067200500}`, `{"time":1704067200123}`,
	`{"time":-1}`, `{"time":-62135596800000}`, `{"time":-62135596800001}`, `{"time":253402300799999}`,
	`{"time":253402300800000}`, `{"time":951782400000}`,
	`{"error":{"code":"invalid-input","message":"invalid input"}}`,
	`{"error":{"code":"","message":"plain error"}}`,
	`{"error":{"code":"not-available","message":"#N/A"}}`,
	`[]`, `[{"num":"1"},{"num":"2.5"},"a",true,null]`, `[[{"int":1},{"int":2}],{"num":"3"}]`,
	`[{"time":0},{"error":{"code":"divide-by-zero","message":"cannot divide by 0"}}]`,
	`{"map":[]}`, `{"map":[["b",{"num":"2"}],["a","x"]]}`, `{"map":[["k",[{"num":"1"},null]]]}`,
	`{"map":[["z",{"map":[["y",true]]}]]}`,
}

func decodeValue(j any) any {
	switch v := j.(type) {
	case nil, bool, string:
		return v
	case []any:
		out := make([]any, len(v))
		for i, x := range v {
			out[i] = decodeValue(x)
		}
		return out
	case map[string]any:
		if n, ok := v["num"]; ok {
			f, err := strconv.ParseFloat(n.(string), 64)
			if err != nil {
				log.Fatal(err)
			}
			return f
		}
		if i, ok := v["int"]; ok {
			n, err := i.(json.Number).Int64()
			must(err)
			return int(n)
		}
		if t, ok := v["time"]; ok {
			n, err := t.(json.Number).Int64()
			must(err)
			return time.UnixMilli(n).UTC()
		}
		if e, ok := v["error"]; ok {
			e := e.(map[string]any)
			code, msg := e["code"].(string), e["message"].(string)
			if code == "" {
				return errors.New(msg)
			}
			return core.NewError(core.ErrorCode(code), msg)
		}
		if m, ok := v["map"]; ok {
			out := map[string]any{}
			for _, p := range m.([]any) {
				p := p.([]any)
				out[p[0].(string)] = decodeValue(p[1])
			}
			return out
		}
	}
	log.Fatalf("bad value %v", j)
	return nil
}

func errObj(err error) obj {
	var e *core.Error
	if errors.As(err, &e) {
		return obj{"code": string(e.Code), "message": e.Error()}
	}
	return obj{"code": "", "message": err.Error()}
}

func values() []obj {
	var out []obj
	for _, c := range valueCases {
		d := json.NewDecoder(bytes.NewReader([]byte(c)))
		d.UseNumber()
		var j any
		must(d.Decode(&j))
		v := decodeValue(j)
		l := obj{"in": json.RawMessage(c), "v": fmt.Sprintf("%v", v), "T": fmt.Sprintf("%T", v)}
		if f, err := xutils.ToFloat64(v); err != nil {
			l["to_float64"] = obj{"err": errObj(err)}
		} else {
			l["to_float64"] = obj{"bits": bits(f)}
		}
		if i, err := xutils.ToInt(v); err != nil {
			l["to_int"] = obj{"err": errObj(err)}
		} else {
			l["to_int"] = obj{"v": i}
		}
		l["to_string"] = xutils.ToString(v)
		out = append(out, l)
	}
	return out
}

// ----- times: time.Time's String() for Unix milliseconds -----

func times() []obj {
	ms := []int64{0, 1, -1, 999, -999, 1000, 1704067200000, 1704067200500, 951782400000,
		-62135596800000, -62135596800001, 253402300799999, 253402300800000, -2208988800000,
		1e14, -1e14, 1e15, -1e15}
	for range 1000 {
		ms = append(ms, rng.Int64N(2e15)-1e15)
	}
	for range 500 {
		ms = append(ms, rng.Int64N(4102444800000)) // 1970..2100
	}
	var out []obj
	for _, m := range ms {
		out = append(out, obj{"ms": m, "v": time.UnixMilli(m).UTC().String()})
	}
	return out
}

// ----- sort: xlib's utils.Sort (a bubble sort, so NaN placement is its own) -----

func sorts() []obj {
	pool := []float64{math.NaN(), math.Inf(1), math.Inf(-1), 0, math.Copysign(0, -1), 1, -1, 2.5, 2.5, 3}
	var out []obj
	for range 300 {
		n := rng.IntN(9)
		in := make([]float64, n)
		for i := range in {
			if rng.IntN(2) == 0 {
				in[i] = pool[rng.IntN(len(pool))]
			} else {
				in[i] = float64(rng.IntN(7) - 3)
			}
		}
		inBits := make([]string, n)
		for i, f := range in {
			inBits[i] = bits(f)
		}
		sorted := xutils.Sort(append([]float64(nil), in...))
		outBits := make([]string, n)
		for i, f := range sorted {
			outBits[i] = bits(f)
		}
		out = append(out, obj{"in": inBits, "out": outBits})
	}
	return out
}
