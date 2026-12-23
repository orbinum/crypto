//! `hasher`: the module's one `Hasher`. Building one computes the permutation's
//! optimized round constants, which costs far more than the hashes a call makes,
//! so it is built once, on first use, and shared by every call after it.

use std::sync::OnceLock;

use orbinum_primitives::Hasher;

pub fn hasher() -> &'static Hasher {
    static HASHER: OnceLock<Hasher> = OnceLock::new();
    HASHER.get_or_init(Hasher::new)
}
