//! `hasher`: one Poseidon1 hasher per process; building one per input would cost more than
//! the checks it runs.

use std::sync::OnceLock;

use orbinum_primitives::Hasher;

pub fn hasher() -> &'static Hasher {
    static HASHER: OnceLock<Hasher> = OnceLock::new();
    HASHER.get_or_init(Hasher::new)
}
