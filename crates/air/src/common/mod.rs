//! What every AIR shares.
//!
//! ```text
//! permutation   the embedded Poseidon1, one per two rows, and its trace
//! blocks        what a row hashes: a note header, a tag, a call block, two halves, a Merkle level
//! bytes         32 bytes as 16 public limbs of 16 bits
//! window        the rows and values a constraint reads, as expressions
//! constraints   the constraint gadgets both AIRs repeat
//! proof         encoding and decoding a proof, and the entry points' errors
//! ```

pub mod blocks;
pub mod bytes;
pub mod constraints;
pub mod permutation;
pub mod proof;
pub mod window;

pub use blocks::{
    call_block, concat, header, level_weights, limb_bits, merkle_input, nullifier_block, positions,
    tag_block,
};
pub use bytes::bytes_to_limbs16;
pub use permutation::{
    even_column, p2_air, p2_trace, round_constants, row_output, P2Air, OUT, P2, P2_FULL, P2_KEPT,
    UNREAD, WIDTH,
};
pub use proof::{ProveError, VerifyError};
pub use window::Window;
