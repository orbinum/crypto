//! `verify_unshield` refuses a statement that is not JSON, and bytes that are not a
//! proof of a well-formed statement, with the verifier's error.

use orbinum_air::unshield;
use orbinum_wasm::api::{self, UnshieldStatementJson};

use crate::support::hex48;

#[test]
fn a_statement_that_is_not_json_is_refused() {
    let e = api::verify_unshield("null", &[]).unwrap_err();
    assert!(e.0.starts_with("statement: Error("), "{}", e.0);
}

#[test]
fn bytes_that_are_not_a_proof_are_refused() {
    let s = UnshieldStatementJson {
        air: unshield::AIR_ID.into(),
        root: hex48(1),
        nullifier: hex48(2),
        amount: "4".into(),
        fee: "1".into(),
        asset: 0,
        change_commitment: None,
        recipient: "ab".repeat(32),
        memo_hash: "cd".repeat(32),
        call: None,
    };
    let e = api::verify_unshield(&serde_json::to_string(&s).unwrap(), &[1, 2, 3]).unwrap_err();
    assert!(e.0.starts_with("verify: "), "{}", e.0);
}
