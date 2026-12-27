//! `verify_transfer` refuses a statement that is not JSON, and bytes that are not a
//! proof of a well-formed statement, with the verifier's error.

use orbinum_wasm::api::{self, TransferStatementJson};

use crate::support::hex48;
use crate::support::CHAIN;

#[test]
fn a_statement_that_is_not_json_is_refused() {
    let e = api::verify_transfer("{", CHAIN, &[]).unwrap_err();
    assert!(e.0.starts_with("statement: malformed JSON ("), "{}", e.0);
}

#[test]
fn bytes_that_are_not_a_proof_are_refused() {
    let s = TransferStatementJson {
        air: "orbinum/transfer/v2-n2".into(),
        roots: vec![hex48(1); 2],
        trees: vec![0; 2],
        nullifiers: vec![hex48(2), hex48(3)],
        commitments: vec![hex48(4), hex48(5)],
        asset: 0,
        fee: "1".into(),
        memo_hash: "05".repeat(32),
    };
    let e =
        api::verify_transfer(&serde_json::to_string(&s).unwrap(), CHAIN, &[1, 2, 3]).unwrap_err();
    assert!(e.0.starts_with("verify: "), "{}", e.0);
}
