//! `seal_tagged` is the memo crate's tagged memo of the note as the channel's message
//! `n`, and refuses message 0, the handshake's.

use orbinum_memo::layout::TAGGED_LEN;
use orbinum_memo::{tagged, ChainKey, NotePlaintext};
use orbinum_wasm::api;

use crate::support::note;

#[test]
fn it_is_the_tagged_memo_of_message_n() {
    let memo = api::seal_tagged(&"aa".repeat(32), 2, &note("70")).unwrap();
    let plain = NotePlaintext {
        value: 70,
        asset: 0,
        blinding: [0x11; 48],
    };
    assert_eq!(
        memo,
        tagged::seal(&ChainKey([0xaa; 32]).message(2), &plain).to_vec()
    );
    assert_eq!(memo.len(), TAGGED_LEN);
}

#[test]
fn message_0_is_refused() {
    let refused = api::seal_tagged(&"aa".repeat(32), 0, &note("70")).unwrap_err();
    assert!(refused.0.contains("start at message 1"), "{}", refused.0);
    assert!(api::seal_tagged(&"aa".repeat(32), 1, &note("70")).is_ok());
}
