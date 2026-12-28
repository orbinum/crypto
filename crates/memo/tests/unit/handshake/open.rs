//! `open` gives the recipient the channel and the note under the leaf's commitment, and
//! nothing to another key, under another commitment, to a memo of another format or
//! length, or to a note the pool could not hold.

use orbinum_memo::handshake;
use orbinum_memo::kdf::note_key;
use orbinum_memo::layout::{FORMAT_TAGGED, HANDSHAKE_LEN, HS_NOTE_CT, HS_OUT_CT};
use orbinum_memo::{aead, NotePlaintext};

use crate::support::{note_of, root, sent_handshake};

#[test]
fn the_recipient_opens_the_channel_and_the_note() {
    let (memo, channel, _, leaf) = sent_handshake(33);
    let opened = handshake::open(&root(2).kem_key(0), &leaf, &memo).expect("Bob's");
    assert_eq!(opened.channel.0, channel.0);
    assert_eq!(opened.note, note_of(33));
}

#[test]
fn another_key_or_commitment_opens_nothing() {
    let (memo, _, _, leaf) = sent_handshake(33);
    assert!(handshake::open(&root(1).kem_key(0), &leaf, &memo).is_none());
    assert!(handshake::open(&root(2).kem_key(1), &leaf, &memo).is_none());
    let (_, _, _, other) = sent_handshake(34);
    assert!(handshake::open(&root(2).kem_key(0), &other, &memo).is_none());
}

#[test]
fn another_format_or_length_opens_nothing() {
    let (memo, _, _, leaf) = sent_handshake(33);
    let sk = root(2).kem_key(0);
    let mut other = memo;
    other[0] = FORMAT_TAGGED;
    assert!(handshake::open(&sk, &leaf, &other).is_none());
    assert!(handshake::open(&sk, &leaf, &memo[..HANDSHAKE_LEN - 1]).is_none());
    assert!(handshake::open(&sk, &leaf, &[]).is_none());
}

#[test]
fn a_note_the_pool_could_not_hold_is_refused() {
    let (memo, channel, _, leaf) = sent_handshake(1);
    let mut note: NotePlaintext = note_of(1);
    note.asset = 0x7f00_0001;
    let mut forged = memo;
    {
        let (head, body) = forged.split_at_mut(HS_NOTE_CT);
        aead::seal(
            &note_key(&channel.message(0).key, &leaf),
            &head[..HS_OUT_CT],
            &note.encode(),
            body,
        );
    }
    assert!(handshake::open(&root(2).kem_key(0), &leaf, &forged).is_none());
}
