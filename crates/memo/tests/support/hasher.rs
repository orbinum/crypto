//! `hasher`: one Poseidon1 `Hasher`, built once: building one computes the permutation's
//! round constants, which costs far more than the hashes a test makes.

use std::sync::OnceLock;

use orbinum_primitives::Hasher;

pub fn hasher() -> &'static Hasher {
    static HASHER: OnceLock<Hasher> = OnceLock::new();
    HASHER.get_or_init(Hasher::new)
}
