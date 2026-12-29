package gobench

import (
	"testing"

	"github.com/maniartech/x/calc"
	"github.com/maniartech/x/datetime"
	"github.com/maniartech/x/engineering"
	"github.com/maniartech/x/finance"
	"github.com/maniartech/x/statistics"
	"github.com/maniartech/x/text"
)

// Names match benches/vs_go.rs. Each answer is also printed by
// TestAnswers, which the script compares with xrs's before timing.

func BenchmarkCalc_Sum1000(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF = calc.Sum(d1000)
	}
}
func BenchmarkCalc_GCD(b *testing.B) {
	v := []float64{12, 18, 24, 36, 48}
	for i := 0; i < b.N; i++ {
		sinkF = calc.GCD(v)
	}
}
func BenchmarkCalc_Roman(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkS, _ = calc.Roman(1994)
	}
}
func BenchmarkCalc_MMult10(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkA, _ = calc.MMult(mat, mat)
	}
}
func BenchmarkCalc_MInverse10(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkA, _ = calc.MInverse(mat)
	}
}
func BenchmarkCalc_MDeterm10(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = calc.MDeterm(mat)
	}
}

func BenchmarkText_Proper(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkS = text.Proper("the quick brown fox jumps")
	}
}
func BenchmarkText_Substitute(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkS = text.Substitute("a-b-c-d-e-f", "-", "+")
	}
}
func BenchmarkText_Trim(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkS = text.Trim("   lots   of   spaces   ")
	}
}
func BenchmarkText_Concatenate(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkS = text.Concatenate("a", "bc", "def", "ghij")
	}
}
func BenchmarkText_Text(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkS, _ = text.Text(1234.5678, "#,##0.00")
	}
}

func BenchmarkDatetime_Date(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkA = datetime.Date(2024, 1, 31)
	}
}
func BenchmarkDatetime_EDate(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkA = datetime.EDate(t2024, 13)
	}
}
func BenchmarkDatetime_YearFrac(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = datetime.YearFrac(t2024, tEnd, 1)
	}
}
func BenchmarkDatetime_WeekNum(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF = datetime.WeekNum(t2024, 2)
	}
}
func BenchmarkDatetime_NetWorkDaysIntl(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = datetime.NetWorkDaysIntl(tStart, tEnd, "0000011", hols)
	}
}

func BenchmarkEngineering_Convert(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = engineering.Convert(100, "mi", "ft")
	}
}
func BenchmarkEngineering_BesselJ(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF = engineering.BesselJ(2.5, 1)
	}
}

func BenchmarkFinance_FV(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = finance.FV(0.06/12, 120, -100, -500, 1)
	}
}
func BenchmarkFinance_Npv100(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF = finance.Npv(0.1, d100)
	}
}
func BenchmarkFinance_Rate(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = finance.Rate(48, -200, 8000, 0, 0, 0.1)
	}
}
func BenchmarkFinance_Xirr(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = finance.Xirr(xvals, xdates, 0.1)
	}
}
func BenchmarkFinance_Price(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = finance.Price(settle, mature, 0.0575, 0.065, 100, 2, 0)
	}
}
func BenchmarkFinance_Yield(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = finance.Yield(settle, mature2, 0.0575, 95.04287, 100, 2, 0)
	}
}
func BenchmarkFinance_Num2Word(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkS, _ = finance.Num2Word("1234567")
	}
}

func BenchmarkStatistics_Average1000(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF = statistics.Average(d1000)
	}
}
func BenchmarkStatistics_StdevP1000(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF = statistics.StdevP(d1000)
	}
}
func BenchmarkStatistics_Median1000(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = statistics.Median(cp(d1000))
	}
}
func BenchmarkStatistics_PercentileInc1000(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = statistics.PercentileInc(cp(d1000), 0.9)
	}
}
func BenchmarkStatistics_Large1000(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = statistics.Large(cp(d1000), 10)
	}
}
func BenchmarkStatistics_ModeSngl1000(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = statistics.ModeSngl(e1000)
	}
}
func BenchmarkStatistics_Correl1000(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = statistics.Correl(d1000, e1000)
	}
}
func BenchmarkStatistics_Forecast1000(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = statistics.Forecast(30, e1000, d1000)
	}
}
func BenchmarkStatistics_NormSInv(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = statistics.NormSInv(0.975)
	}
}
func BenchmarkStatistics_TDist(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = statistics.TDist(2.0, 10, true)
	}
}
func BenchmarkStatistics_GammaInv(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = statistics.GammaInv(0.5, 3, 2)
	}
}

// The tiny scalar calls, on package variables.

func BenchmarkCalc_Abs(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF = calc.Abs(vM75)
	}
}
func BenchmarkCalc_Round(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF = calc.Round(v7654, v3)
	}
}
func BenchmarkCalc_Sqrt(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = calc.Sqrt(v2)
	}
}
func BenchmarkCalc_LN(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF = calc.LN(v3)
	}
}
func BenchmarkCalc_Fact(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = calc.Fact(v20)
	}
}
func BenchmarkCalc_Combin(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = calc.Combin(v50, v7)
	}
}
func BenchmarkText_Upper(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkS = text.Upper(vHW)
	}
}
func BenchmarkEngineering_Dec2Bin(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkS = engineering.Dec2Bin(v437)
	}
}
func BenchmarkEngineering_Hex2Dec(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF = engineering.Hex2Dec(vHex)
	}
}
func BenchmarkEngineering_IMDiv(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkA, _ = engineering.IMDiv(vC1, vC2)
	}
}
func BenchmarkFinance_PMT(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = finance.PMT(vRate, v360, v200k, v0, v0)
	}
}
func BenchmarkStatistics_NormSDist(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF = statistics.NormSDist(v15, vTrue)
	}
}
func BenchmarkStatistics_BinomDist(b *testing.B) {
	for i := 0; i < b.N; i++ {
		sinkF, _ = statistics.BinomDist(v6, v10, v05, vTrue)
	}
}
