//! `shape` is crate-private: a witness or a statement of any count but 2 → 2, 4 → 4 or
//! 8 → 8 is refused with the counts it has.

use orbinum_wasm::api::{self, Error, TransferStatementJson};

use crate::support::CHAIN;
use crate::support::{hex48, transfer_witness};

fn statement(roots: usize, commitments: usize) -> String {
    serde_json::to_string(&TransferStatementJson {
        air: "orbinum/transfer/v2-n2".into(),
        roots: vec![hex48(1); roots],
        trees: vec![0; roots],
        nullifiers: vec![hex48(2); roots],
        commitments: vec![hex48(3); commitments],
        asset: 0,
        fee: "1".into(),
        memo_hash: "05".repeat(32),
    })
    .unwrap()
}

#[test]
fn a_witness_of_another_count_is_refused() {
    let mut w = transfer_witness(4);
    w["outputs"].as_array_mut().unwrap().pop();
    assert_eq!(
        api::prove_transfer(&w.to_string(), CHAIN, &[0u8; 64]),
        Err(Error(
            "a transfer is 2 → 2, 4 → 4 or 8 → 8, not 4 → 3".into()
        ))
    );
    let mut w = transfer_witness(2);
    w["inputs"].as_array_mut().unwrap().pop();
    w["outputs"].as_array_mut().unwrap().pop();
    assert_eq!(
        api::prove_transfer(&w.to_string(), CHAIN, &[0u8; 64]),
        Err(Error(
            "a transfer is 2 → 2, 4 → 4 or 8 → 8, not 1 → 1".into()
        ))
    );
}

#[test]
fn a_statement_of_another_count_is_refused() {
    assert_eq!(
        api::verify_transfer(&statement(3, 3), CHAIN, &[]),
        Err(Error(
            "a transfer is 2 → 2, 4 → 4 or 8 → 8, not 3 → 3".into()
        ))
    );
    assert_eq!(
        api::verify_transfer(&statement(2, 4), CHAIN, &[]),
        Err(Error(
            "a transfer is 2 → 2, 4 → 4 or 8 → 8, not 2 → 4".into()
        ))
    );
}
