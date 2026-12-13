//! A digest, 12 field elements (~372 bits), and its byte encoding: 48 bytes, 12
//! canonical elements as little-endian `u32` words.
//!
//! ```text
//! elements                    Digest, and its sizes in elements and in bytes
//! digest_to_bytes             a digest as its 48 bytes
//! digest_from_bytes           48 bytes as a digest, refusing non-canonical words
//! digest_from_bytes_reduced   48 bytes as a digest, reducing non-canonical words
//! ```

mod digest_from_bytes;
mod digest_from_bytes_reduced;
mod digest_to_bytes;
mod elements;

pub use digest_from_bytes::digest_from_bytes;
pub use digest_from_bytes_reduced::digest_from_bytes_reduced;
pub use digest_to_bytes::digest_to_bytes;
pub use elements::{Digest, DIGEST_BYTES, DIGEST_ELEMS};
