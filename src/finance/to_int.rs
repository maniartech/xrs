//! Go `finance/to_int.go`.

use crate::go::parse::atoi;
use crate::internal::utils::not_digit;
use crate::{Error, Result};

/// Go `finance.ConvertToInt`. ConvertToInt, converts inputs into integer type
///
/// Go signature: `func ConvertToInt(input string) (int, int, error)`
///
/// Each part must be ASCII digits only, and fit Go's `strconv.Atoi`; an empty
/// part fails there.
pub fn convert_to_int(input: &str) -> Result<(i64, i64)> {
    let str_arr: Vec<&str> = input.split('.').collect();
    if str_arr.len() != 1 && str_arr.len() != 2 {
        return Err(Error::invalid_input());
    }
    let number = str_arr.first().copied().unwrap_or_default();
    if number.chars().any(not_digit) {
        return Err(Error::invalid_input());
    }
    let (number_v, err) = atoi(number);
    if err.is_some() {
        return Err(Error::invalid_input());
    }
    let mut decimal_v = 0;
    if let Some(decimal) = str_arr.get(1) {
        if decimal.chars().any(not_digit) {
            return Err(Error::invalid_input());
        }
        let (d, err) = atoi(decimal);
        if err.is_some() {
            return Err(Error::invalid_input());
        }
        decimal_v = d;
    }
    Ok((number_v, decimal_v))
}

/// Go `finance.Split`.
///
/// Go signature: `func Split(input string) ([]string, error)`
pub fn split(input: &str) -> Result<Vec<String>> {
    let str_arr: Vec<&str> = input.split('.').collect();
    if str_arr.len() != 1 && str_arr.len() != 2 {
        return Err(Error::invalid_input());
    }
    if str_arr.iter().any(|part| part.chars().any(not_digit)) {
        return Err(Error::invalid_input());
    }
    Ok(str_arr.into_iter().map(str::to_owned).collect())
}
