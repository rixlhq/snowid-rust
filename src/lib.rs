//! A lock-free Snowflake ID generator: time-sorted 64-bit IDs, unique across
//! up to 1,024 nodes by default.
//!
//! ```
//! use snowid::SnowID;
//!
//! let generator = SnowID::new(1).unwrap();
//! let id = generator.generate();
//!
//! let (timestamp, node, sequence) = generator.extract.decompose(id);
//! let unix_ms = timestamp + generator.config.epoch();
//! ```
//!
//! Give every generator that runs at the same time its own node ID. Generators
//! are thread-safe, so one can be shared through a `static` or an `Arc`.
//!
//! See the [README](https://github.com/rixlhq/snowid-rust#readme) for Base62,
//! batches and configuration.

#![forbid(unsafe_code)]

pub mod base62;
mod config;
mod error;
mod extractor;
mod generator;

#[cfg(test)]
pub mod tests;

// Re-export main types
pub use config::SnowIDConfig;
pub use error::SnowIDError;
pub use extractor::SnowIDExtractor;
pub use generator::{SnowID, TryGenerateError};

/// Compiles the README examples as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
