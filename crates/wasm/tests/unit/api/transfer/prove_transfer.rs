//! `prove_transfer` refuses a witness that is not JSON, and one whose values do not
//! balance before any proof is made, with the AIR's witness error.

use orbinum_wasm::api::{self, Error};
use serde_json::json;

use crate::support::transfer_witness;
use crate::support::CHAIN;

#[test]
fn a_witness_that_is_not_json_is_refused() {
    let e = api::prove_transfer("7", CHAIN, &[0u8; 64]).unwrap_err();
    assert!(e.0.starts_with("witness: malformed JSON (Data)"), "{}", e.0);
}

#[test]
fn a_witness_that_does_not_conserve_value_is_refused() {
    let mut w = transfer_witness(2);
    w["fee"] = json!("2");
    assert_eq!(
        api::prove_transfer(&w.to_string(), CHAIN, &[0u8; 64]),
        Err(Error("prove: Witness(ValueNotConserved)".into()))
    );
}
