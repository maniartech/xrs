//! Go `logical/if_switch.go`.

use super::boolish::truthy;
use crate::go::any::through_go;
use crate::go::fmt::value_v;
use crate::{Result, Value};

/// Go `logical.If`. If returns thenVal when cond is truthy, else elseVal.
///
/// Go signature: `func If(cond any, thenVal any, elseVal any) any`
pub fn if_(cond: &Value, then_val: &Value, else_val: &Value) -> Result<Value> {
    Ok(through_go(if truthy(cond) { then_val } else { else_val }))
}

/// Go `logical.Ifs`. Ifs evaluates condition/result pairs and returns the result for the first truthy condition.
///
/// Go signature: `func Ifs(args ...any) any`
///
/// An odd last argument is the default. With no match and no default, the
/// result is `nil`.
pub fn ifs(args: &[Value]) -> Result<Value> {
    let pairs = args.chunks_exact(2);
    let default = pairs.remainder().first();
    for pair in pairs {
        if let [cond, res] = pair
            && truthy(cond)
        {
            return Ok(through_go(res));
        }
    }
    Ok(default.map(through_go).unwrap_or_default())
}

/// Go `logical.Switch`. Switch compares expr to value/result pairs and returns the matching result.
///
/// Go signature: `func Switch(expr any, cases ...any) any`
///
/// An odd last case is the default. With no match and no default, the
/// result is `nil`.
pub fn switch(expr: &Value, cases: &[Value]) -> Result<Value> {
    let pairs = cases.chunks_exact(2);
    let default = pairs.remainder().first();
    for pair in pairs {
        if let [val, res] = pair
            && equal(expr, val)
        {
            return Ok(through_go(res));
        }
    }
    Ok(default.map(through_go).unwrap_or_default())
}

/// Go's unexported `equal`: same-typed strings and bools compare directly,
/// numbers compare across `int` and `float64`, and anything else compares
/// as text, `fmt.Sprintf("%v", a) == fmt.Sprintf("%v", b)`.
///
/// Each typed branch returns as soon as `b`'s type fits it, so `NaN` never
/// equals `NaN` (even though both print as `NaN`), while `"2.5"` does equal
/// `2.5` (no branch fits, and both print as `2.5`). Go's `int64` cases can't
/// happen: no [`Value`] becomes an `int64`.
fn equal(a: &Value, b: &Value) -> bool {
    #[allow(clippy::cast_precision_loss)] // Go's float64(int) rounds the same way
    let typed = match (a, b) {
        (Value::Str(x), Value::Str(y)) => Some(x == y),
        (Value::Bool(x), Value::Bool(y)) => Some(x == y),
        (Value::Int(x), Value::Int(y)) => Some(x == y),
        (Value::Int(x), Value::Number(y)) => Some(*x as f64 == *y),
        (Value::Number(x), Value::Number(y)) => Some(x == y),
        (Value::Number(x), Value::Int(y)) => Some(*x == *y as f64),
        _ => None,
    };
    typed.unwrap_or_else(|| value_v(a) == value_v(b))
}
