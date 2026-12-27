//! Go `calc/sum_product.go`.

use crate::{Error, Result};

/// Go `calc.SumProduct`. SumProduct returns the sum of the products of corresponding ranges or arrays.
///
/// Go signature: `func SumProduct(sum []float64, products ...[]float64) (float64, error)`
///
/// With no `products`, the sum of `sum`.
pub fn sum_product(sum: &[f64], products: &[&[f64]]) -> Result<f64> {
    if products.is_empty() {
        return Ok(sum.iter().fold(0.0, |s, &v| s + v));
    }
    if products.iter().any(|p| p.len() != sum.len()) {
        return Err(Error::invalid_input());
    }
    let mut total = 0.0;
    for (i, &first) in sum.iter().enumerate() {
        let mut product = first;
        for array in products {
            product *= array.get(i).copied().unwrap_or_default();
        }
        total += product;
    }
    Ok(total)
}
