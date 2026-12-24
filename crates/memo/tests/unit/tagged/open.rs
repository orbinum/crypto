//! `open` returns the note of its own message, and nothing for another message, a
//! message with the right tag and another key, or a note the pool could not hold.

use orbinum_memo::{tagged, ChainKey, Message};

use crate::support::{note_of, CM};

#[test]
fn it_opens_its_own_message() {
    let channel = ChainKey::open(&[5u8; 32]);
    let memo = tagged::seal(&channel.message(1), &CM, &note_of(3));
    assert_eq!(
        tagged::open(&channel.message(1), &CM, &memo),
        Some(note_of(3))
    );
    assert_eq!(tagged::open(&channel.message(0), &CM, &memo), None);
    assert_eq!(tagged::open(&channel.message(2), &CM, &memo), None);
}

#[test]
fn the_right_tag_under_another_key_is_refused() {
    let message = ChainKey::open(&[5u8; 32]).message(1);
    let memo = tagged::seal(&message, &CM, &note_of(3));
    let forged = Message {
        key: [0u8; 32],
        tag: message.tag,
    };
    assert_eq!(tagged::open(&forged, &CM, &memo), None);
}

#[test]
fn a_note_the_pool_could_not_hold_is_refused() {
    let message = ChainKey::open(&[5u8; 32]).message(1);
    let mut note = note_of(3);
    note.asset = 0x7f00_0001;
    let memo = tagged::seal(&message, &CM, &note);
    assert_eq!(tagged::open(&message, &CM, &memo), None);
}
