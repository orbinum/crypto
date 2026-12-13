//! Memos through the JSON surface: a self note and a payment, sealed and opened as the
//! wallet SDK will, and a bundle that does not hash to its address refused.
//!
//! `a_handshake_then_tagged_memos_between_two_wallets`: Alice opens a channel to Bob
//! with a handshake; her next notes are tagged memos along it, which Bob finds among
//! his window of the channel's tags and opens at their index, and which no other
//! channel opens; Alice recovers the channel from her root alone.

use orbinum_wasm::api;

use crate::support::{note, parse, ALICE, BOB};

#[test]
fn a_self_note_opens_at_its_index_and_its_tag_is_the_window_entry() {
    let ck = api::self_channel(&ALICE, 0).unwrap();
    let memo = api::seal_tagged(&ck, 2, &note("5")).unwrap();
    assert_eq!(api::memo_format(&memo).as_deref(), Some("tagged"));
    let tags: Vec<String> = serde_json::from_str(&api::channel_tags(&ck, 0, 4).unwrap()).unwrap();
    assert_eq!(api::memo_tag(&memo).as_ref(), Some(&tags[2]));
    assert_eq!(
        parse(&api::open_tagged(&ck, 2, &memo).unwrap().unwrap())["value"],
        "5"
    );
    assert!(api::open_tagged(&ck, 3, &memo).unwrap().is_none());
    assert!(api::channel_tags(&ck, 0, 5000).is_err());
}

#[test]
fn a_payment_reaches_its_recipient_and_the_sender_recovers_it() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let sealed = parse(
        &api::seal_handshake(
            &ALICE,
            0,
            0,
            bob["address"].as_str().unwrap(),
            bob["bundle"].as_str().unwrap(),
            &note("700"),
        )
        .unwrap(),
    );
    let memo = hex::decode(sealed["memo"].as_str().unwrap()).unwrap();
    assert_eq!(api::memo_format(&memo).as_deref(), Some("handshake"));
    let opened = parse(&api::open_handshake(&BOB, 0, &memo).unwrap().unwrap());
    assert_eq!(opened["channel"], sealed["channel"]);
    assert_eq!(opened["note"]["value"], "700");
    assert!(api::open_handshake(&ALICE, 0, &memo).unwrap().is_none());
    let sent = parse(&api::open_outgoing(&ALICE, 0, 0, &memo).unwrap().unwrap());
    assert_eq!(sent["owner"], bob["owner"]);
    assert_eq!(sent["note"]["value"], "700");
    assert!(api::open_outgoing(&ALICE, 0, 1, &memo).unwrap().is_none());
}

#[test]
fn a_bundle_that_is_not_the_address_is_refused() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let mallory = parse(&api::account_address(&[3; 32], 0).unwrap());
    let err = api::seal_handshake(
        &ALICE,
        0,
        0,
        bob["address"].as_str().unwrap(),
        mallory["bundle"].as_str().unwrap(),
        &note("1"),
    )
    .unwrap_err();
    assert!(err.0.contains("does not hash to the address"));
    let bad_note =
        serde_json::json!({ "value": "1", "asset": 0, "blinding": "ff".repeat(48) }).to_string();
    assert!(api::seal_tagged(&api::self_channel(&ALICE, 0).unwrap(), 1, &bad_note).is_err());
}

#[test]
fn a_handshake_then_tagged_memos_between_two_wallets() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let sealed = parse(
        &api::seal_handshake(
            &ALICE,
            0,
            5,
            bob["address"].as_str().unwrap(),
            bob["bundle"].as_str().unwrap(),
            &note("10"),
        )
        .unwrap(),
    );
    let memo = hex::decode(sealed["memo"].as_str().unwrap()).unwrap();
    let opened = parse(&api::open_handshake(&BOB, 0, &memo).unwrap().unwrap());
    let alice_channel = sealed["channel"].as_str().unwrap();
    let bob_channel = opened["channel"].as_str().unwrap();
    assert_eq!(alice_channel, bob_channel);
    assert_eq!(opened["note"]["value"], "10");

    let values = ["20", "30", "40"];
    let memos: Vec<Vec<u8>> = values
        .iter()
        .zip(1u32..)
        .map(|(v, n)| api::seal_tagged(alice_channel, n, &note(v)).unwrap())
        .collect();
    let window: Vec<String> =
        serde_json::from_str(&api::channel_tags(bob_channel, 0, 16).unwrap()).unwrap();
    for (m, v) in memos.iter().zip(values) {
        assert_eq!(api::memo_format(m).as_deref(), Some("tagged"));
        let tag = api::memo_tag(m).unwrap();
        let n = window.iter().position(|t| *t == tag).unwrap() as u32;
        assert_eq!(
            parse(&api::open_tagged(bob_channel, n, m).unwrap().unwrap())["value"],
            v
        );
        let own = api::self_channel(&BOB, 0).unwrap();
        assert!(api::open_tagged(&own, n, m).unwrap().is_none());
    }
    assert_eq!(
        window
            .iter()
            .position(|t| *t == api::memo_tag(&memos[0]).unwrap()),
        Some(1)
    );

    let sent = parse(&api::open_outgoing(&ALICE, 0, 5, &memo).unwrap().unwrap());
    assert_eq!(sent["channel"], sealed["channel"]);
    assert_eq!(sent["owner"], bob["owner"]);
}
