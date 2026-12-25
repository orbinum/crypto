//! `tag_block`: a tag followed by zeros, the left half the owner and the nullifier key
//! hash; with the leaf's position after the tag (`nullifier_block`), the left half of
//! the nullifier's first compression.

use orbinum_air::common::{nullifier_block, tag_block};
use orbinum_primitives::{note, tags, Hasher, DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;

use crate::support::digest;

#[test]
fn it_is_the_tag_and_zeros() {
    let b = tag_block(tags::VIEW);
    assert_eq!(b[0], F::from_u32(tags::VIEW));
    assert_eq!(b[1..], [F::ZERO; DIGEST - 1]);
}

#[test]
fn the_owner_and_the_nullifier_hash_it() {
    let h = Hasher::new();
    let (sk, cm) = (digest(1), digest(2));
    assert_eq!(
        h.compress(&tag_block(tags::OWNER), &sk),
        note::owner(&h, &sk)
    );
    let nk = h.compress(&tag_block(tags::NULLIFIER_KEY), &sk);
    assert_eq!(nk, note::nullifier_key(&h, &sk));
    let u = h.compress(&nullifier_block(5, 2), &cm);
    assert_eq!(h.compress(&u, &nk), note::nullifier(&h, &cm, 2, 5, &nk));
}
