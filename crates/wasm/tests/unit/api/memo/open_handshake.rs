//! `open_handshake` returns `{ channel, note }` to the recipient, the channel the
//! sender got, under its leaf's commitment, and nothing to the sender, another account,
//! under another commitment, for bytes that are not one, or when its note does not
//! commit to that leaf under the recipient's owner.
//!
//! `swapped_owner_handshake`: what a dishonest sender seals: a handshake to the
//! recipient's X-Wing key but bound to the note's commitment to another owner, `leaf`
//! (in hex) the commitment it is bound to. The recipient's key opens it under `leaf`,
//! and the note does not commit to `leaf` under the recipient's owner.

use orbinum_keys::address::Bundle;
use orbinum_keys::derive::WalletRoot;
use orbinum_memo::{handshake, NotePlaintext};
use orbinum_primitives::{digest_from_bytes, Hasher};
use orbinum_wasm::api;
use serde_json::json;

use crate::support::{cm, hex48, note, parse, ALICE, BOB};

fn swapped_owner_handshake(bundle_hex: &str, value: u128) -> (Vec<u8>, String) {
    let bundle = Bundle::from_bytes(&hex::decode(bundle_hex).unwrap()).unwrap();
    let other = hex48(7);
    let swapped = Bundle {
        owner: digest_from_bytes(&hex::decode(&other).unwrap().try_into().unwrap()).unwrap(),
        kem: bundle.kem,
    };
    let plain = NotePlaintext {
        value,
        asset: 0,
        blinding: [0x11; 48],
    };
    let (memo, _) = handshake::seal(
        &Hasher::new(),
        &WalletRoot::from_bytes(ALICE),
        0,
        0,
        &swapped,
        &plain,
    )
    .unwrap();
    (memo.to_vec(), cm(&other, &value.to_string()))
}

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
    let (memo, leaf) = swapped_owner_handshake(bob["bundle"].as_str().unwrap(), 31);
    let leaf_bytes: [u8; 48] = hex::decode(&leaf).unwrap().try_into().unwrap();
    let sk = WalletRoot::from_bytes(BOB).kem_key(1);
    assert!(handshake::open(&sk, &leaf_bytes, &memo).is_some());
    assert_eq!(api::open_handshake(&BOB, 1, &leaf, &memo).unwrap(), None);
}
