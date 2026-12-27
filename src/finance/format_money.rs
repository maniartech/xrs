//! Go `finance/format_money.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result};

/// Go `finance.FormatMoney`. FormatMoneySymbol formats the money with correct placement of ',' between digits according to international system this function also places a currency symbol before the number
///
/// Go signature: `func FormatMoney(input, currencySymbol string) (string, error)`
pub fn format_money(input: &str, currency_symbol: &str) -> Result<String> {
    Err(Error::not_ported("finance.FormatMoney"))
}

/// Go `finance.FormatMoneyInd`. FormatMoneySymbolInd formats the money with correct placement of ',' between digits according to indian numbering system this function also places a currency symbol before the number
///
/// Go signature: `func FormatMoneyInd(input, currencySymbol string) (string, error)`
pub fn format_money_ind(input: &str, currency_symbol: &str) -> Result<String> {
    Err(Error::not_ported("finance.FormatMoneyInd"))
}
