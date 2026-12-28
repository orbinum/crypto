//! Unit tests of `common::constraints`, each gadget alone on a toy AIR
//! (`support/unit`): honest rows pass, each tampering on a selected row fails, and
//! the same tampering where the selector is off passes.
//!
//! ```text
//! constant        registers that change between rows
//! tagged_input    the tag, the zeros and the register half of a tagged input
//! note_header     every position of a header, the asset and the zero tail
//! chaining        the output carried into the next row's right or left half
//! output_is       an output against registers and against public values
//! right_half_is   a right half against registers
//! merkle_level    the next level ordered by its bit, and the bit boolean
//! position        the position column against its recurrence
//! nullifier_input the tag, the position, the zeros and the commitment half
//! nonzero_flag    the flag against zero and nonzero limbs
//! range           the bits, their sum, and the top limb's 24 bits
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
mod tagged_input;
