//! `seal` writes `0x11 ‖ tag_n ‖ AEAD(note_key(mk_n, cm), plaintext)`, the format byte
//! and the tag the additional data, deterministically, `cm` the commitment of the note
//! to the owner, which it computes: the memo opens under that commitment and not under
//! the note's commitment to another owner. It seals nothing as message 0, the
//! handshake's, nor a note with no commitment.

use orbinum_memo::kdf::note_key;
use orbinum_memo::layout::*;
use orbinum_memo::{aead, tagged, ChainKey, Message, FIRST_TAGGED};

use crate::support::{bundle, cm, hasher, note_of, root};

#[test]
fn it_writes_the_format_byte_the_tag_and_the_sealed_note() {
    let message = ChainKey::open(&[4u8; 32]).message(2);
    let owner = bundle(&root(1), 0).owner;
    let leaf = cm(&owner, &note_of(77));
    let memo = tagged::seal(hasher(), &message, &owner, &note_of(77)).unwrap();
    assert_eq!(memo.len(), TAGGED_LEN);
    assert_eq!(memo[0], FORMAT_TAGGED);
    assert_eq!(memo[1..1 + TAG_LEN], message.tag);
    let plain: [u8; PLAINTEXT_LEN] = aead::open(
        &note_key(&message.key, &leaf),
        &memo[..1 + TAG_LEN],
        &memo[1 + TAG_LEN..],
    )
    .unwrap();
    assert_eq!(plain, note_of(77).encode());
    assert_eq!(
        Some(memo),
        tagged::seal(hasher(), &message, &owner, &note_of(77))
    );
    assert_ne!(
        Some(memo),
        tagged::seal(hasher(), &message, &owner, &note_of(78))
    );
    let unbound: Option<[u8; PLAINTEXT_LEN]> =
        aead::open(&message.key, &memo[..1 + TAG_LEN], &memo[1 + TAG_LEN..]);
    assert!(unbound.is_none());
}

#[test]
fn it_binds_the_commitment_of_the_note_to_the_owner() {
    let message = ChainKey::open(&[4u8; 32]).message(2);
    let (owner, other) = (bundle(&root(1), 0).owner, bundle(&root(2), 0).owner);
    let memo = tagged::seal(hasher(), &message, &owner, &note_of(77)).unwrap();
    assert_eq!(
        tagged::open(&message, &cm(&owner, &note_of(77)), &memo),
        Some(note_of(77))
    );
    assert_eq!(
        tagged::open(&message, &cm(&other, &note_of(77)), &memo),
        None
    );
    assert_ne!(
        Some(memo),
        tagged::seal(hasher(), &message, &other, &note_of(77))
    );
}

#[test]
fn message_0_is_refused() {
    let channel = ChainKey::open(&[4u8; 32]);
    let owner = bundle(&root(1), 0).owner;
    assert_eq!(FIRST_TAGGED, 1);
    assert!(tagged::seal(hasher(), &channel.message(0), &owner, &note_of(1)).is_none());
    let first = channel.message(1);
    let relabelled = Message {
        index: 0,
        key: first.key,
        tag: first.tag,
    };
    assert!(tagged::seal(hasher(), &relabelled, &owner, &note_of(1)).is_none());
    assert!(tagged::seal(hasher(), &first, &owner, &note_of(1)).is_some());
}

#[test]
fn a_note_with_no_commitment_is_refused() {
    let message = ChainKey::open(&[4u8; 32]).message(1);
    let owner = bundle(&root(1), 0).owner;
    let mut note = note_of(3);
    note.asset = 0x7f00_0001;
    assert!(tagged::seal(hasher(), &message, &owner, &note).is_none());
    let mut note = note_of(3);
    note.blinding = [0xff; 48];
    assert!(tagged::seal(hasher(), &message, &owner, &note).is_none());
}
