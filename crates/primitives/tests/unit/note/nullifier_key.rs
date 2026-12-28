//! `nullifier_key` is deterministic, differs for distinct keys, and is the spending
//! key's own domain: not its owner, its view key, nor the key itself.

use orbinum_primitives::{call, note, Hasher};

use crate::support::Rng;

#[test]
fn deterministic_and_distinct_per_key() {
    let h = Hasher::new();
    let mut rng = Rng(1100);
    let (a, b) = (rng.digest(), rng.digest());
    assert_eq!(note::nullifier_key(&h, &a), note::nullifier_key(&h, &a));
    assert_ne!(note::nullifier_key(&h, &a), note::nullifier_key(&h, &b));
}

#[test]
fn separated_from_other_domains() {
    let h = Hasher::new();
    let sk = Rng(1101).digest();
    let nk = note::nullifier_key(&h, &sk);
    assert_ne!(nk, sk);
    assert_ne!(nk, note::owner(&h, &sk));
    assert_ne!(nk, call::view_key(&h, &sk));
}
