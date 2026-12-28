//! The bytes of a proof: serde's data model with fixed-width integers and LEB128 lengths.
//!
//! ```text
//! wire_error   WireError: why a value did not encode or decode
//! to_bytes     a value as bytes
//! from_bytes   bytes as a value, all of them read
//! ```
//!
//! | Value | Bytes |
//! |---|---|
//! | `bool` | one byte, 0 or 1 |
//! | `u8`…`u128`, `i8`…`i128` | their width, little-endian |
//! | sequence, map, `str`, bytes | the length (LEB128, at most 5 bytes, minimal), then the items |
//! | `Option` | 0, or 1 and the value |
//! | enum | the variant index (LEB128), then its fields |
//! | struct, tuple, array | their fields, no prefix |
//!
//! Floats and `char` are refused: a proof has none. A field element is its `u32`, a
//! SHA3-384 digest its six `u64` words: 4 and 48 bytes, where postcard's varints take
//! about 4.9 and 55.

mod from_bytes;
mod to_bytes;
mod wire_error;

pub use from_bytes::from_bytes;
pub use to_bytes::to_bytes;
pub use wire_error::WireError;
