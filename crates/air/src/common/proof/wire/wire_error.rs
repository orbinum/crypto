//! `WireError`: a value with a float or a `char`, or a sequence of unknown length
//! (`Unsupported`); bytes that end inside a value (`Truncated`); a bool, a length or a
//! string that is not in its one canonical form (`NonCanonical`); a length longer than
//! the bytes left (`TooLong`); bytes left after the value (`Trailing`); or a value
//! refusing its own data (`Invalid`).

use core::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireError {
    Unsupported,
    Truncated,
    NonCanonical,
    TooLong,
    Trailing,
    Invalid,
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unsupported => "unsupported value",
            Self::Truncated => "bytes end inside a value",
            Self::NonCanonical => "non-canonical encoding",
            Self::TooLong => "length past the end",
            Self::Trailing => "trailing bytes",
            Self::Invalid => "invalid value",
        })
    }
}

impl core::error::Error for WireError {}

impl serde::ser::Error for WireError {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Self::Invalid
    }
}

impl serde::de::Error for WireError {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Self::Invalid
    }
}
