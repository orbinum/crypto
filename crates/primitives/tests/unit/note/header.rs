//! `header` lays out `[NOTE, v0..v4, asset, 0…]`, accepts every canonical asset id
//! and refuses one at or above p.

use orbinum_primitives::value::limbs;
use orbinum_primitives::{note, tags, Error, DIGEST_ELEMS, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

#[test]
fn the_layout() {
    let value = 0x1234_5678_9abc_def0_1122_3344_5566_7788u128;
    let h = note::header(value, 9).unwrap();
    assert_eq!(h[0], F::from_u32(tags::NOTE));
    assert_eq!(h[1..6], limbs(value));
    assert_eq!(h[6], F::from_u32(9));
    assert_eq!(h[7..], [F::ZERO; DIGEST_ELEMS - 7]);
}

#[test]
fn the_largest_canonical_asset_is_accepted() {
    let h = note::header(1, F::ORDER_U32 - 1).unwrap();
    assert_eq!(h[6], F::NEG_ONE);
}

#[test]
fn assets_at_or_above_p_are_refused() {
    for asset in [F::ORDER_U32, F::ORDER_U32 + 1, u32::MAX] {
        assert_eq!(note::header(1, asset), Err(Error::AssetOutOfRange));
    }
}
