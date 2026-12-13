//! Notes as the wallet computes them.
//!
//! ```text
//! hidden_owner             the hidden owner of an owner and a blinding
//! note_commitment          a note's commitment
//! commitment_from_hidden   a note's commitment from its hidden owner, as the pool computes it
//! nullifier                a note's nullifier
//! merkle_root              the root a leaf reaches through a path
//! ```

mod commitment_from_hidden;
mod hidden_owner;
mod merkle_root;
mod note_commitment;
mod nullifier;

pub use commitment_from_hidden::commitment_from_hidden;
pub use hidden_owner::hidden_owner;
pub use merkle_root::merkle_root;
pub use note_commitment::note_commitment;
pub use nullifier::nullifier;
