//! `bytes32` takes 32 bytes of hex, with or without `0x`, and refuses 31 or 33.

use orbinum_wasm::api::{self, Error};

#[test]
fn thirty_two_bytes_with_or_without_0x() {
    let ck = "22".repeat(32);
    assert_eq!(
        api::channel_tags(&format!("0x{ck}"), 0, 2),
        api::channel_tags(&ck, 0, 2)
    );
}

#[test]
fn any_other_length_is_refused() {
    assert_eq!(
        api::channel_tags(&"22".repeat(31), 0, 2),
        Err(Error("channel: expected 32 bytes, got 31".into()))
    );
    assert_eq!(
        api::channel_tags(&"22".repeat(33), 0, 2),
        Err(Error("channel: expected 32 bytes, got 33".into()))
    );
}
