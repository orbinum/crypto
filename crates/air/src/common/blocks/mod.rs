//! What a row hashes, as 12-element blocks (one digest each).
//!
//! ```text
//! header         a note header from field-form limbs
//! tag_block      a domain tag followed by zeros
//! call_block     the right half of a call digest
//! concat         two halves, the permutation input of one compression
//! merkle_input   the input of one tree level
//! limb_bits      the low 26 bits of a limb, as the range check reads them
//! ```

mod call_block;
mod concat;
mod header;
mod limb_bits;
mod merkle_input;
mod tag_block;

pub use call_block::call_block;
pub use concat::concat;
pub use header::header;
pub use limb_bits::limb_bits;
pub use merkle_input::merkle_input;
pub use tag_block::tag_block;
