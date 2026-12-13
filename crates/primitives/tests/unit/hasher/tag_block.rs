//! `tag_block` is crate-private; its block `[tag, 0…]` is seen through the functions
//! keyed by it: the owner, the inner nullifier layer and the view key, each with its
//! own tag, so they differ for one key.
//!
//! `block`: the expected block of a tag.

use orbinum_primitives::{call, note, tags, Digest, Hasher, DIGEST_ELEMS, F};
use p3_field::PrimeCharacteristicRing;

use crate::support::Rng;

fn block(tag: u32) -> Digest {
    let mut b = [F::ZERO; DIGEST_ELEMS];
    b[0] = F::from_u32(tag);
    b
}

#[test]
fn owner_view_and_nullifier_use_their_tag_blocks() {
    let h = Hasher::new();
    let mut rng = Rng(500);
    let (sk, cm) = (rng.digest(), rng.digest());
    assert_eq!(note::owner(&h, &sk), h.compress(&block(tags::OWNER), &sk));
    assert_eq!(call::view_key(&h, &sk), h.compress(&block(tags::VIEW), &sk));
    assert_eq!(
        note::nullifier(&h, &cm, &sk),
        h.compress(&h.compress(&block(tags::NULLIFIER), &cm), &sk)
    );
}

#[test]
fn the_tags_are_distinct() {
    let all = [
        tags::OWNER,
        tags::NOTE,
        tags::NULLIFIER,
        tags::VIEW,
        tags::CALL,
    ];
    assert_eq!(all, [1, 2, 3, 4, 5]);
}
