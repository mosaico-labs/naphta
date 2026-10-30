//! Unsigned integer types for SQL databases that only have signed integers.
//!
//! [`U15`], [`U31`] and [`U63`] hold the non-negative range of `i16`, `i32` and `i64`, so they
//! are stored as `SMALLINT`, `INTEGER` and `BIGINT` without loss.

#![cfg_attr(docsrs, feature(doc_cfg))]

pub use self::int::{U15, U31, U63};

pub mod error;
#[cfg_attr(
    test,
    expect(
        clippy::unreadable_literal,
        reason = "benzina's tests, kept as upstream"
    )
)]
mod int;
#[cfg(feature = "serde")]
#[cfg_attr(
    test,
    expect(
        clippy::cast_lossless,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "benzina's tests, kept as upstream"
    )
)]
mod serde;
