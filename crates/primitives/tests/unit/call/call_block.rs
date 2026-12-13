//! `call_block` lays out `[CALL, index, 0…]`, accepts every canonical index and
//! refuses one at or above p.

use orbinum_primitives::{call, tags, Error, DIGEST_ELEMS, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

#[test]
fn the_layout() {
    let b = call::call_block(77).unwrap();
    assert_eq!(b[0], F::from_u32(tags::CALL));
    assert_eq!(b[1], F::from_u32(77));
    assert_eq!(b[2..], [F::ZERO; DIGEST_ELEMS - 2]);
}

#[test]
fn the_largest_canonical_index_is_accepted() {
    assert_eq!(call::call_block(F::ORDER_U32 - 1).unwrap()[1], F::NEG_ONE);
}

#[test]
fn indices_at_or_above_p_are_refused() {
    for index in [F::ORDER_U32, F::ORDER_U32 + 1, u32::MAX] {
        assert_eq!(call::call_block(index), Err(Error::CallIndexOutOfRange));
    }
}
