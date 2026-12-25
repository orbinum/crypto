//! Unit tests of `common::proof::wire`.
//!
//! ```text
//! wire_error   every error has its own message, and serde's custom errors are Invalid
//! to_bytes     each value's bytes
//! from_bytes   round trips, and every malformed input refused
//! ```

mod from_bytes;
mod to_bytes;
mod wire_error;
