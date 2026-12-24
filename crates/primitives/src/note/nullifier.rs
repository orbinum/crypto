//! `nf = C(C(tag(NF), cm), nk)`, `nk` the spending key's nullifier key: only who
//! holds `nk` can compute it, and it is the same every time, so a note can be spent
//! once. A commitment appears once in the pool's tree (the chain refuses a repeated
//! one), so no two notes share a nullifier.

use crate::digest::Digest;
use crate::hasher::{tag_block, Hasher};
use crate::tags;

pub fn nullifier(h: &Hasher, cm: &Digest, nk: &Digest) -> Digest {
    h.compress(&h.compress(&tag_block(tags::NULLIFIER), cm), nk)
}
