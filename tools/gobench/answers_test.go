package gobench

import (
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/maniartech/x/calc"
	"github.com/maniartech/x/datetime"
	"github.com/maniartech/x/engineering"
	"github.com/maniartech/x/finance"
	"github.com/maniartech/x/statistics"
	"github.com/maniartech/x/text"
)

// show prints results the way benches/vs_go.rs does: floats as their bits,
// times as Unix milliseconds, a nil error not at all.
func show(vs ...any) string {
	// A failed call shows only its error, as xrs's Result does.
	if n := len(vs); n > 0 {
		if err, ok := vs[n-1].(error); ok {
			return "error: " + err.Error()
		}
	}
	var parts []string
	bits := func(f float64) string { return fmt.Sprintf("%016x", math.Float64bits(f)) }
	for _, v := range vs {
		switch x := v.(type) {
		case nil:
		case error:
			parts = append(parts, "error: "+x.Error())
		case float64:
			parts = append(parts, bits(x))
		case string:
			parts = append(parts, strconv.Quote(x))
		case time.Time:
			parts = append(parts, strconv.FormatInt(x.UnixMilli(), 10))
		case complex128:
			parts = append(parts, bits(real(x))+","+bits(imag(x)))
		case [][]float64:
			var rows []string
			for _, r := range x {
				var cells []string
				for _, f := range r {
					cells = append(cells, bits(f))
				}
				rows = append(rows, strings.Join(cells, ","))
			}
			parts = append(parts, "["+strings.Join(rows, ";")+"]")
		default:
			parts = append(parts, fmt.Sprintf("unknown %T", x))
		}
	}
	return strings.Join(parts, " ")
}

// TestAnswers prints each benchmark's answer: `go test -run TestAnswers -v`.
func TestAnswers(t *testing.T) {
	p := func(name string) func(...any) {
		return func(vs ...any) { fmt.Println("answer", name, show(vs...)) }
	}
	gcdv := []float64{12, 18, 24, 36, 48}

	p("Calc_Abs")(calc.Abs(vM75))
	p("Calc_Round")(calc.Round(v7654, v3))
	p("Calc_Sqrt")(calc.Sqrt(v2))
	p("Calc_LN")(calc.LN(v3))
	p("Calc_Fact")(calc.Fact(v20))
	p("Calc_Combin")(calc.Combin(v50, v7))
	p("Calc_Sum1000")(calc.Sum(d1000))
	p("Calc_GCD")(calc.GCD(gcdv))
	p("Calc_Roman")(calc.Roman(1994))
	p("Calc_MMult10")(calc.MMult(mat, mat))
	p("Calc_MInverse10")(calc.MInverse(mat))
	p("Calc_MDeterm10")(calc.MDeterm(mat))

	p("Text_Upper")(text.Upper(vHW))
	p("Text_Proper")(text.Proper("the quick brown fox jumps"))
	p("Text_Substitute")(text.Substitute("a-b-c-d-e-f", "-", "+"))
	p("Text_Trim")(text.Trim("   lots   of   spaces   "))
	p("Text_Concatenate")(text.Concatenate("a", "bc", "def", "ghij"))
	p("Text_Text")(text.Text(1234.5678, "#,##0.00"))

	p("Datetime_Date")(datetime.Date(2024, 1, 31))
	p("Datetime_EDate")(datetime.EDate(t2024, 13))
	p("Datetime_YearFrac")(datetime.YearFrac(t2024, tEnd, 1))
	p("Datetime_WeekNum")(datetime.WeekNum(t2024, 2))
	p("Datetime_NetWorkDaysIntl")(datetime.NetWorkDaysIntl(tStart, tEnd, "0000011", hols))

	p("Engineering_Dec2Bin")(engineering.Dec2Bin(v437))
	p("Engineering_Hex2Dec")(engineering.Hex2Dec(vHex))
	p("Engineering_Convert")(engineering.Convert(100, "mi", "ft"))
	p("Engineering_IMDiv")(engineering.IMDiv(vC1, vC2))
	p("Engineering_BesselJ")(engineering.BesselJ(2.5, 1))

	p("Finance_PMT")(finance.PMT(vRate, v360, v200k, v0, v0))
	p("Finance_FV")(finance.FV(0.06/12, 120, -100, -500, 1))
	p("Finance_Npv100")(finance.Npv(0.1, d100))
	p("Finance_Rate")(finance.Rate(48, -200, 8000, 0, 0, 0.1))
	p("Finance_Xirr")(finance.Xirr(xvals, xdates, 0.1))
	p("Finance_Price")(finance.Price(settle, mature, 0.0575, 0.065, 100, 2, 0))
	p("Finance_Yield")(finance.Yield(settle, mature2, 0.0575, 95.04287, 100, 2, 0))
	p("Finance_Num2Word")(finance.Num2Word("1234567"))

	p("Statistics_Average1000")(statistics.Average(d1000))
	p("Statistics_StdevP1000")(statistics.StdevP(d1000))
	p("Statistics_Median1000")(statistics.Median(cp(d1000)))
	p("Statistics_PercentileInc1000")(statistics.PercentileInc(cp(d1000), 0.9))
	p("Statistics_Large1000")(statistics.Large(cp(d1000), 10))
	p("Statistics_ModeSngl1000")(statistics.ModeSngl(e1000))
	p("Statistics_Correl1000")(statistics.Correl(d1000, e1000))
	p("Statistics_Forecast1000")(statistics.Forecast(30, e1000, d1000))
	p("Statistics_NormSDist")(statistics.NormSDist(v15, vTrue))
	p("Statistics_NormSInv")(statistics.NormSInv(0.975))
	p("Statistics_TDist")(statistics.TDist(2.0, 10, true))
	p("Statistics_GammaInv")(statistics.GammaInv(0.5, 3, 2))
	p("Statistics_BinomDist")(statistics.BinomDist(v6, v10, v05, vTrue))
}
