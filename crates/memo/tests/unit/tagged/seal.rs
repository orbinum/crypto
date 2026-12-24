//! `seal` writes `0x11 ‖ tag_n ‖ AEAD(note_key(mk_n, cm), plaintext)`, the format byte and
//! the tag the additional data, deterministically; another commitment seals another
//! ciphertext.

use orbinum_memo::kdf::note_key;
use orbinum_memo::layout::*;
use orbinum_memo::{aead, tagged, ChainKey};

use crate::support::{note_of, CM};

#[test]
fn it_writes_the_format_byte_the_tag_and_the_sealed_note() {
    let message = ChainKey::open(&[4u8; 32]).message(2);
    let memo = tagged::seal(&message, &CM, &note_of(77));
    assert_eq!(memo.len(), TAGGED_LEN);
    assert_eq!(memo[0], FORMAT_TAGGED);
    assert_eq!(memo[1..1 + TAG_LEN], message.tag);
    let plain: [u8; PLAINTEXT_LEN] = aead::open(
        &note_key(&message.key, &CM),
        &memo[..1 + TAG_LEN],
        &memo[1 + TAG_LEN..],
    )
    .unwrap();
    assert_eq!(plain, note_of(77).encode());
    assert_eq!(memo, tagged::seal(&message, &CM, &note_of(77)));
    assert_ne!(memo, tagged::seal(&message, &CM, &note_of(78)));
    assert_ne!(memo, tagged::seal(&message, &[0x5d; 48], &note_of(77)));
    let unbound: Option<[u8; PLAINTEXT_LEN]> =
        aead::open(&message.key, &memo[..1 + TAG_LEN], &memo[1 + TAG_LEN..]);
    assert!(unbound.is_none());
}
