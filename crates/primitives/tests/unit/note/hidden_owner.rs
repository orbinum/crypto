//! `hidden_owner` is `C(owner, blinding)`: a new blinding hides the same owner anew.

use orbinum_primitives::{note, Hasher};

use crate::support::Rng;

#[test]
fn the_compression_of_owner_and_blinding() {
    let h = Hasher::new();
    let mut rng = Rng(700);
    let (owner, blinding) = (rng.digest(), rng.digest());
    assert_eq!(
        note::hidden_owner(&h, &owner, &blinding),
        h.compress(&owner, &blinding)
    );
}

#[test]
fn a_new_blinding_gives_a_new_hidden_owner() {
    let h = Hasher::new();
    let mut rng = Rng(701);
    let owner = rng.digest();
    let (b1, b2) = (rng.digest(), rng.digest());
    assert_ne!(
        note::hidden_owner(&h, &owner, &b1),
        note::hidden_owner(&h, &owner, &b2)
    );
    assert_ne!(note::hidden_owner(&h, &owner, &b1), owner);
}
