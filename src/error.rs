//! [`Error`] and [`ErrorCode`]: xlib's `core.Error`, as the `xlib` crate
//! models it.

use std::fmt;

use crate::Value;

/// The result of every xlib function.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// An error from an xlib function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// What kind of error (xlib's `core.ErrorCode`).
    pub code: ErrorCode,
    /// The message Go's `err.Error()` gives, e.g.
    /// `"[invalid-input] invalid input"`. The port copies Go's wording.
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

/// xlib's error codes (`core.ErrorCode` in Go).
///
/// [`ErrorCode::Panic`] marks a call that panics in Go. maniartech/x#33
/// removed xlib's known panics, but a few remain (an integer division by
/// zero in `calc.MultiNomial`, a matrix gonum rejects in `calc.MMult`). For
/// those xrs returns `Panic` with Go's panic message, as the `xlib` crate's
/// cgo backend does, so the two backends agree.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorCode {
    /// `invalid-input`
    InvalidInput,
    /// `divide-by-zero`
    DivideByZero,
    /// `out-of-range`
    OutOfRange,
    /// `type-mismatch`
    TypeMismatch,
    /// `insufficient-data`
    InsufficientData,
    /// `numeric-overflow`
    NumericOverflow,
    /// `unsupported-type`
    UnsupportedType,
    /// `convergence-failure`
    ConvergenceFailure,
    /// `dimension-mismatch`
    DimensionMismatch,
    /// `not-implemented`
    NotImplemented,
    /// `not-available`: Excel's #N/A, as `information::na` returns it.
    NotAvailable,
    /// A plain Go error without an xlib code.
    Unspecified,
    /// The Go code panics on this call; the message is Go's.
    Panic,
    /// A code this version doesn't know.
    Other(String),
}

impl ErrorCode {
    /// Parses a Go error code; `""` is [`ErrorCode::Unspecified`].
    #[must_use]
    pub fn from_go(code: &str) -> Self {
        match code {
            "invalid-input" => Self::InvalidInput,
            "divide-by-zero" => Self::DivideByZero,
            "out-of-range" => Self::OutOfRange,
            "type-mismatch" => Self::TypeMismatch,
            "insufficient-data" => Self::InsufficientData,
            "numeric-overflow" => Self::NumericOverflow,
            "unsupported-type" => Self::UnsupportedType,
            "convergence-failure" => Self::ConvergenceFailure,
            "dimension-mismatch" => Self::DimensionMismatch,
            "not-implemented" => Self::NotImplemented,
            "not-available" => Self::NotAvailable,
            "" => Self::Unspecified,
            "panic" => Self::Panic,
            other => Self::Other(other.to_owned()),
        }
    }

    /// The Go spelling of the code (`""` for [`ErrorCode::Unspecified`]).
    #[must_use]
    pub fn as_go(&self) -> &str {
        match self {
            Self::InvalidInput => "invalid-input",
            Self::DivideByZero => "divide-by-zero",
            Self::OutOfRange => "out-of-range",
            Self::TypeMismatch => "type-mismatch",
            Self::InsufficientData => "insufficient-data",
            Self::NumericOverflow => "numeric-overflow",
            Self::UnsupportedType => "unsupported-type",
            Self::ConvergenceFailure => "convergence-failure",
            Self::DimensionMismatch => "dimension-mismatch",
            Self::NotImplemented => "not-implemented",
            Self::NotAvailable => "not-available",
            Self::Unspecified => "",
            Self::Panic => "panic",
            Self::Other(s) => s,
        }
    }
}

// Used by the packages as they're ported.
#[allow(dead_code)]
impl Error {
    /// Go `core.NewError(code, message)`. Go's `Error()` prints it as
    /// `[code] message`, and that's what [`Error::message`] holds.
    pub(crate) fn new(code: ErrorCode, message: &str) -> Self {
        Self {
            message: format!("[{}] {message}", code.as_go()),
            code,
        }
    }

    /// Go `core.NewErrorWithContext(code, message, context)`: `Error()` adds
    /// the context map as `: map[k1:v1 k2:v2]` (keys sorted, values as `%v`).
    pub(crate) fn with_context(code: ErrorCode, message: &str, context: &[(&str, Value)]) -> Self {
        if context.is_empty() {
            return Self::new(code, message);
        }
        let map = Value::Map(
            context
                .iter()
                .map(|(k, v)| ((*k).to_owned(), v.clone()))
                .collect(),
        );
        let mut text = format!("[{}] {message}: ", code.as_go());
        crate::go::fmt::write_value_v(&mut text, &map);
        Self {
            code,
            message: text,
        }
    }

    /// A plain Go error (`errors.New`, `fmt.Errorf`), with no xlib code.
    pub(crate) fn plain(message: String) -> Self {
        Self {
            code: ErrorCode::Unspecified,
            message,
        }
    }

    /// Go `core.ErrInvalidInput`.
    pub(crate) fn invalid_input() -> Self {
        Self::new(ErrorCode::InvalidInput, "invalid input")
    }

    /// Go `core.ErrDivideBy0`.
    pub(crate) fn divide_by_zero() -> Self {
        Self::new(ErrorCode::DivideByZero, "cannot divide by 0")
    }

    /// Go `core.ErrInputOutOfRange`.
    pub(crate) fn out_of_range() -> Self {
        Self::new(ErrorCode::OutOfRange, "array index out of bounds")
    }

    /// Go `core.ErrNotImplemented`.
    pub(crate) fn not_implemented() -> Self {
        Self::new(ErrorCode::NotImplemented, "function not implemented")
    }

    /// A call that panics in Go, with the message Go's `recover` prints:
    /// `runtime error: integer divide by zero`, `mat: dimension mismatch`.
    pub(crate) fn go_panic(message: &str) -> Self {
        Self {
            code: ErrorCode::Panic,
            message: message.to_owned(),
        }
    }

    /// The error every not-yet-ported function returns. Its message differs
    /// from Go's own `not-implemented` errors (`calc.Aggregate` has one), so a
    /// stub listed in `tests/ported.txt` by mistake fails the replay.
    pub(crate) fn not_ported(go_name: &str) -> Self {
        Self {
            code: ErrorCode::NotImplemented,
            message: format!("[not-implemented] {go_name} is not ported to xrs yet"),
        }
    }
}
