//! `open_handshake` returns `{ channel, note }` to the recipient, the channel the
//! sender got, and nothing to the sender, another account or bytes that are not one.

use orbinum_wasm::api;
use serde_json::json;

use crate::support::{note, parse, ALICE, BOB};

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
    assert_eq!(
        parse(&api::open_handshake(&BOB, 1, &memo).unwrap().unwrap()),
        json!({ "channel": sealed["channel"], "note": parse(&note("31")) })
    );
    assert_eq!(api::open_handshake(&BOB, 0, &memo).unwrap(), None);
    assert_eq!(api::open_handshake(&ALICE, 0, &memo).unwrap(), None);
    assert_eq!(api::open_handshake(&BOB, 1, &memo[1..]).unwrap(), None);
}
