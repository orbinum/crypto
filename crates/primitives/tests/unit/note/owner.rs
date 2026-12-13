//! `owner` is deterministic, differs for distinct keys, and is not the key's view key
//! nor the plain compression of a zero block with it.

use orbinum_primitives::{call, note, Hasher, DIGEST_ELEMS, F};
use p3_field::PrimeCharacteristicRing;

use crate::support::Rng;

#[test]
fn deterministic_and_distinct_per_key() {
    let h = Hasher::new();
    let mut rng = Rng(600);
    let (a, b) = (rng.digest(), rng.digest());
    assert_eq!(note::owner(&h, &a), note::owner(&h, &a));
    assert_ne!(note::owner(&h, &a), note::owner(&h, &b));
}

#[test]
fn separated_from_other_domains() {
    let h = Hasher::new();
    let sk = Rng(601).digest();
    let owner = note::owner(&h, &sk);
    assert_ne!(owner, call::view_key(&h, &sk));
    assert_ne!(owner, h.compress(&[F::ZERO; DIGEST_ELEMS], &sk));
}
