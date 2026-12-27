//! Go `engineering/convert.go` and `convertion_constants.go`.
//!
//! The `convert_*` functions look units up without checking them, as in
//! Go, where a missing map key reads as 0: `convert_mass(1, "x", "g")` is
//! `(1/1) * (1*0)`, and an unknown `to_unit` gives `1/0`. xlib's table
//! maps `m3` to the cubic light-year factor; that is kept too.

// The factors are kept digit for digit as xlib writes them.
#![allow(clippy::excessive_precision, clippy::unreadable_literal)]

use crate::{Error, Result};

/// Go `engineering.Convert`.
///
/// Go signature: `func Convert(number float64, fromUnit, toUnit string) (float64, error)`
///
/// Both units must be in the same category; `invalid-input` otherwise.
pub fn convert(number: f64, from_unit: &str, to_unit: &str) -> Result<f64> {
    let tables: [(Factors, Converter); 9] = [
        (TO_GRAM, convert_mass),
        (TO_METER, convert_distance),
        (TO_SEC, convert_time),
        (TO_MPS, convert_speed),
        (TO_NEWTON, convert_force),
        (TO_PASCAL, convert_pressure),
        (TO_JOULE, convert_energy),
        (TO_LITER, convert_volume),
        (TO_BIT, convert_information),
    ];
    let has = |t: Factors, u: &str| t.iter().any(|(k, _)| *k == u);
    // Go checks temperature after energy and before volume; the categories
    // share no unit, so the order doesn't change the answer.
    if TEMPERATURE.contains(&from_unit) && TEMPERATURE.contains(&to_unit) {
        return convert_temperature(number, from_unit, to_unit);
    }
    for (table, convert) in tables {
        if has(table, from_unit) && has(table, to_unit) {
            return convert(number, from_unit, to_unit);
        }
    }
    Err(Error::invalid_input())
}

/// Go `engineering.ConvertDistance`.
///
/// Go signature: `func ConvertDistance(number float64, fromUnit, toUnit string) float64`
pub fn convert_distance(number: f64, from_unit: &str, to_unit: &str) -> Result<f64> {
    Ok(by_factor(TO_METER, number, from_unit, to_unit))
}

/// Go `engineering.ConvertEnergy`.
///
/// Go signature: `func ConvertEnergy(number float64, fromUnit, toUnit string) float64`
pub fn convert_energy(number: f64, from_unit: &str, to_unit: &str) -> Result<f64> {
    Ok(by_factor(TO_JOULE, number, from_unit, to_unit))
}

/// Go `engineering.ConvertForce`.
///
/// Go signature: `func ConvertForce(number float64, fromUnit, toUnit string) float64`
///
/// The number itself when the units are equal, even unknown ones.
pub fn convert_force(number: f64, from_unit: &str, to_unit: &str) -> Result<f64> {
    if from_unit == to_unit {
        return Ok(number);
    }
    Ok(by_factor(TO_NEWTON, number, from_unit, to_unit))
}

/// Go `engineering.ConvertInformation`.
///
/// Go signature: `func ConvertInformation(number float64, fromUnit, toUnit string) float64`
pub fn convert_information(number: f64, from_unit: &str, to_unit: &str) -> Result<f64> {
    Ok(by_factor(TO_BIT, number, from_unit, to_unit))
}

/// Go `engineering.ConvertMass`.
///
/// Go signature: `func ConvertMass(number float64, fromUnit, toUnit string) float64`
pub fn convert_mass(number: f64, from_unit: &str, to_unit: &str) -> Result<f64> {
    Ok(by_factor(TO_GRAM, number, from_unit, to_unit))
}

/// Go `engineering.ConvertPressure`.
///
/// Go signature: `func ConvertPressure(number float64, fromUnit, toUnit string) float64`
///
/// The number itself when the units are equal, even unknown ones.
pub fn convert_pressure(number: f64, from_unit: &str, to_unit: &str) -> Result<f64> {
    if from_unit == to_unit {
        return Ok(number);
    }
    Ok(by_factor(TO_PASCAL, number, from_unit, to_unit))
}

/// Go `engineering.ConvertSpeed`.
///
/// Go signature: `func ConvertSpeed(number float64, fromUnit, toUnit string) float64`
pub fn convert_speed(number: f64, from_unit: &str, to_unit: &str) -> Result<f64> {
    Ok(by_factor(TO_MPS, number, from_unit, to_unit))
}

/// Go `engineering.ConvertTemperature`.
///
/// Go signature: `func ConvertTemperature(number float64, fromUnit, toUnit string) float64`
///
/// `C`, `F`, `K`, `Rank` and `Reau`. An unknown `from_unit` reads as 0 °C,
/// and an unknown `to_unit` converts to Réaumur.
pub fn convert_temperature(number: f64, from_unit: &str, to_unit: &str) -> Result<f64> {
    if from_unit == to_unit {
        return Ok(number);
    }
    let celsius = match from_unit {
        "C" => number,
        "F" => (number - 32.0) * 5.0 / 9.0,
        "K" => number - 273.15,
        "Rank" => (number - 491.67) * 5.0 / 9.0,
        "Reau" => number * 5.0 / 4.0,
        _ => 0.0,
    };
    Ok(match to_unit {
        "C" => celsius,
        "F" => (celsius * 9.0 / 5.0) + 32.0,
        "K" => celsius + 273.15,
        "Rank" => (celsius + 273.15) * 9.0 / 5.0,
        _ => celsius * 4.0 / 5.0,
    })
}

/// Go `engineering.ConvertTime`.
///
/// Go signature: `func ConvertTime(number float64, fromUnit, toUnit string) float64`
pub fn convert_time(number: f64, from_unit: &str, to_unit: &str) -> Result<f64> {
    Ok(by_factor(TO_SEC, number, from_unit, to_unit))
}

/// Go `engineering.ConvertVolume`.
///
/// Go signature: `func ConvertVolume(number float64, fromUnit, toUnit string) float64`
pub fn convert_volume(number: f64, from_unit: &str, to_unit: &str) -> Result<f64> {
    Ok(by_factor(TO_LITER, number, from_unit, to_unit))
}

/// A unit table: each unit's factor to the category's base unit.
type Factors = &'static [(&'static str, f64)];
type Converter = fn(f64, &str, &str) -> Result<f64>;

/// `(1 / to) * (number * from)`, a missing unit's factor being 0.
fn by_factor(table: Factors, number: f64, from_unit: &str, to_unit: &str) -> f64 {
    let factor = |u: &str| table.iter().find(|(k, _)| *k == u).map_or(0.0, |(_, f)| *f);
    (1.0 / factor(to_unit)) * (number * factor(from_unit))
}

const TEMPERATURE: [&str; 5] = ["C", "F", "K", "Rank", "Reau"];

const TO_GRAM: &[(&str, f64)] = &[
    ("g", 1.0),
    ("sg", 14593.90294),
    ("lbm", 453.59237),
    ("u", 1.660540199e-24),
    ("ozm", 28.34952313),
    ("gr", 0.06479891),
    ("cwt", 45359.237),
    ("uk_cwt", 50802.34544),
    ("stone", 6350.29318),
    ("ton", 907184.74),
    ("uk_ton", 1016046.909),
];

const TO_METER: &[(&str, f64)] = &[
    ("m", 1.0),
    ("mi", 1609.344),
    ("nmi", 1852.0),
    ("in", 0.0254),
    ("ft", 0.3048),
    ("yd", 0.9144),
    ("ell", 1.143),
    ("ly", 9460730472580800.0),
    ("parsec", 3.08567758e+16),
    ("Picapt", 0.0003527777778),
    ("pica", 0.004233333333),
    ("survey_mi", 1609.347219),
];

const TO_SEC: &[(&str, f64)] = &[
    ("s", 1.0),
    ("min", 60.0),
    ("hr", 3600.0),
    ("day", 86400.0),
    ("yr", 31557600.0),
];

const TO_MPS: &[(&str, f64)] = &[
    ("m/s", 1.0),
    ("mph", 0.44704),
    ("m/h", 0.0002777777778),
    ("kn", 0.5144444444),
    ("admkn", 0.5147733333),
];

const TO_NEWTON: &[(&str, f64)] = &[
    ("N", 1.0),
    ("dyn", 100000.0),
    ("lbf", 0.2248089431),
    ("pond", 101.9716213),
];

const TO_PASCAL: &[(&str, f64)] = &[
    ("p", 1.0),
    ("atm", 101325.0),
    ("mmHg", 133.322),
    ("psi", 6894.757293),
    ("Torr", 133.3223684),
];

const TO_JOULE: &[(&str, f64)] = &[
    ("J", 1.0),
    ("e", 0.0000001),
    ("c", 4.184),
    ("cal", 4.1868),
    ("eV", 1.602176634e-19),
    ("hh", 2684519.538),
    ("wh", 3600.0),
    ("flb", 1.355817948),
    ("btu", 1055.055853),
];

/// Cubic light-years (`ly3`, 8.46787e+50), also under `m3` as in xlib.
const L2_LY3: f64 = 8.46787e+50;

const TO_LITER: &[(&str, f64)] = &[
    ("l", 1.0),
    ("tsp", 0.004928921594),
    ("tspm", 0.005),
    ("tbs", 0.01478676478),
    ("oz", 0.02957352956),
    ("cup", 0.2365882365),
    ("pt", 0.473176473),
    ("uk_pt", 0.56826125),
    ("qt", 0.946352946),
    ("uk_qt", 1.1365225),
    ("gal", 3.785411784),
    ("uk_gal", 4.54609),
    ("ang3", 1e-27),
    ("barrel", 158.9872949),
    ("bushel", 35.23907017),
    ("ft3", 28.31684659),
    ("in3", 0.016387064),
    ("ly3", L2_LY3),
    ("m3", L2_LY3),
    ("mi3", 4168181825441.0),
    ("yd3", 764.554858),
    ("GRT", 2831.684659),
    ("MTON", 1132.673864),
];

const TO_BIT: &[(&str, f64)] = &[("bit", 1.0), ("byte", 8.0)];
