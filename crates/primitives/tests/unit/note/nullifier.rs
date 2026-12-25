//! `nullifier` is the same every time for one note, position and nullifier key, and
//! changes with any of them: two leaves with one commitment have two nullifiers.

use orbinum_primitives::{note, Hasher};

use crate::support::Rng;

#[test]
fn deterministic() {
    let h = Hasher::new();
    let mut rng = Rng(1000);
    let (cm, nk) = (rng.digest(), rng.digest());
    assert_eq!(
        note::nullifier(&h, &cm, 7, &nk),
        note::nullifier(&h, &cm, 7, &nk)
    );
}

#[test]
fn bound_to_the_note_its_position_and_the_key() {
    let h = Hasher::new();
    let mut rng = Rng(1001);
    let (cm, nk, other) = (rng.digest(), rng.digest(), rng.digest());
    let nf = note::nullifier(&h, &cm, 3, &nk);
    assert_ne!(note::nullifier(&h, &other, 3, &nk), nf);
    assert_ne!(note::nullifier(&h, &cm, 3, &other), nf);
    assert_ne!(note::nullifier(&h, &cm, 4, &nk), nf);
    assert_ne!(nf, h.compress(&cm, &nk));
}
