//! Unit tests of `note`.
//!
//! ```text
//! owner                    the tagged compression of the key, and its domain
//! header                   the layout, and assets refused at p
//! hidden_owner             the compression of owner and blinding
//! commitment_from_hidden   header over hidden owner; value and asset bind
//! commitment               the same digest as from the hidden owner
//! nullifier_key            deterministic, in its own domain
//! nullifier                deterministic, bound to the note and to the key
//! ```

mod commitment;
mod commitment_from_hidden;
mod header;
mod hidden_owner;
mod nullifier;
mod nullifier_key;
mod owner;
