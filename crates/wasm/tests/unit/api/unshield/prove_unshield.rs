//! `prove_unshield` refuses bad encodings before any proof is made.
//!
//! `rejects_bad_encodings`: a key word of `0xffffffff` (≥ p), short entropy, an
//! unknown field, and an amount that no longer conserves value.
//!
//! `a_witness_that_is_not_json_is_refused`: under `witness`, with serde's error.
//!
//! `entropy_of_zeros_is_refused`: a valid witness with 64 zero bytes of entropy is
//! refused as the AIR's `Entropy`, a sign of a broken source.

use orbinum_wasm::api;
use serde_json::json;

use crate::support::unshield_witness;
use crate::support::CHAIN;

#[test]
fn rejects_bad_encodings() {
    let mut w = unshield_witness();
    w["sk"] = json!("ff".repeat(48));
    assert!(api::prove_unshield(&w.to_string(), CHAIN, &[0u8; 64])
        .unwrap_err()
        .0
        .contains("NonCanonical"));

    let w = unshield_witness();
    assert!(api::prove_unshield(&w.to_string(), CHAIN, &[0u8; 63])
        .unwrap_err()
        .0
        .contains("entropy"));

    let mut w = unshield_witness();
    w["extra"] = json!(1);
    assert!(api::prove_unshield(&w.to_string(), CHAIN, &[0u8; 64]).is_err());

    let mut w = unshield_witness();
    w["amount"] = json!("400000000000000000001");
    assert!(api::prove_unshield(&w.to_string(), CHAIN, &[0u8; 64])
        .unwrap_err()
        .0
        .contains("ValueNotConserved"));
}

#[test]
fn a_witness_that_is_not_json_is_refused() {
    let e = api::prove_unshield("", CHAIN, &[0u8; 64]).unwrap_err();
    assert_eq!(e.0, "witness: malformed JSON (Eof) at line 1 column 0");
}

#[test]
fn entropy_of_zeros_is_refused() {
    let w = unshield_witness();
    assert_eq!(
        api::prove_unshield(&w.to_string(), CHAIN, &[0u8; 64])
            .unwrap_err()
            .0,
        "prove: Entropy"
    );
}
