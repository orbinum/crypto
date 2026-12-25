//! Transfers through the JSON surface, one per shape. A transfer statement is not an
//! unshield one, and a statement relabelled to another shape is refused.
//!
//! `transfer_round_trip`: a 2 → 2 transfer with a fee, refused by the unshield
//! verifier.
//!
//! `transfer_of_four_round_trip`: a 4 → 4 transfer: three payments and change, one
//! input real and three dummies. Its statement names the 4 → 4 AIR, and relabelled
//! as 2 → 2 it is refused; a 3 → 3 witness is refused before proving.
//!
//! `transfer_of_eight_round_trip`: an 8 → 8 transfer, one input real and seven dummies:
//! its statement names the 8 → 8 AIR, carries eight of each digest, and relabelled as
//! 4 → 4 it is refused.

use orbinum_wasm::api;
use serde_json::json;

use crate::support::CHAIN;
use crate::support::{hex48, path, transfer_witness};

#[test]
fn transfer_round_trip() {
    let sk = api::spending_key(&[3u8; 32], 1).unwrap();
    let owner = api::owner(&sk).unwrap();
    let w = json!({
        "inputs": [
            { "value": "70", "sk": sk, "blinding": hex48(1), "path": path(), "tree": 2 },
            { "value": "0", "sk": sk, "blinding": hex48(2), "path": path(), "tree": 2 },
        ],
        "outputs": [
            { "value": "50", "owner": owner, "blinding": hex48(3) },
            { "value": "15", "owner": owner, "blinding": hex48(4) },
        ],
        "asset": 0,
        "fee": "5",
        "memoHash": hex::encode([1u8; 32]),
    });
    let (statement, proof) = api::prove_transfer(&w.to_string(), CHAIN, &[2u8; 64]).unwrap();
    api::verify_transfer(&statement, CHAIN, &proof).unwrap();
    assert!(api::verify_unshield(&statement, CHAIN, &proof).is_err());
    let s: serde_json::Value = serde_json::from_str(&statement).unwrap();
    assert_eq!(s["air"], json!("orbinum/transfer/v2-n2"));
}

#[test]
fn transfer_of_four_round_trip() {
    let sk = api::spending_key(&[3u8; 32], 1).unwrap();
    let owner = api::owner(&sk).unwrap();
    let inputs: Vec<_> = (0..4)
        .map(|i| json!({ "value": if i == 0 { "100" } else { "0" }, "sk": sk, "blinding": hex48(i + 1), "path": path(), "tree": 2 }))
        .collect();
    let outputs: Vec<_> = [40, 30, 20, 9]
        .iter()
        .enumerate()
        .map(|(j, v)| json!({ "value": v.to_string(), "owner": owner, "blinding": hex48(j as u8 + 10) }))
        .collect();
    let w = json!({
        "inputs": inputs,
        "outputs": outputs,
        "asset": 0,
        "fee": "1",
        "memoHash": hex::encode([2u8; 32]),
    });
    let (statement, proof) = api::prove_transfer(&w.to_string(), CHAIN, &[4u8; 64]).unwrap();
    api::verify_transfer(&statement, CHAIN, &proof).unwrap();
    let mut s: serde_json::Value = serde_json::from_str(&statement).unwrap();
    assert_eq!(s["air"], json!("orbinum/transfer/v2-n4"));
    s["air"] = json!("orbinum/transfer/v2-n2");
    assert!(api::verify_transfer(&s.to_string(), CHAIN, &proof).is_err());

    let mut three = w.clone();
    three["inputs"].as_array_mut().unwrap().pop();
    three["outputs"].as_array_mut().unwrap().pop();
    assert!(api::prove_transfer(&three.to_string(), CHAIN, &[4u8; 64])
        .unwrap_err()
        .0
        .contains("3 → 3"));
}

#[test]
fn transfer_of_eight_round_trip() {
    let w = transfer_witness(8);
    let (statement, proof) = api::prove_transfer(&w.to_string(), CHAIN, &[8u8; 64]).unwrap();
    api::verify_transfer(&statement, CHAIN, &proof).unwrap();
    let mut s: serde_json::Value = serde_json::from_str(&statement).unwrap();
    assert_eq!(s["air"], json!("orbinum/transfer/v2-n8"));
    for field in ["roots", "nullifiers", "commitments"] {
        assert_eq!(s[field].as_array().unwrap().len(), 8, "{field}");
    }
    s["air"] = json!("orbinum/transfer/v2-n4");
    assert!(api::verify_transfer(&s.to_string(), CHAIN, &proof).is_err());
}
