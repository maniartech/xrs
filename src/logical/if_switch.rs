//! Go `logical/if_switch.go`.

// Stub file: every function returns `not-implemented` until it is ported.
// Remove this allow when the last stub here is gone.
#![allow(unused_variables)]

use crate::{Error, Result, Value};

/// Go `logical.If`. If returns thenVal when cond is truthy, else elseVal.
///
/// Go signature: `func If(cond any, thenVal any, elseVal any) any`
pub fn if_(cond: &Value, then_val: &Value, else_val: &Value) -> Result<Value> {
    Err(Error::not_ported("logical.If"))
}

/// Go `logical.Ifs`. Ifs evaluates condition/result pairs and returns the result for the first truthy condition.
///
/// Go signature: `func Ifs(args ...any) any`
pub fn ifs(args: &[Value]) -> Result<Value> {
    Err(Error::not_ported("logical.Ifs"))
}

/// Go `logical.Switch`. Switch compares expr to value/result pairs and returns the matching result.
///
/// Go signature: `func Switch(expr any, cases ...any) any`
pub fn switch(expr: &Value, cases: &[Value]) -> Result<Value> {
    Err(Error::not_ported("logical.Switch"))
}
