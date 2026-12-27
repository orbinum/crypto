//! `unshield_case`: an honest unshield with change, and a call spend, each with its statement
//! and proof, and one `Verifier` for both. Both honest proofs are checked to verify when the
//! case is built, so a target that expects refusals cannot pass on a fixture that never
//! verified.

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
    CASE.get_or_init(|| {
        let case = UnshieldCase {
            plain: unshield::prove(&samples::unshield(600, 7), &CHAIN, &ENTROPY).expect("proves"),
            call: unshield::prove(&samples::unshield_call(600, 7, 3), &CHAIN, &ENTROPY)
                .expect("proves"),
            verifier: unshield::Verifier::new(),
        };
        for (s, p) in [&case.plain, &case.call] {
            assert!(
                case.verifier.verify(s, &CHAIN, p).is_ok(),
                "an honest proof verifies"
            );
        }
        case
    })
}
