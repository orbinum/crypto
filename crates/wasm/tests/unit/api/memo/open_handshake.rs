//! `open_handshake` returns `{ channel, note }` to the recipient, the channel the
//! sender got, under its leaf's commitment, and nothing to the sender, another account,
//! under another commitment, for bytes that are not one, or when its note does not
//! commit to that leaf.

use orbinum_wasm::api;
use serde_json::json;

use super::forged_handshake::forged_handshake;
use crate::support::{cm, note, parse, ALICE, BOB};

#[test]
fn the_recipient_opens_it_and_only_the_recipient() {
    let bob = parse(&api::account_address(&BOB, 1).unwrap());
    let sealed = parse(
        &api::seal_handshake(
            &ALICE,
            0,
            0,
            bob["address"].as_str().unwrap(),
            bob["bundle"].as_str().unwrap(),
            &note("31"),
        )
        .unwrap(),
    );
    let memo = hex::decode(sealed["memo"].as_str().unwrap()).unwrap();
    let leaf = cm(bob["owner"].as_str().unwrap(), "31");
    assert_eq!(
        parse(&api::open_handshake(&BOB, 1, &leaf, &memo).unwrap().unwrap()),
        json!({ "channel": sealed["channel"], "note": parse(&note("31")) })
    );
    assert_eq!(api::open_handshake(&BOB, 0, &leaf, &memo).unwrap(), None);
    assert_eq!(api::open_handshake(&ALICE, 0, &leaf, &memo).unwrap(), None);
    assert_eq!(
        api::open_handshake(&BOB, 1, &leaf, &memo[1..]).unwrap(),
        None
    );
    let other = cm(bob["owner"].as_str().unwrap(), "32");
    assert_eq!(api::open_handshake(&BOB, 1, &other, &memo).unwrap(), None);
}

#[test]
fn a_note_that_does_not_commit_to_its_leaf_is_not_returned() {
    let bob = parse(&api::account_address(&BOB, 1).unwrap());
    let leaf = cm(bob["owner"].as_str().unwrap(), "31");
    let memo = forged_handshake(ALICE, 0, 0, bob["bundle"].as_str().unwrap(), &leaf, 9_999);
    assert_eq!(api::open_handshake(&BOB, 1, &leaf, &memo).unwrap(), None);
}
