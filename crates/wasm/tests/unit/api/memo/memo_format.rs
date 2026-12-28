//! `memo_format` names the memo crate's format of a memo, and nothing for bytes that
//! are neither.

use orbinum_wasm::api;

use crate::support::{hex48, note, parse, ALICE, BOB};

#[test]
fn tagged_handshake_or_nothing() {
    let tagged = api::seal_tagged(&"77".repeat(32), 1, &hex48(9), &note("1")).unwrap();
    assert_eq!(api::memo_format(&tagged).as_deref(), Some("tagged"));
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let sealed = parse(
        &api::seal_handshake(
            &ALICE,
            0,
            0,
            bob["address"].as_str().unwrap(),
            bob["bundle"].as_str().unwrap(),
            &note("1"),
        )
        .unwrap(),
    );
    let handshake = hex::decode(sealed["memo"].as_str().unwrap()).unwrap();
    assert_eq!(api::memo_format(&handshake).as_deref(), Some("handshake"));
    assert_eq!(api::memo_format(&[]), None);
    assert_eq!(api::memo_format(&tagged[..tagged.len() - 1]), None);
    assert_eq!(api::memo_format(&[0u8; 101]), None);
}
