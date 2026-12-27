//! The callback functions xlib has and the shared API leaves out
//! (PORT-PLAN.md §4.5): they take a Rust closure, so no vector can call
//! them. Expected values are Go's, from running xlib.

use xrs::{ErrorCode, Value, calc, statistics};

#[test]
fn sum_if() {
    let v = [1.0, -2.0, 3.5, -0.0, 10.0];
    assert_eq!(calc::sum_if(&v, |x| x > 0.0).unwrap(), 14.5);
    // Nothing qualifies: Go's zero value, +0.
    let none = calc::sum_if(&v, |_| false).unwrap();
    assert!(none == 0.0 && none.is_sign_positive());
    let neg_zero = calc::sum_if(&[-0.0], |_| true).unwrap();
    assert!(neg_zero.is_sign_positive(), "0 + -0 is +0");
}

#[test]
fn average_if() {
    let v = [1.0, 2.0, 3.0, 4.0];
    assert_eq!(statistics::average_if(&v, |x| x >= 2.0, None).unwrap(), 3.0);
    let r = [10.0, 20.0, 30.0, 40.0];
    assert_eq!(
        statistics::average_if(&v, |x| x < 3.0, Some(&r)).unwrap(),
        15.0
    );
    let err = statistics::average_if(&v, |_| false, None).unwrap_err();
    assert_eq!(err.code, ErrorCode::DivideByZero);
    let err = statistics::average_if(&v, |_| true, Some(&r[..2])).unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidInput);
    // An empty range is still a range (Go's non-nil empty slice), so its
    // length must match.
    let err = statistics::average_if(&v, |_| true, Some(&[])).unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidInput);
}

#[test]
fn count_if() {
    let v = [
        Value::Number(1.0),
        Value::Str("a".into()),
        Value::Null,
        Value::Number(-3.0),
    ];
    let numbers = statistics::count_if(&v, |x| matches!(x, Value::Number(_))).unwrap();
    assert_eq!(numbers, Value::Int(2));
    assert_eq!(statistics::count_if(&[], |_| true).unwrap(), Value::Int(0));
}

#[test]
fn max_if() {
    let v = [5.0, 1.0, 9.0, 3.0];
    assert_eq!(
        statistics::max_if(&v, |x| x < 4.0).unwrap(),
        5.0,
        "v[0] counts whether or not it qualifies"
    );
    assert_eq!(statistics::max_if(&v, |_| true).unwrap(), 9.0);
    assert_eq!(statistics::max_if(&[2.0, 7.0], |x| x > 100.0).unwrap(), 2.0);
    let err = statistics::max_if(&[], |_| true).unwrap_err();
    assert_eq!(
        err.code,
        ErrorCode::Panic,
        "Go indexes v[0] of an empty slice"
    );
}
