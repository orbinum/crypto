//! `note_cm` is crate-private: seen through the sealers, the commitment a memo is bound
//! to is `noteCommitment` of the note and its owner: a tagged memo and a handshake each
//! open under exactly that commitment, for every value, asset and owner tried, and
//! under the commitment of no neighbouring note.

use orbinum_wasm::api;
use serde_json::json;

use crate::support::{hex48, parse, ALICE, BOB};

fn note(value: u128, asset: u32) -> String {
    json!({ "value": value.to_string(), "asset": asset, "blinding": "22".repeat(48) }).to_string()
}

fn cm(value: u128, asset: u32, owner: &str) -> String {
    api::note_commitment(&value.to_string(), asset, owner, &"22".repeat(48)).unwrap()
}

#[test]
fn a_tagged_memo_is_bound_to_the_notes_commitment() {
    let ck = "aa".repeat(32);
    for (value, asset, owner) in [(1, 0, hex48(1)), (u128::MAX, 7, hex48(2)), (0, 3, hex48(3))] {
        let memo = api::seal_tagged(&ck, 1, &owner, &note(value, asset)).unwrap();
        assert!(api::open_tagged(&ck, 1, &cm(value, asset, &owner), &memo)
            .unwrap()
            .is_some());
        for other in [
            cm(value.wrapping_add(1), asset, &owner),
            cm(value, asset + 1, &owner),
            cm(value, asset, &hex48(9)),
        ] {
            assert!(api::open_tagged(&ck, 1, &other, &memo).unwrap().is_none());
        }
    }
}

#[test]
fn a_handshake_is_bound_to_the_notes_commitment_to_the_bundles_owner() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let owner = bob["owner"].as_str().unwrap();
    let sealed = parse(
        &api::seal_handshake(
            &ALICE,
            0,
            0,
            bob["address"].as_str().unwrap(),
            bob["bundle"].as_str().unwrap(),
            &note(5, 2),
        )
        .unwrap(),
    );
    let memo = hex::decode(sealed["memo"].as_str().unwrap()).unwrap();
    assert!(api::open_handshake(&BOB, 0, &cm(5, 2, owner), &memo)
        .unwrap()
        .is_some());
    assert!(api::open_handshake(&BOB, 0, &cm(5, 2, &hex48(9)), &memo)
        .unwrap()
        .is_none());
}
