//! `hidden = C(owner, blinding)`: the owner, hidden by the note's blinding. It is
//! the only part of a note the depositor reveals on `shield`; the chain then
//! builds the commitment itself from the amount and asset it actually received,
//! so `shield` needs no proof. `hidden` appears nowhere else on chain: spends
//! reveal only nullifiers and roots.

use crate::digest::Digest;
use crate::hasher::Hasher;

pub fn hidden_owner(h: &Hasher, owner: &Digest, blinding: &Digest) -> Digest {
    h.compress(owner, blinding)
}
