//! Any bytes as the proof of an honest unshield statement, plain or call: the verifier
//! returns, never panics, and accepts only the honest proof itself. A mutated proof that
//! still verifies is a second encoding or a forgery (threat model W2, W7, I1).

#![no_main]

use libfuzzer_sys::fuzz_target;
use orbinum_fuzz::fixtures::{unshield_case, CHAIN};

fuzz_target!(|data: &[u8]| {
    let case = unshield_case();
    for (statement, proof) in [&case.plain, &case.call] {
        if case.verifier.verify(statement, &CHAIN, data).is_ok() {
            assert_eq!(data, proof.as_slice(), "a changed proof verifies");
        }
    }
});
