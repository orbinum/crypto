//! `each` is crate-private: over the notes of a witness and the digests of a
//! statement, the first refusal is the one reported.

use orbinum_wasm::api::{self, Error, TransferStatementJson};
use serde_json::json;

use crate::support::CHAIN;
use crate::support::{hex48, transfer_witness};

#[test]
fn the_first_bad_note_is_reported() {
    let mut w = transfer_witness(2);
    w["inputs"][0]["value"] = json!("x");
    w["inputs"][1]["sk"] = json!("00");
    assert_eq!(
        api::prove_transfer(&w.to_string(), CHAIN, &[0u8; 64]),
        Err(Error(
            "input value: ParseIntError { kind: InvalidDigit }".into()
        ))
    );
}

#[test]
fn the_first_bad_digest_is_reported() {
    let s = TransferStatementJson {
        air: "orbinum/transfer/v2-n2".into(),
        roots: vec![hex48(1), "ff".repeat(48)],
        trees: vec![0; 2],
        nullifiers: vec![hex48(2); 2],
        commitments: vec![hex48(3); 2],
        asset: 0,
        fee: "1".into(),
        memo_hash: "05".repeat(32),
    };
    assert_eq!(
        api::verify_transfer(&serde_json::to_string(&s).unwrap(), CHAIN, &[]),
        Err(Error("root: NonCanonicalElement".into()))
    );
}
