//! `open` returns the note of its own message, under the commitment it was sealed to,
//! and nothing for another message, a message with the right tag and another key,
//! message 0 (the handshake's) even when its key would open the memo, or a note the
//! pool could not hold.

use orbinum_memo::kdf::note_key;
use orbinum_memo::layout::{FORMAT_TAGGED, TAGGED_LEN, TAG_LEN};
use orbinum_memo::{aead, tagged, ChainKey, Message, NotePlaintext};

use crate::support::{bundle, cm, hasher, note_of, root};

fn sealed_by_hand(message: &Message, leaf: &[u8; 48], note: &NotePlaintext) -> [u8; TAGGED_LEN] {
    let mut memo = [0u8; TAGGED_LEN];
    memo[0] = FORMAT_TAGGED;
    memo[1..1 + TAG_LEN].copy_from_slice(&message.tag);
    let (head, body) = memo.split_at_mut(1 + TAG_LEN);
    aead::seal(&note_key(&message.key, leaf), head, &note.encode(), body);
    memo
}

#[test]
fn it_opens_its_own_message() {
    let channel = ChainKey::open(&[5u8; 32]);
    let owner = bundle(&root(1), 0).owner;
    let leaf = cm(&owner, &note_of(3));
    let memo = tagged::seal(hasher(), &channel.message(1), &owner, &note_of(3)).unwrap();
    assert_eq!(
        tagged::open(&channel.message(1), &leaf, &memo),
        Some(note_of(3))
    );
    assert_eq!(tagged::open(&channel.message(0), &leaf, &memo), None);
    assert_eq!(tagged::open(&channel.message(2), &leaf, &memo), None);
}

#[test]
fn message_0_opens_nothing() {
    let message = ChainKey::open(&[5u8; 32]).message(0);
    let leaf = [0x5c; 48];
    let memo = sealed_by_hand(&message, &leaf, &note_of(3));
    assert_eq!(tagged::open(&message, &leaf, &memo), None);
    let renumbered = Message {
        index: 1,
        key: message.key,
        tag: message.tag,
    };
    assert_eq!(tagged::open(&renumbered, &leaf, &memo), Some(note_of(3)));
}

#[test]
fn the_right_tag_under_another_key_is_refused() {
    let message = ChainKey::open(&[5u8; 32]).message(1);
    let owner = bundle(&root(1), 0).owner;
    let leaf = cm(&owner, &note_of(3));
    let memo = tagged::seal(hasher(), &message, &owner, &note_of(3)).unwrap();
    let forged = Message {
        index: 1,
        key: [0u8; 32],
        tag: message.tag,
    };
    assert_eq!(tagged::open(&forged, &leaf, &memo), None);
}

#[test]
fn a_note_the_pool_could_not_hold_is_refused() {
    let message = ChainKey::open(&[5u8; 32]).message(1);
    let leaf = [0x5c; 48];
    let mut note = note_of(3);
    note.asset = 0x7f00_0001;
    let memo = sealed_by_hand(&message, &leaf, &note);
    assert_eq!(tagged::open(&message, &leaf, &memo), None);
}
