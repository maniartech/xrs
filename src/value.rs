//! [`Value`] (a Go `any`) and [`Complex`] (a Go `complex128`).

use crate::ErrorCode;

/// A value passed to or returned from an xlib function whose Go type is
/// `any` (`information::is_number`, `logical::if_`, `statistics::count_a`, …).
///
/// Each variant becomes the Go type xlib's type switches look for:
///
/// | Variant | Go value |
/// |---|---|
/// | `Null` | `nil` |
/// | `Number(f64)` | `float64` |
/// | `Int(i64)` | `int` (results: `int` or `int64`) |
/// | `Bool(bool)` | `bool` |
/// | `Str(String)` | `string` |
/// | `DateTime(i64)` | `time.Time` (Unix milliseconds, UTC) |
/// | `Error { .. }` | `*core.Error` (or a plain `error` when `code` is [`ErrorCode::Unspecified`]) |
/// | `Array(Vec<Value>)` | `[]any` (results: also `[]float64`, `[]int`, `[]string`) |
/// | `Map(Vec<(String, Value)>)` | `map[string]any` (results: keys sorted) |
/// | `Other { .. }` | results only: a Go type with no counterpart here |
///
/// Each xlib function accepts its own set of types. `statistics::max_a`,
/// for example, takes `Number`, `Int`, `Bool` and `Str`, and returns an error
/// for anything else, including a `DateTime`. Check xlib's source when it
/// matters.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Value {
    /// Go `nil`.
    #[default]
    Null,
    /// Go `float64`.
    Number(f64),
    /// Go `int`.
    Int(i64),
    /// Go `bool`.
    Bool(bool),
    /// Go `string`.
    Str(String),
    /// Go `time.Time`, as Unix milliseconds (UTC).
    DateTime(i64),
    /// A Go error value.
    Error {
        /// xlib's error code.
        code: ErrorCode,
        /// `core.Error`'s `Message` (without the `[code]` prefix that
        /// `Error()` adds), or a plain Go error's `Error()` text.
        message: String,
    },
    /// A Go slice.
    Array(Vec<Value>),
    /// A Go `map[string]any`, as key/value pairs.
    Map(Vec<(String, Value)>),
    /// A Go value of a type this API doesn't model (only in results).
    Other {
        /// The Go type, as `%T` prints it.
        go_type: String,
        /// The value, as `fmt.Sprint` prints it.
        text: String,
    },
}

impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Self::Number(v)
    }
}

impl From<i64> for Value {
    fn from(v: i64) -> Self {
        Self::Int(v)
    }
}

impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Self::Bool(v)
    }
}

impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Self::Str(v.to_owned())
    }
}

impl From<String> for Value {
    fn from(v: String) -> Self {
        Self::Str(v)
    }
}

impl From<Vec<Value>> for Value {
    fn from(v: Vec<Value>) -> Self {
        Self::Array(v)
    }
}

/// A complex number (Go `complex128`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Complex {
    /// Real part.
    pub re: f64,
    /// Imaginary part.
    pub im: f64,
}
