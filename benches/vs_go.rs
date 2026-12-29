//! xrs's side of the Go-vs-xrs benchmark: the same calls, with the same
//! inputs, as `tools/gobench`. `scripts/bench-vs-go.sh` runs both and prints
//! the table in `docs/perf/vs-go.md`.
//!
//! With `XRS_BENCH_ANSWERS=1` it prints each call's answer instead of
//! timing it, in the same form as Go's `TestAnswers`, so the script can
//! check that both sides compute the same thing before comparing times.

use std::hint::black_box as bb;
use std::time::Duration;

use criterion::Criterion;
use xrs::{Complex, Error, calc, datetime, engineering, finance, statistics, text};

/// A result printed as Go's `show` prints it: floats as their bits, dates
/// as Unix milliseconds.
trait Show {
    fn show(&self) -> String;
}

impl Show for f64 {
    fn show(&self) -> String {
        format!("{:016x}", self.to_bits())
    }
}

impl Show for i64 {
    fn show(&self) -> String {
        self.to_string()
    }
}

impl Show for String {
    fn show(&self) -> String {
        format!("{self:?}")
    }
}

impl Show for Complex {
    fn show(&self) -> String {
        format!("{},{}", self.re.show(), self.im.show())
    }
}

impl Show for Vec<Vec<f64>> {
    fn show(&self) -> String {
        let rows: Vec<String> = self
            .iter()
            .map(|r| r.iter().map(Show::show).collect::<Vec<_>>().join(","))
            .collect();
        format!("[{}]", rows.join(";"))
    }
}

impl<T: Show> Show for Result<T, Error> {
    fn show(&self) -> String {
        match self {
            Ok(v) => v.show(),
            Err(e) => format!("error: {e}"),
        }
    }
}

fn data(n: usize, mul: usize, m: usize) -> Vec<f64> {
    (0..n)
        .map(|i| ((i * mul) % m) as f64 / 10.0 + 1.0)
        .collect()
}

/// Times every call, or with `c` `None` prints every answer.
fn run(mut c: Option<&mut Criterion>) {
    let d1000 = data(1000, 7919, 1000);
    let e1000 = data(1000, 104729, 997);
    let d100 = data(100, 7919, 1000);
    let mat: Vec<Vec<f64>> = (0..10)
        .map(|i| {
            (0..10)
                .map(|j| 1.0 / (i + j + 1) as f64 + if i == j { 10.0 } else { 0.0 })
                .collect()
        })
        .collect();
    let m: Vec<&[f64]> = mat.iter().map(|r| r.as_slice()).collect();
    let (t2024, t_end, t_start) = (1706659200000i64, 1735603200000i64, 1704067200000i64);
    let (settle, mature, mature2) = (1203033600000i64, 1510704000000i64, 1479168000000i64);
    let hols = [
        1705276800000i64,
        1707955200000,
        1710460800000,
        1713139200000,
        1715731200000,
        1718409600000,
        1721001600000,
        1723680000000,
        1726358400000,
        1728950400000,
    ];
    let xvals = [-10000.0, 2750.0, 4250.0, 3250.0, 2750.0];
    let xdates = [
        1199145600000i64,
        1204329600000,
        1225324800000,
        1234656000000,
        1238544000000,
    ];
    let gcdv = [12.0, 18.0, 24.0, 36.0, 48.0];

    macro_rules! b {
        ($name:expr, $e:expr) => {
            match c.as_deref_mut() {
                Some(c) => {
                    c.bench_function($name, |b| b.iter(|| bb($e)));
                }
                None => println!("answer {} {}", $name, $e.show()),
            }
        };
    }
    b!("Calc_Abs", calc::abs(bb(-7.5)));
    b!("Calc_Round", calc::round(bb(7.6549), bb(3.0)));
    b!("Calc_Sqrt", calc::sqrt(bb(2.0)));
    b!("Calc_LN", calc::ln(bb(3.0)));
    b!("Calc_Fact", calc::fact(bb(20.0)));
    b!("Calc_Combin", calc::combin(bb(50.0), bb(7.0)));
    b!("Calc_Sum1000", calc::sum(bb(&d1000)));
    b!("Calc_GCD", calc::gcd(bb(&gcdv)));
    b!("Calc_Roman", calc::roman(bb(1994.0)));
    b!("Calc_MMult10", calc::m_mult(bb(&m), bb(&m)));
    b!("Calc_MInverse10", calc::m_inverse(bb(&m)));
    b!("Calc_MDeterm10", calc::m_determ(bb(&m)));

    b!("Text_Upper", text::upper(bb("Hello World")));
    b!("Text_Proper", text::proper(bb("the quick brown fox jumps")));
    b!(
        "Text_Substitute",
        text::substitute(bb("a-b-c-d-e-f"), bb("-"), bb("+"))
    );
    b!("Text_Trim", text::trim(bb("   lots   of   spaces   ")));
    b!(
        "Text_Concatenate",
        text::concatenate(bb(&["a", "bc", "def", "ghij"]))
    );
    b!("Text_Text", text::text(bb(1234.5678), bb("#,##0.00")));

    b!(
        "Datetime_Date",
        datetime::date(bb(2024.0), bb(1.0), bb(31.0))
    );
    b!("Datetime_EDate", datetime::e_date(bb(t2024), bb(13)));
    b!(
        "Datetime_YearFrac",
        datetime::year_frac(bb(t2024), bb(t_end), bb(1.0))
    );
    b!("Datetime_WeekNum", datetime::week_num(bb(t2024), bb(2.0)));
    b!(
        "Datetime_NetWorkDaysIntl",
        datetime::net_work_days_intl(bb(t_start), bb(t_end), bb("0000011"), bb(&hols))
    );

    b!("Engineering_Dec2Bin", engineering::dec2bin(bb(437.0)));
    b!("Engineering_Hex2Dec", engineering::hex2dec(bb("FF00AB")));
    b!(
        "Engineering_Convert",
        engineering::convert(bb(100.0), bb("mi"), bb("ft"))
    );
    b!(
        "Engineering_IMDiv",
        engineering::im_div(
            bb(Complex { re: 3.0, im: 4.0 }),
            bb(Complex { re: 1.0, im: -2.0 })
        )
    );
    b!("Engineering_BesselJ", engineering::bessel_j(bb(2.5), bb(1)));

    b!(
        "Finance_PMT",
        finance::pmt(bb(0.05 / 12.0), bb(360.0), bb(200000.0), bb(0.0), bb(0.0))
    );
    b!(
        "Finance_FV",
        finance::fv(bb(0.06 / 12.0), bb(120.0), bb(-100.0), bb(-500.0), bb(1.0))
    );
    b!("Finance_Npv100", finance::npv(bb(0.1), bb(&d100)));
    b!(
        "Finance_Rate",
        finance::rate(bb(48.0), bb(-200.0), bb(8000.0), bb(0.0), bb(0.0), bb(0.1))
    );
    b!(
        "Finance_Xirr",
        finance::xirr(bb(&xvals), bb(&xdates), bb(0.1))
    );
    b!(
        "Finance_Price",
        finance::price(
            bb(settle),
            bb(mature),
            bb(0.0575),
            bb(0.065),
            bb(100.0),
            bb(2.0),
            bb(0.0)
        )
    );
    b!(
        "Finance_Yield",
        finance::yield_(
            bb(settle),
            bb(mature2),
            bb(0.0575),
            bb(95.04287),
            bb(100.0),
            bb(2.0),
            bb(0.0)
        )
    );
    b!("Finance_Num2Word", finance::num2word(bb("1234567")));

    b!("Statistics_Average1000", statistics::average(bb(&d1000)));
    b!("Statistics_StdevP1000", statistics::stdev_p(bb(&d1000)));
    b!("Statistics_Median1000", statistics::median(bb(&d1000)));
    b!(
        "Statistics_PercentileInc1000",
        statistics::percentile_inc(bb(&d1000), bb(0.9))
    );
    b!(
        "Statistics_Large1000",
        statistics::large(bb(&d1000), bb(10.0))
    );
    b!("Statistics_ModeSngl1000", statistics::mode_sngl(bb(&e1000)));
    b!(
        "Statistics_Correl1000",
        statistics::correl(bb(&d1000), bb(&e1000))
    );
    b!(
        "Statistics_Forecast1000",
        statistics::forecast(bb(30.0), bb(&e1000), bb(&d1000))
    );
    b!(
        "Statistics_NormSDist",
        statistics::norm_s_dist(bb(1.5), bb(true))
    );
    b!("Statistics_NormSInv", statistics::norm_s_inv(bb(0.975)));
    b!(
        "Statistics_TDist",
        statistics::t_dist(bb(2.0), bb(10.0), bb(true))
    );
    b!(
        "Statistics_GammaInv",
        statistics::gamma_inv(bb(0.5), bb(3.0), bb(2.0))
    );
    b!(
        "Statistics_BinomDist",
        statistics::binom_dist(bb(6.0), bb(10.0), bb(0.5), bb(true))
    );
}

fn main() {
    if std::env::var_os("XRS_BENCH_ANSWERS").is_some() {
        run(None);
        return;
    }
    let mut c = Criterion::default()
        .warm_up_time(Duration::from_millis(300))
        .measurement_time(Duration::from_secs(1))
        .without_plots()
        .configure_from_args();
    run(Some(&mut c));
    c.final_summary();
}
