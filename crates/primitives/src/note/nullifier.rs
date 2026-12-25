//! `nf = C(C([NF, position, 0…], cm), nk)`, `nk` the spending key's nullifier key and
//! `position` the note's leaf index in the pool's tree (below `2^TREE_DEPTH`): only who
//! holds `nk` can compute it, and it is the same every time, so a note can be spent
//! once. The position makes it unique per leaf: two leaves with one commitment have two
//! nullifiers, so the chain need not refuse a repeated commitment.

use p3_field::PrimeCharacteristicRing;

use crate::digest::Digest;
use crate::field::F;
use crate::hasher::{tag_block, Hasher};
use crate::tags;

pub fn nullifier(h: &Hasher, cm: &Digest, position: u32, nk: &Digest) -> Digest {
    let mut block = tag_block(tags::NULLIFIER);
    block[1] = F::from_u32(position);
    h.compress(&h.compress(&block, cm), nk)
}
