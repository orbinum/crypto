//! The constraint gadgets both AIRs repeat. Each takes the periodic selector that
//! places it on its rows.
//!
//! ```text
//! source          Source: registers or public values, what `output_is` compares with
//! constant        registers that hold one value on every row
//! tagged_input    a row's input is a tag and 12 registers
//! note_header     a row's left half is a note header
//! chaining        a row's output is the next row's right or left half
//! output_is       a row's output is 12 registers or public values
//! right_half_is   a row's right half is 12 registers
//! merkle_level    one tree level, ordered by its bit
//! position        the leaf's index, rebuilt from the tree's bits
//! nullifier_input a row's input is `[NF, position, tree, 0…]` and the commitment
//! nonzero_flag    a flag set iff some limbs are not all zero
//! range           26 bits rebuild a limb, 24 for a top limb
//! ```

mod chaining;
mod constant;
mod merkle_level;
mod nonzero_flag;
mod note_header;
mod nullifier_input;
mod output_is;
mod position;
mod range;
mod right_half_is;
mod source;
mod tagged_input;

pub use chaining::chaining;
pub use constant::constant;
pub use merkle_level::merkle_level;
pub use nonzero_flag::nonzero_flag;
pub use note_header::note_header;
pub use nullifier_input::nullifier_input;
pub use output_is::output_is;
pub use position::position;
pub use range::range;
pub use right_half_is::right_half_is;
pub use source::Source;
pub use tagged_input::tagged_input;
