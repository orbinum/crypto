//! Unit tests of `notes`.
//!
//! ```text
//! hidden_owner             the primitives' hidden owner, and each digest refused by name
//! note_commitment          the primitives' commitment, and a value or asset refused
//! commitment_from_hidden   the commitment `note_commitment` gives, from the hidden owner
//! nullifier                the primitives' nullifier, and each digest refused by name
//! merkle_root              the primitives' root, and a path or leaf refused
//! ```

mod commitment_from_hidden;
mod hidden_owner;
mod merkle_root;
mod note_commitment;
mod nullifier;
