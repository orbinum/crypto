//! Unit tests of `common::blocks`.
//!
//! ```text
//! header         a note header, as the primitives build it
//! tag_block      a tag alone, as the owner and nullifier hash it
//! call_block     the right half of a call digest, as the primitives build it
//! concat         two halves of one compression
//! merkle_input   one tree level, in either direction
//! limb_bits      the bits a range check reads
//! ```

mod call_block;
mod concat;
mod header;
mod limb_bits;
mod merkle_input;
mod tag_block;
