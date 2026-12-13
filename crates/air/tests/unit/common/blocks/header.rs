//! `header`: from a value's limbs and an asset it is the primitives' note header
//! `[NOTE, v0..v4, asset, 0…]`.

use orbinum_air::common::header;
use orbinum_primitives::value::limbs;
use orbinum_primitives::{note, tags, DIGEST_ELEMS as DIGEST, F};
use p3_field::PrimeCharacteristicRing;

#[test]
fn it_is_the_primitives_note_header() {
    for (value, asset) in [(0u128, 0u32), (1, 7), (u128::MAX, 3), (1 << 100, 0)] {
        assert_eq!(
            header(&limbs(value), F::from_u32(asset)),
            note::header(value, asset).unwrap()
        );
    }
}

#[test]
fn it_is_the_tag_the_limbs_the_asset_and_zeros() {
    let l = limbs(123_456_789_012_345);
    let h = header(&l, F::from_u32(9));
    assert_eq!(h[0], F::from_u32(tags::NOTE));
    assert_eq!(h[1..6], l);
    assert_eq!(h[6], F::from_u32(9));
    assert_eq!(h[7..DIGEST], [F::ZERO; DIGEST - 7]);
}
