//! `view_key` is deterministic, distinct per key and apart from the owner of the key.

use orbinum_primitives::{call, note, Hasher};

use crate::support::Rng;

#[test]
fn deterministic_distinct_and_not_the_owner() {
    let h = Hasher::new();
    let mut rng = Rng(1100);
    let (a, b) = (rng.digest(), rng.digest());
    assert_eq!(call::view_key(&h, &a), call::view_key(&h, &a));
    assert_ne!(call::view_key(&h, &a), call::view_key(&h, &b));
    assert_ne!(call::view_key(&h, &a), note::owner(&h, &a));
}
