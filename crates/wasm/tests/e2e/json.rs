//! What the npm package sees: every function takes and returns JSON text.
//!
//! `statements_read_back_to_the_same_text`: the statement of a plain unshield (its
//! `call` null), of a call spend and of a transfer, read as the statement types and
//! written again, are the text the prover returned, and the verifier accepts that text.
//!
//! `every_json_output_has_its_fields`: the fields of `air_ids`, `account_address`,
//! `bound_output`, `seal_handshake`, `open_handshake`, `open_outgoing` and
//! `open_tagged`, exactly.

use orbinum_wasm::api::{self, TransferStatementJson, UnshieldStatementJson};
use serde_json::{json, Value};

use crate::support::CHAIN;
use crate::support::{cm, hex48, note, parse, transfer_witness, unshield_witness, ALICE, BOB};

fn keys(v: &Value) -> Vec<&str> {
    let mut k: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    k.sort_unstable();
    k
}

#[test]
fn statements_read_back_to_the_same_text() {
    let (plain, proof) =
        api::prove_unshield(&unshield_witness().to_string(), CHAIN, &[3u8; 64]).unwrap();
    let read: UnshieldStatementJson = serde_json::from_str(&plain).unwrap();
    assert_eq!(serde_json::to_string(&read).unwrap(), plain);
    assert_eq!(parse(&plain)["call"], Value::Null);
    api::verify_unshield(&serde_json::to_string(&read).unwrap(), CHAIN, &proof).unwrap();

    let mut w = unshield_witness();
    w["callIndex"] = json!(1);
    let (call, _) = api::prove_unshield(&w.to_string(), CHAIN, &[4u8; 64]).unwrap();
    let read: UnshieldStatementJson = serde_json::from_str(&call).unwrap();
    assert_eq!(serde_json::to_string(&read).unwrap(), call);
    assert!(parse(&call)["call"].is_string());

    let (transfer, proof) =
        api::prove_transfer(&transfer_witness(2).to_string(), CHAIN, &[5u8; 64]).unwrap();
    let read: TransferStatementJson = serde_json::from_str(&transfer).unwrap();
    assert_eq!(serde_json::to_string(&read).unwrap(), transfer);
    api::verify_transfer(&serde_json::to_string(&read).unwrap(), CHAIN, &proof).unwrap();
    assert_eq!(
        keys(&parse(&transfer)),
        [
            "air",
            "asset",
            "commitments",
            "fee",
            "memoHash",
            "nullifiers",
            "roots",
            "trees"
        ]
    );
    assert_eq!(
        keys(&parse(&plain)),
        [
            "air",
            "amount",
            "asset",
            "call",
            "changeCommitment",
            "fee",
            "memoHash",
            "nullifier",
            "recipient",
            "root",
            "tree"
        ]
    );
}

#[test]
fn every_json_output_has_its_fields() {
    assert_eq!(
        keys(&parse(&api::air_ids())),
        ["transfer", "unshield", "unshieldCall"]
    );
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    assert_eq!(keys(&bob), ["address", "bundle", "owner"]);
    assert_eq!(
        keys(&parse(&api::bound_output(&BOB, 0, 0).unwrap())),
        ["blinding", "hidden"]
    );
    let sealed = parse(
        &api::seal_handshake(
            &ALICE,
            0,
            0,
            bob["address"].as_str().unwrap(),
            bob["bundle"].as_str().unwrap(),
            &note("3"),
        )
        .unwrap(),
    );
    assert_eq!(keys(&sealed), ["channel", "memo"]);
    let memo = hex::decode(sealed["memo"].as_str().unwrap()).unwrap();
    let leaf = cm(bob["owner"].as_str().unwrap(), "3");
    let opened = parse(&api::open_handshake(&BOB, 0, &leaf, &memo).unwrap().unwrap());
    assert_eq!(keys(&opened), ["channel", "note"]);
    assert_eq!(keys(&opened["note"]), ["asset", "blinding", "value"]);
    let sent = parse(
        &api::open_outgoing(&ALICE, 0, 0, &leaf, &memo)
            .unwrap()
            .unwrap(),
    );
    assert_eq!(keys(&sent), ["channel", "note", "owner"]);
    let ck = opened["channel"].as_str().unwrap();
    let tagged = api::seal_tagged(ck, 1, &hex48(9), &note("4")).unwrap();
    let note_out = parse(
        &api::open_tagged(ck, 1, &cm(&hex48(9), "4"), &tagged)
            .unwrap()
            .unwrap(),
    );
    assert_eq!(note_out, parse(&note("4")));
}
