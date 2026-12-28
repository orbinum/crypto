//! Any bytes as the proof of an honest transfer statement of each shape (2 → 2, 4 → 4,
//! 8 → 8): the verifier returns, never panics, and accepts only that shape's honest proof
//! itself, so no proof of one shape verifies another's statement (threat model W2, W7, I1).

#![no_main]

use libfuzzer_sys::fuzz_target;
use orbinum_fuzz::fixtures::{transfer_case, CHAIN};

fuzz_target!(|data: &[u8]| {
    let case = transfer_case();
    for (statement, proof) in &case.shapes {
        if case.verifier.verify(statement, &CHAIN, data).is_ok() {
            assert_eq!(data, proof.as_slice(), "a changed proof verifies");
        }
    }
});
