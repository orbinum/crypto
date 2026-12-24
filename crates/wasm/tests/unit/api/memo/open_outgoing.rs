//! `open_outgoing` returns `{ channel, owner, note }` to the sender at the index it
//! sealed with: the channel, the recipient's owner and the note; nothing at another
//! index, under another commitment or to anyone else.

use orbinum_wasm::api;
use serde_json::json;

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
