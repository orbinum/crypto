//! Unit tests of `layout`.
//!
//! ```text
//! format_bytes   each format's first byte
//! lengths        each part's length, and each format's: 101 and 1317 bytes
//! offsets        each part of a handshake starts where the one before ends
//! format_of      a memo's format from its first byte and its length, nothing else
//! ```

mod format_bytes;
mod format_of;
mod lengths;
mod offsets;
