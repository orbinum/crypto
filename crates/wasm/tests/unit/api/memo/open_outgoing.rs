//! `open_outgoing` returns `{ channel, owner, note }` to the sender at the index it
//! sealed with: the channel, the recipient's owner and the note; nothing at another
//! index, under another commitment, to anyone else, or when its note does not commit
//! to that leaf under the recipient's owner.

use orbinum_wasm::api;
use serde_json::json;

use super::forged_handshake::forged_handshake;
use crate::support::{cm, note, parse, ALICE, BOB};

#[test]
fn the_sender_recovers_it_at_its_index_only() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let sealed = parse(
        &api::seal_handshake(
            &ALICE,
            2,
            4,
            bob["address"].as_str().unwrap(),
            bob["bundle"].as_str().unwrap(),
            &note("12"),
        )
        .unwrap(),
    );
    let memo = hex::decode(sealed["memo"].as_str().unwrap()).unwrap();
    let leaf = cm(bob["owner"].as_str().unwrap(), "12");
    assert_eq!(
        parse(
            &api::open_outgoing(&ALICE, 2, 4, &leaf, &memo)
                .unwrap()
                .unwrap()
        ),
        json!({
            "channel": sealed["channel"],
            "owner": bob["owner"],
            "note": parse(&note("12")),
        })
    );
    assert_eq!(
        api::open_outgoing(&ALICE, 2, 5, &leaf, &memo).unwrap(),
        None
    );
    assert_eq!(
        api::open_outgoing(&ALICE, 0, 4, &leaf, &memo).unwrap(),
        None
    );
    assert_eq!(api::open_outgoing(&BOB, 0, 4, &leaf, &memo).unwrap(), None);
    let other = cm(bob["owner"].as_str().unwrap(), "13");
    assert_eq!(
        api::open_outgoing(&ALICE, 2, 4, &other, &memo).unwrap(),
        None
    );
}

#[test]
fn a_note_that_does_not_commit_to_its_leaf_is_not_recovered() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let leaf = cm(bob["owner"].as_str().unwrap(), "12");
    let memo = forged_handshake(ALICE, 2, 4, bob["bundle"].as_str().unwrap(), &leaf, 9_999);
    assert_eq!(
        api::open_outgoing(&ALICE, 2, 4, &leaf, &memo).unwrap(),
        None
    );
}
