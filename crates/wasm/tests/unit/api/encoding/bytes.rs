//! `bytes` takes hex with or without `0x`, refuses hex it cannot read without echoing
//! any of it, and refuses any other length with the expected and the given ones; a text
//! far too long is refused by its length, before it is decoded.

use orbinum_wasm::api::{self, Error};

use crate::support::hex48;

#[test]
fn hex_with_or_without_0x() {
    let sk = hex48(5);
    assert_eq!(api::owner(&format!("0x{sk}")), api::owner(&sk));
}

#[test]
fn any_other_length_is_refused() {
    assert_eq!(
        api::owner(&hex48(5)[..94]),
        Err(Error("sk: expected 48 bytes, got 47".into()))
    );
    assert_eq!(
        api::owner(&format!("{}00", hex48(5))),
        Err(Error("sk: expected 48 bytes, got 49".into()))
    );
    let note = serde_json::json!({ "value": "1", "asset": 0, "blinding": "11".repeat(47) });
    let ck = api::self_channel(&[1u8; 32], 0).unwrap();
    assert_eq!(
        api::seal_tagged(&ck, 1, &hex48(9), &note.to_string()),
        Err(Error("note blinding: expected 48 bytes, got 47".into()))
    );
}

#[test]
fn unreadable_hex_is_refused() {
    assert_eq!(
        api::owner("abc"),
        Err(Error("sk: expected 48 bytes, got 1".into()))
    );
    assert_eq!(
        api::owner(&"zz".repeat(48)),
        Err(Error("sk: not hex".into()))
    );
    assert_eq!(
        api::owner(&format!("{}z", &hex48(5)[..95])),
        Err(Error("sk: not hex".into()))
    );
}

#[test]
fn a_text_far_too_long_is_refused_before_decoding() {
    assert_eq!(
        api::owner(&"zz".repeat(1_000_000)),
        Err(Error("sk: expected 48 bytes, got 1000000".into()))
    );
}
