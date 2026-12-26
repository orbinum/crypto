//! `unshield_case`: an honest unshield with change, and a call spend, each with its statement
//! and proof, and one `Verifier` for both.

use std::sync::OnceLock;

use orbinum_air::{samples, unshield};

use super::{CHAIN, ENTROPY};

pub struct UnshieldCase {
    pub plain: (unshield::UnshieldPublic, Vec<u8>),
    pub call: (unshield::UnshieldPublic, Vec<u8>),
    pub verifier: unshield::Verifier,
}

pub fn unshield_case() -> &'static UnshieldCase {
    static CASE: OnceLock<UnshieldCase> = OnceLock::new();
    CASE.get_or_init(|| UnshieldCase {
        plain: unshield::prove(&samples::unshield(600, 7), &CHAIN, &ENTROPY).expect("proves"),
        call: unshield::prove(&samples::unshield_call(600, 7, 3), &CHAIN, &ENTROPY)
            .expect("proves"),
        verifier: unshield::Verifier::new(),
    })
}
