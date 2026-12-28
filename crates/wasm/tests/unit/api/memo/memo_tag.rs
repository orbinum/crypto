//! `memo_tag` is the memo crate's tag of a tagged memo in hex, the tag of the message
//! it was sealed as, and nothing for anything else.

use orbinum_memo::{tagged, ChainKey};
use orbinum_wasm::api;

use crate::support::{hex48, note};

#[test]
fn the_tag_of_its_message() {
    let memo = api::seal_tagged(&"88".repeat(32), 5, &hex48(9), &note("1")).unwrap();
    let tag = api::memo_tag(&memo).unwrap();
    assert_eq!(Some(tag.clone()), tagged::tag_of(&memo).map(hex::encode));
    assert_eq!(tag, hex::encode(ChainKey([0x88; 32]).message(5).tag));
}

#[test]
fn nothing_for_anything_else() {
    assert_eq!(api::memo_tag(&[]), None);
    assert_eq!(api::memo_tag(&[0u8; 101]), None);
}
