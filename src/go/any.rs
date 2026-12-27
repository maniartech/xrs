//! What a [`Value`] becomes when it goes into Go as an `any` and comes back.
//!
//! The `xlib` crate hands each `any` argument to Go as a real Go value, and
//! converts Go's result back. Most values survive that trip unchanged, but a
//! map doesn't: it becomes a Go `map[string]any`, which can't hold a key
//! twice (the last one wins, as in `m[k] = v`) and has no order (results
//! come back sorted by key). So a Go function that just returns its argument
//! (`logical.If`, `Switch`, …) normalises maps, at any depth. xrs has no
//! such trip, so it applies the same normalisation where Go would.

use std::collections::BTreeMap;

use crate::Value;

/// `v` after a trip through Go: maps, at any depth, keep the last value of
/// each key and come back sorted by key.
pub(crate) fn through_go(v: &Value) -> Value {
    match v {
        Value::Array(items) => Value::Array(items.iter().map(through_go).collect()),
        Value::Map(pairs) => Value::Map(
            go_map(pairs)
                .into_iter()
                .map(|(k, v)| (k.to_owned(), through_go(v)))
                .collect(),
        ),
        _ => v.clone(),
    }
}

/// The Go `map[string]any` that `pairs` becomes, iterated in key order:
/// for a repeated key, the last value wins. Go sorts strings by bytes, as
/// Rust's `str` ordering does.
pub(crate) fn go_map(pairs: &[(String, Value)]) -> BTreeMap<&str, &Value> {
    pairs.iter().map(|(k, v)| (k.as_str(), v)).collect()
}
