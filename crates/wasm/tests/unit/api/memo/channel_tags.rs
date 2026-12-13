//! `channel_tags` lists the tags of messages `from..from + count`, up to 4096 at a time,
//! and refuses more, or a window past the last index.

use orbinum_memo::ChainKey;
use orbinum_wasm::api::{self, Error};

#[test]
fn the_tags_of_the_window() {
    let ck = "99".repeat(32);
    let tags: Vec<String> = serde_json::from_str(&api::channel_tags(&ck, 10, 3).unwrap()).unwrap();
    let expected: Vec<String> = (10..13)
        .map(|n| hex::encode(ChainKey([0x99; 32]).message(n).tag))
        .collect();
    assert_eq!(tags, expected);
    assert_eq!(api::channel_tags(&ck, 0, 0).unwrap(), "[]");
    let all: Vec<String> = serde_json::from_str(&api::channel_tags(&ck, 0, 4096).unwrap()).unwrap();
    assert_eq!(all.len(), 4096);
}

#[test]
fn more_than_4096_or_past_the_last_index_is_refused() {
    let ck = "99".repeat(32);
    let refused = Error("channel tags: at most 4096 at a time".into());
    assert_eq!(api::channel_tags(&ck, 0, 4097).unwrap_err(), refused);
    assert_eq!(api::channel_tags(&ck, u32::MAX, 1).unwrap_err(), refused);
    assert_eq!(api::channel_tags("", 0, 4097).unwrap_err(), refused);
}
