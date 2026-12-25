//! Ownership, note commitments and nullifiers.
//!
//! ```text
//! owner                    owner = C(tag(OWNER), sk)
//! header                   header = [NOTE, v0..v4, asset, 0…]
//! hidden_owner             hidden = C(owner, blinding)
//! commitment_from_hidden   cm = C(header, hidden), as the chain builds it on `shield`
//! commitment               cm from the owner and the blinding, as the wallet builds it
//! nullifier_key            nk = C(tag(NK), sk)
//! nullifier                nf = C(C([NF, position, tree, 0…], cm), nk)
//! ```

mod commitment;
mod commitment_from_hidden;
mod header;
mod hidden_owner;
mod nullifier;
mod nullifier_key;
mod owner;

pub use commitment::commitment;
pub use commitment_from_hidden::commitment_from_hidden;
pub use header::header;
pub use hidden_owner::hidden_owner;
pub use nullifier::nullifier;
pub use nullifier_key::nullifier_key;
pub use owner::owner;
