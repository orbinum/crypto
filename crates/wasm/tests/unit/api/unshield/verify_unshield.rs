//! `verify_unshield` refuses a statement that is not JSON, a chain id that is not 32
//! bytes of hex, and bytes that are not a proof of a well-formed statement, with the
//! verifier's error.

use orbinum_air::unshield;
use orbinum_wasm::api::{self, UnshieldStatementJson};

use crate::support::hex48;
use crate::support::CHAIN;

#[test]
fn a_statement_that_is_not_json_is_refused() {
    let e = api::verify_unshield("null", CHAIN, &[]).unwrap_err();
    assert!(e.0.starts_with("statement: malformed JSON ("), "{}", e.0);
}

#[test]
fn a_chain_that_is_not_32_bytes_is_refused() {
    let s = serde_json::to_string(&statement()).unwrap();
    for chain in [
        "",
        "0xc4",
        "c4".repeat(33).as_str(),
        "zz".repeat(32).as_str(),
    ] {
        let e = api::verify_unshield(&s, chain, &[1, 2, 3]).unwrap_err();
        assert!(e.0.starts_with("chain: "), "{}", e.0);
    }
}

fn statement() -> UnshieldStatementJson {
    UnshieldStatementJson {
        air: unshield::AIR_ID.into(),
        root: hex48(1),
        tree: 0,
        nullifier: hex48(2),
        amount: "4".into(),
        fee: "1".into(),
        asset: 0,
        change_commitment: None,
        recipient: "ab".repeat(32),
        memo_hash: "cd".repeat(32),
        call: None,
    }
}

#[test]
fn bytes_that_are_not_a_proof_are_refused() {
    let s = statement();
    let e =
        api::verify_unshield(&serde_json::to_string(&s).unwrap(), CHAIN, &[1, 2, 3]).unwrap_err();
    assert!(e.0.starts_with("verify: "), "{}", e.0);
}
