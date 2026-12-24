//! `open` gives the recipient the channel and the note, and nothing to another key, to
//! a memo of another format or length, or to a note the pool could not hold.

use orbinum_memo::handshake;
use orbinum_memo::layout::{FORMAT_TAGGED, HANDSHAKE_LEN};

use crate::support::{bundle, note_of, owner_bytes, root, sent_handshake, CM};

#[test]
fn the_recipient_opens_the_channel_and_the_note() {
    let (memo, channel, _) = sent_handshake(33);
    let opened = handshake::open(&root(2).kem_key(0), &CM, &memo).expect("Bob's");
    assert!(opened.channel == channel);
    assert_eq!(opened.note, note_of(33));
}

#[test]
fn another_key_opens_nothing() {
    let (memo, _, _) = sent_handshake(33);
    assert!(handshake::open(&root(1).kem_key(0), &CM, &memo).is_none());
    assert!(handshake::open(&root(2).kem_key(1), &CM, &memo).is_none());
}

#[test]
fn another_format_or_length_opens_nothing() {
    let (memo, _, _) = sent_handshake(33);
    let sk = root(2).kem_key(0);
    let mut other = memo;
    other[0] = FORMAT_TAGGED;
    assert!(handshake::open(&sk, &CM, &other).is_none());
    assert!(handshake::open(&sk, &CM, &memo[..HANDSHAKE_LEN - 1]).is_none());
    assert!(handshake::open(&sk, &CM, &[]).is_none());
}

#[test]
fn a_note_the_pool_could_not_hold_is_refused() {
    let (alice, bob) = (root(1), root(2));
    let b = bundle(&bob, 0);
    let mut note = note_of(1);
    note.asset = 0x7f00_0001;
    let (memo, _) = handshake::seal(
        &b.kem,
        &owner_bytes(&bob, 0),
        &alice.encapsulation_seed(0, 0, &b.kem),
        &[1u8; 32],
        &CM,
        &note,
    );
    assert!(handshake::open(&bob.kem_key(0), &CM, &memo).is_none());
}
