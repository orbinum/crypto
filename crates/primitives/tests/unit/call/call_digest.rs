//! `call_digest` is `C(view, call_block(index))`, distinct per index and per view
//! key, and refuses what `call_block` refuses.

use orbinum_primitives::{call, Error, Hasher, F};
use p3_field::PrimeField32;

use crate::support::Rng;

#[test]
fn the_compression_of_view_and_call_block() {
    let h = Hasher::new();
    let view = Rng(1200).digest();
    assert_eq!(
        call::call_digest(&h, &view, 3),
        Ok(h.compress(&view, &call::call_block(3).unwrap()))
    );
}

#[test]
fn distinct_per_index_and_per_view_key() {
    let h = Hasher::new();
    let mut rng = Rng(1201);
    let (v1, v2) = (rng.digest(), rng.digest());
    let d = call::call_digest(&h, &v1, 0).unwrap();
    assert_ne!(call::call_digest(&h, &v1, 1).unwrap(), d);
    assert_ne!(call::call_digest(&h, &v2, 0).unwrap(), d);
}

#[test]
fn an_index_at_p_is_refused() {
    let h = Hasher::new();
    let view = Rng(1202).digest();
    assert_eq!(
        call::call_digest(&h, &view, F::ORDER_U32),
        Err(Error::CallIndexOutOfRange)
    );
}
