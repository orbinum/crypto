//! Unit tests of `digest`.
//!
//! ```text
//! digest_to_bytes             little-endian canonical words, in order
//! digest_from_bytes           the round trip, and every non-canonical word refused
//! digest_from_bytes_reduced   canonical bytes as the strict decoder, others reduced
//! ```

mod digest_from_bytes;
mod digest_from_bytes_reduced;
mod digest_to_bytes;
