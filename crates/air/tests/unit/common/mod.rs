//! Unit tests of `common`.
//!
//! ```text
//! blocks        what a row hashes, against the primitives' own hashes
//! bytes         32 bytes as 16 limbs of 16 bits
//! constraints   each gadget on a toy AIR: honest rows pass, each tampering fails
//! permutation   the embedded permutation, its constants, trace and output
//! proof         a proof's encoding, and the checks before decoding it
//! window        what an evaluation reads
//! ```

mod blocks;
mod bytes;
mod constraints;
mod permutation;
mod proof;
mod window;
