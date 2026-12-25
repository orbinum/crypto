//! `nullifier_block`: the nullifier's tag, the leaf's position, then zeros; at
//! position 0 it is the tag block.

use orbinum_air::common::{nullifier_block, tag_block};
use orbinum_primitives::{tags, DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;

#[test]
fn it_is_the_tag_then_the_position() {
    let b = nullifier_block(7);
    assert_eq!(b[..2], [F::from_u32(tags::NULLIFIER), F::from_u32(7)]);
    assert_eq!(b[2..], [F::ZERO; DIGEST - 2]);
    assert_eq!(nullifier_block(0), tag_block(tags::NULLIFIER));
}
