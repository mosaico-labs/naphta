//! Unsigned integer types for SQL databases that only have signed integers.
//!
//! [`U15`], [`U31`] and [`U63`] hold the non-negative range of `i16`, `i32` and `i64`, so they
//! are stored as `SMALLINT`, `INTEGER` and `BIGINT` without loss.
//!
//! The database does not stop other clients from writing negative values, so add a
//! `CHECK (col >= 0)` constraint to columns holding these types. Reading a negative value
//! returns a decode error rather than a wrong number.

#![cfg_attr(docsrs, feature(doc_cfg))]

pub use self::int::{U15, U31, U63};

pub mod error;
mod int;
#[cfg(feature = "serde")]
mod serde;
#[cfg(all(feature = "sqlx", feature = "postgres"))]
mod sqlx;
