//! `call_block`: `[CALL, index, 0…]` is the primitives' call block for a canonical
//! index, and a view key compressed with it is the call digest.

use orbinum_air::common::call_block;
use orbinum_primitives::{call, Hasher, F};
use p3_field::{PrimeCharacteristicRing, PrimeField32};

use crate::support::digest;

#[test]
fn it_is_the_primitives_call_block() {
    for index in [0, 1, 7, F::ORDER_U32 - 1] {
        assert_eq!(
            call_block(F::from_u32(index)),
            call::call_block(index).unwrap()
        );
    }
}

#[test]
fn the_view_key_compressed_with_it_is_the_call_digest() {
    let h = Hasher::new();
    let view = call::view_key(&h, &digest(3));
    assert_eq!(
        h.compress(&view, &call_block(F::from_u32(5))),
        call::call_digest(&h, &view, 5).unwrap()
    );
}
