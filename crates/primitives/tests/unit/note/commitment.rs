//! `commitment` from the owner and the blinding is the commitment from their hidden
//! owner, and refuses what that refuses.

use orbinum_primitives::{note, Error, Hasher, F};
use p3_field::PrimeField32;

use crate::support::Rng;

#[test]
fn equals_the_commitment_from_the_hidden_owner() {
    let h = Hasher::new();
    let mut rng = Rng(900);
    let (owner, blinding) = (rng.digest(), rng.digest());
    let value = rng.u128();
    let hidden = note::hidden_owner(&h, &owner, &blinding);
    assert_eq!(
        note::commitment(&h, value, 11, &owner, &blinding),
        note::commitment_from_hidden(&h, value, 11, &hidden)
    );
}

#[test]
fn the_blinding_binds() {
    let h = Hasher::new();
    let mut rng = Rng(901);
    let (owner, b1, b2) = (rng.digest(), rng.digest(), rng.digest());
    assert_ne!(
        note::commitment(&h, 1, 0, &owner, &b1),
        note::commitment(&h, 1, 0, &owner, &b2)
    );
}

#[test]
fn an_asset_above_p_is_refused() {
    let h = Hasher::new();
    let d = Rng(902).digest();
    assert_eq!(
        note::commitment(&h, 1, u32::MAX, &d, &d),
        Err(Error::AssetOutOfRange)
    );
    assert!(note::commitment(&h, 1, F::ORDER_U32 - 1, &d, &d).is_ok());
}
