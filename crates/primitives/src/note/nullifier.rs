//! `nf = C(C([NF, position, tree, 0…], cm), nk)`, `nk` the spending key's nullifier key,
//! `tree` the index of the pool's tree that holds the note and `position` its leaf in that
//! tree (below `2^TREE_DEPTH`): only who holds `nk` can compute it, and it is the same every
//! time, so a note can be spent once. The tree and the position make it unique per leaf of
//! the pool: two leaves with one commitment, in one tree or in two, have two nullifiers, so
//! the chain need not refuse a repeated commitment. A position at or above `2^TREE_DEPTH`
//! names no leaf, and no proof's position reaches it. A tree at or above the field's order
//! reduces to a smaller tree's (`t` and `t + p` give one nullifier): callers refuse it, as
//! the statements (`TreeOutOfRange`) and the wasm API do.

use p3_field::PrimeCharacteristicRing;

use crate::digest::Digest;
use crate::field::F;
use crate::hasher::{tag_block, Hasher};
use crate::tags;

pub fn nullifier(h: &Hasher, cm: &Digest, tree: u32, position: u32, nk: &Digest) -> Digest {
    let mut block = tag_block(tags::NULLIFIER);
    block[1] = F::from_u32(position);
    block[2] = F::from_u32(tree);
    h.compress(&h.compress(&block, cm), nk)
}
