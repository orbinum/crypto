//! `to_json` is crate-private: what the memo functions return is compact JSON, its
//! fields in their declared order.

use orbinum_wasm::api;

use crate::support::{note, parse, ALICE, BOB};

#[test]
fn compact_json_in_field_order() {
    let tags = api::channel_tags(&"66".repeat(32), 0, 2).unwrap();
    assert!(tags.starts_with("[\"") && !tags.contains(' '));
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let sealed = api::seal_handshake(
        &ALICE,
        0,
        0,
        bob["address"].as_str().unwrap(),
        bob["bundle"].as_str().unwrap(),
        &note("1"),
    )
    .unwrap();
    assert!(sealed.starts_with("{\"memo\":\""));
    assert!(sealed.contains("\",\"channel\":\""));
    assert!(!sealed.contains(' '));
}
