//! Unsigned integer types for SQL databases that only have signed integers.
//!
//! [`U15`], [`U31`] and [`U63`] hold the non-negative range of `i16`, `i32` and `i64`, so they
//! are stored as `SMALLINT`, `INTEGER` and `BIGINT` without loss.

#![cfg_attr(docsrs, feature(doc_cfg))]

pub use self::int::{U15, U31, U63};

pub mod error;
mod int;
#[cfg(feature = "serde")]
mod serde;
