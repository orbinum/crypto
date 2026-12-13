//! `Hasher`: `compress(l, r)` is the permutation of `l ‖ r` truncated to 12 elements;
//! it is deterministic, depends on the order of its inputs, and the permutation moves
//! the zero state. `Default`, `Clone` and the hand-written `Debug` behave.

use orbinum_primitives::{Hasher, DIGEST_ELEMS, F, WIDTH};
use p3_field::PrimeCharacteristicRing;

use crate::support::Rng;

#[test]
fn compress_is_the_truncated_permutation() {
    let h = Hasher::new();
    let mut rng = Rng(400);
    let (l, r) = (rng.digest(), rng.digest());
    let mut state = [F::ZERO; WIDTH];
    state[..DIGEST_ELEMS].copy_from_slice(&l);
    state[DIGEST_ELEMS..].copy_from_slice(&r);
    assert_eq!(h.compress(&l, &r)[..], h.permute(state)[..DIGEST_ELEMS]);
}

#[test]
fn compress_is_deterministic_and_ordered() {
    let h = Hasher::new();
    let mut rng = Rng(401);
    let (l, r) = (rng.digest(), rng.digest());
    assert_eq!(h.compress(&l, &r), h.compress(&l, &r));
    assert_ne!(h.compress(&l, &r), h.compress(&r, &l));
}

#[test]
fn the_permutation_moves_the_zero_state() {
    let h = Hasher::new();
    assert_ne!(h.permute([F::ZERO; WIDTH]), [F::ZERO; WIDTH]);
}

#[test]
fn default_and_clone_are_the_same_hasher() {
    let h = Hasher::new();
    let state: [F; WIDTH] = core::array::from_fn(|i| F::from_u32(7 * i as u32));
    assert_eq!(Hasher::default().permute(state), h.permute(state));
    assert_eq!(h.clone().permute(state), h.permute(state));
}

#[test]
fn debug_names_the_instance() {
    assert_eq!(
        format!("{:?}", Hasher::new()),
        "Hasher(Poseidon1 KoalaBear, width 24)"
    );
}
