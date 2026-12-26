//! Any bytes through the proof decoder: it returns, never panics, and every proof it decodes
//! encodes back to the same bytes, so a proof has one encoding (threat model I1, W7).

#![no_main]

use libfuzzer_sys::fuzz_target;
use orbinum_air::common::proof::wire::{from_bytes, to_bytes};
use orbinum_air::config::Proof;

fuzz_target!(|data: &[u8]| {
    if let Ok(proof) = from_bytes::<Proof>(data) {
        let again = to_bytes(&proof).expect("a decoded proof encodes");
        assert_eq!(again, data, "two encodings of one proof");
    }
});
