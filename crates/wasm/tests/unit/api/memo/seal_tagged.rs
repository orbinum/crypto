//! `seal_tagged` is the memo crate's tagged memo of the note as the channel's message
//! `n`, under the commitment of the note to `owner`; it refuses message 0, the
//! handshake's, and an owner that is not a digest.

use orbinum_memo::layout::TAGGED_LEN;
use orbinum_memo::{tagged, ChainKey, NotePlaintext};
use orbinum_primitives::{digest_from_bytes, Hasher};
use orbinum_wasm::api;

use crate::support::{cm, hex48, note};

#[test]
fn it_is_the_tagged_memo_of_message_n() {
    let memo = api::seal_tagged(&"aa".repeat(32), 2, &hex48(9), &note("70")).unwrap();
    let plain = NotePlaintext {
        value: 70,
        asset: 0,
        blinding: [0x11; 48],
    };
    let leaf: [u8; 48] = hex::decode(cm(&hex48(9), "70"))
        .unwrap()
        .try_into()
        .unwrap();
    let owner = digest_from_bytes(&hex::decode(hex48(9)).unwrap().try_into().unwrap()).unwrap();
    assert_eq!(
        memo,
        tagged::seal(
            &Hasher::new(),
            &ChainKey([0xaa; 32]).message(2),
            &owner,
            &plain
        )
        .unwrap()
        .to_vec()
    );
    assert_eq!(
        tagged::open(&ChainKey([0xaa; 32]).message(2), &leaf, &memo),
        Some(plain)
    );
    assert_eq!(memo.len(), TAGGED_LEN);
    assert_ne!(
        memo,
        api::seal_tagged(&"aa".repeat(32), 2, &hex48(8), &note("70")).unwrap()
    );
}

#[test]
fn message_0_and_an_owner_that_is_not_a_digest_are_refused() {
    let refused = api::seal_tagged(&"aa".repeat(32), 0, &hex48(9), &note("70")).unwrap_err();
    assert!(refused.0.contains("start at message 1"), "{}", refused.0);
    assert!(api::seal_tagged(&"aa".repeat(32), 1, &hex48(9), &note("70")).is_ok());
    let refused = api::seal_tagged(&"aa".repeat(32), 1, &"ff".repeat(48), &note("70")).unwrap_err();
    assert!(refused.0.starts_with("owner:"), "{}", refused.0);
}
