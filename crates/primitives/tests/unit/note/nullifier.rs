//! `nullifier` is the same every time for one note and nullifier key, and changes
//! with either the commitment or the key.

use orbinum_primitives::{note, Hasher};

use crate::support::Rng;

#[test]
fn deterministic() {
    let h = Hasher::new();
    let mut rng = Rng(1000);
    let (cm, nk) = (rng.digest(), rng.digest());
    assert_eq!(note::nullifier(&h, &cm, &nk), note::nullifier(&h, &cm, &nk));
}

#[test]
fn bound_to_the_note_and_to_the_key() {
    let h = Hasher::new();
    let mut rng = Rng(1001);
    let (cm, nk, other) = (rng.digest(), rng.digest(), rng.digest());
    let nf = note::nullifier(&h, &cm, &nk);
    assert_ne!(note::nullifier(&h, &other, &nk), nf);
    assert_ne!(note::nullifier(&h, &cm, &other), nf);
    assert_ne!(nf, h.compress(&cm, &nk));
}
