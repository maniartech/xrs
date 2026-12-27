//! Go `finance/format_money.go`.

use super::to_int::split;
use crate::Result;

/// Go `finance.FormatMoney`. FormatMoneySymbol formats the money with correct placement of ',' between digits according to international system this function also places a currency symbol before the number
///
/// Go signature: `func FormatMoney(input, currencySymbol string) (string, error)`
pub fn format_money(input: &str, currency_symbol: &str) -> Result<String> {
    format_money_sep(input, currency_symbol, 3)
}

/// Go `finance.FormatMoneyInd`. FormatMoneySymbolInd formats the money with correct placement of ',' between digits according to indian numbering system this function also places a currency symbol before the number
///
/// Go signature: `func FormatMoneyInd(input, currencySymbol string) (string, error)`
pub fn format_money_ind(input: &str, currency_symbol: &str) -> Result<String> {
    format_money_sep(input, currency_symbol, 2)
}

/// Go's `formatMoney`: the last three digits, then groups of `sep_space`.
fn format_money_sep(input: &str, currency_symbol: &str, sep_space: usize) -> Result<String> {
    let str_arr = split(input)?;
    // split checked that the parts are ASCII digits, so byte slicing is safe.
    let number = str_arr.first().map_or("", String::as_str);
    let mut value;
    if number.len() > 3 {
        value = number
            .get(number.len() - 3..)
            .unwrap_or_default()
            .to_owned();
        let mut i = number.len() - 3;
        while i > 0 {
            let start = i.saturating_sub(sep_space);
            value = format!("{},{value}", number.get(start..i).unwrap_or_default());
            i = i.saturating_sub(sep_space);
        }
    } else {
        value = number.to_owned();
    }
    if let Some(decimal) = str_arr.get(1) {
        value = format!("{value}.{decimal}");
    }
    Ok(format!("{currency_symbol}{value}"))
}
