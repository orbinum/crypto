//! `Hasher` holds the permutation. Building it copies the round constants, so
//! build one and reuse it. Its `Debug` is written by hand: Plonky3's AVX2 and
//! AVX-512 layers (`-Ctarget-cpu` with those features) implement none.
//!
//! `permute`: the width-24 permutation. `compress`: `C(l, r)`, the permutation of
//! `l ‖ r` truncated to its first 12 elements.

use p3_field::PrimeCharacteristicRing;
use p3_poseidon1::Poseidon1;
use p3_symmetric::Permutation;

use super::constants::constants;
use super::params::WIDTH;
use super::perm::Perm;
use crate::digest::{Digest, DIGEST_ELEMS};
use crate::field::F;

#[derive(Clone)]
pub struct Hasher {
    perm: Perm,
}

impl core::fmt::Debug for Hasher {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Hasher(Poseidon1 KoalaBear, width 24)")
    }
}

impl Default for Hasher {
    fn default() -> Self {
        Self::new()
    }
}

impl Hasher {
    pub fn new() -> Self {
        Self {
            perm: Poseidon1::new(&constants()),
        }
    }

    pub fn permute(&self, state: [F; WIDTH]) -> [F; WIDTH] {
        self.perm.permute(state)
    }

    pub fn compress(&self, l: &Digest, r: &Digest) -> Digest {
        let mut state = [F::ZERO; WIDTH];
        state[..DIGEST_ELEMS].copy_from_slice(l);
        state[DIGEST_ELEMS..].copy_from_slice(r);
        let out = self.permute(state);
        out[..DIGEST_ELEMS].try_into().unwrap()
    }
}
