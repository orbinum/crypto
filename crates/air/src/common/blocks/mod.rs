//! What a row hashes, as 12-element blocks (one digest each).
//!
//! ```text
//! header         a note header from field-form limbs
//! tag_block      a domain tag followed by zeros
//! nullifier_block  the nullifier's tag block with the leaf's position and tree
//! call_block     the right half of a call digest
//! concat         two halves, the permutation input of one compression
//! merkle_input   the input of one tree level
//! limb_bits      the low 26 bits of a limb, as the range check reads them
//! level_weights  where the position's weights `2^l` sit, per tree level
//! positions      the position column, filled by the recurrence the AIR checks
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

pub use call_block::call_block;
pub use concat::concat;
pub use header::header;
pub use level_weights::level_weights;
pub use limb_bits::limb_bits;
pub use merkle_input::merkle_input;
pub use nullifier_block::nullifier_block;
pub use positions::positions;
pub use tag_block::tag_block;
