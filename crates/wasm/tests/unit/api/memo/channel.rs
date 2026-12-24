//! `channel` is crate-private: a channel is read as its `ck_0`, the memo crate's
//! `ChainKey`, by every function that takes one, and 31 bytes are refused by each.

use orbinum_memo::ChainKey;
use orbinum_wasm::api::{self, Error};

use crate::support::{hex48, note};

#[test]
fn a_channel_is_its_chain_key() {
    let ck = [0x33u8; 32];
    let tags: Vec<String> = ChainKey(ck)
        .messages(0, 3)
        .iter()
        .map(|m| hex::encode(m.tag))
        .collect();
    assert_eq!(
        api::channel_tags(&hex::encode(ck), 0, 3).unwrap(),
        serde_json::to_string(&tags).unwrap()
    );
}

#[test]
fn a_channel_of_the_wrong_length_is_refused() {
    let short = "33".repeat(31);
    let refused = Error("channel: expected 32 bytes, got 31".into());
    assert_eq!(api::channel_tags(&short, 0, 1).unwrap_err(), refused);
    assert_eq!(
        api::seal_tagged(&short, 1, &hex48(9), &note("1")).unwrap_err(),
        refused
    );
    assert_eq!(
        api::open_tagged(&short, 0, &hex48(9), &[]).unwrap_err(),
        refused
    );
}
