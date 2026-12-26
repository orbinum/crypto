//! Any bytes as the proof of an honest 2 → 2 transfer statement: the verifier returns, never
//! panics, and accepts only the honest proof itself (threat model W2, W7, I1).

#![no_main]

use libfuzzer_sys::fuzz_target;
use orbinum_fuzz::fixtures::{transfer_case, CHAIN};

fuzz_target!(|data: &[u8]| {
    let case = transfer_case();
    if case.verifier.verify(&case.statement, &CHAIN, data).is_ok() {
        assert_eq!(data, case.proof.as_slice(), "a changed proof verifies");
    }
});
