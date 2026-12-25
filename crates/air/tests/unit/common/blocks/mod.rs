//! Unit tests of `common::blocks`.
//!
//! ```text
//! header         a note header, as the primitives build it
//! tag_block      a tag alone, as the owner and nullifier key hash it
//! nullifier_block  the nullifier's tag and the leaf's position
//! call_block     the right half of a call digest, as the primitives build it
//! concat         two halves of one compression
//! merkle_input   one tree level, in either direction
//! limb_bits      the bits a range check reads
//! level_weights  the weight of each tree level's bit
//! positions      the position column, by its recurrence
//! ```

mod call_block;
mod concat;
mod header;
mod level_weights;
mod limb_bits;
mod merkle_input;
mod nullifier_block;
mod positions;
mod tag_block;
