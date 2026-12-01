//! Error types returned when converting to or parsing [`U15`](crate::U15), [`U31`](crate::U31)
//! and [`U63`](crate::U63).

use std::{
    error::Error,
    fmt::{self, Display},
};

/// The error returned when a checked conversion into one of this crate's integer types fails
/// because the value is out of range.
#[derive(Debug, Copy, Clone)]
#[non_exhaustive]
pub struct TryFromIntError;

impl Display for TryFromIntError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("out of range integral type conversion attempted")
    }
}

impl Error for TryFromIntError {}

/// The error returned when parsing one of this crate's integer types from a string fails.
#[derive(Debug, Clone)]
pub enum ParseIntError {
    /// The string is not a valid unsigned integer of the underlying width.
    Parse(std::num::ParseIntError),
    /// The string is a valid unsigned integer, but it is larger than the type's maximum.
    OutOfRange(TryFromIntError),
}

impl Display for ParseIntError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Parse(_err) => "could not parse integer",
            Self::OutOfRange(_err) => "integer is out of range",
        })
    }
}

impl Error for ParseIntError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Parse(err) => Some(err),
            Self::OutOfRange(err) => Some(err),
        }
    }
}
