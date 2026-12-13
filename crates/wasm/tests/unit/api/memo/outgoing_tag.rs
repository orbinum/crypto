//! `outgoing_tag` is the memo crate's tag of the account's `index`-th outgoing secret,
//! the one the handshake sealed at that index carries.

use orbinum_keys::derive::WalletRoot;
use orbinum_memo::layout::{HS_OUT_CT, HS_OUT_TAG};
use orbinum_memo::{account, handshake};
use orbinum_wasm::api;

use crate::support::{note, parse, ALICE, BOB};

#[test]
fn it_is_the_tag_of_the_outgoing_secret() {
    let secret = account::outgoing_secret(&WalletRoot::from_bytes(ALICE), 0, 7);
    assert_eq!(
        api::outgoing_tag(&ALICE, 0, 7).unwrap(),
        hex::encode(handshake::outgoing_tag(&secret))
    );
}

#[test]
fn the_handshake_at_that_index_carries_it() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let sealed = parse(
        &api::seal_handshake(
            &ALICE,
            0,
            7,
            bob["address"].as_str().unwrap(),
            bob["bundle"].as_str().unwrap(),
            &note("1"),
        )
        .unwrap(),
    );
    let memo = hex::decode(sealed["memo"].as_str().unwrap()).unwrap();
    assert_eq!(
        hex::encode(&memo[HS_OUT_TAG..HS_OUT_CT]),
        api::outgoing_tag(&ALICE, 0, 7).unwrap()
    );
    assert_ne!(
        api::outgoing_tag(&ALICE, 0, 7).unwrap(),
        api::outgoing_tag(&ALICE, 0, 8).unwrap()
    );
}
