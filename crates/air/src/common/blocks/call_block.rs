//! `call_block`: `[CALL, index, 0…]`, the right half of a call digest, with the
//! index as the field element the AIR leaves free.

use orbinum_primitives::{tags, Digest, F};

use super::tag_block::tag_block;

pub fn call_block(index: F) -> Digest {
    let mut b = tag_block(tags::CALL);
    b[1] = index;
    b
}
