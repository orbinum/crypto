//! `nullifier_block`: the nullifier's tag block with the note's leaf position and tree,
//! `[NF, position, tree, 0…]`.

use orbinum_primitives::{tags, Digest, F};
use p3_field::PrimeCharacteristicRing;

use super::tag_block::tag_block;

pub fn nullifier_block(position: u32, tree: u32) -> Digest {
    let mut b = tag_block(tags::NULLIFIER);
    b[1] = F::from_u32(position);
    b[2] = F::from_u32(tree);
    b
}
