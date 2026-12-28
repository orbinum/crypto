//! `open_outgoing` recovers the channel and the recipient's owner from the sender's
//! outgoing secret, and nothing from another secret, under another commitment, from a
//! recovery block changed under the right tag, a note the recipient sealed again, or a
//! memo that is not a handshake.

use orbinum_memo::kdf::note_key;
use orbinum_memo::layout::{FORMAT_TAGGED, HS_NOTE_CT, HS_OUT_CT};
use orbinum_memo::{account, aead, handshake};

use crate::support::{note_of, owner_bytes, root, sent_handshake};

#[test]
fn the_sender_recovers_the_channel_and_the_owner() {
    let (memo, channel, out, leaf) = sent_handshake(2);
    let sent = handshake::open_outgoing(&out, &leaf, &memo).expect("Alice's");
    assert_eq!(sent.channel.0, channel.0);
    assert_eq!(sent.owner, owner_bytes(&root(2), 0));
}

#[test]
fn another_secret_or_commitment_recovers_nothing() {
    let (memo, _, out, leaf) = sent_handshake(2);
    for index in [0, 6, 8] {
        let other = account::outgoing_secret(&root(1), 0, index);
        assert!(handshake::open_outgoing(&other, &leaf, &memo).is_none());
    }
    assert!(
        handshake::open_outgoing(&account::outgoing_secret(&root(2), 0, 7), &leaf, &memo).is_none()
    );
    let (_, _, _, other) = sent_handshake(3);
    assert!(handshake::open_outgoing(&out, &other, &memo).is_none());
}

#[test]
fn a_changed_block_or_another_format_recovers_nothing() {
    let (memo, _, out, leaf) = sent_handshake(2);
    for i in [HS_OUT_CT, HS_NOTE_CT - 1] {
        let mut bad = memo;
        bad[i] ^= 1;
        assert!(
            handshake::open_outgoing(&out, &leaf, &bad).is_none(),
            "byte {i}"
        );
    }
    let mut other = memo;
    other[0] = FORMAT_TAGGED;
    assert!(handshake::open_outgoing(&out, &leaf, &other).is_none());
    assert!(handshake::open_outgoing(&out, &leaf, &memo[..HS_NOTE_CT]).is_none());
}

#[test]
fn a_note_the_recipient_sealed_again_recovers_nothing() {
    let (memo, _, out, leaf) = sent_handshake(2);
    let channel = handshake::open(&root(2).kem_key(0), &leaf, &memo)
        .unwrap()
        .channel;
    let mut forged = memo;
    {
        let (head, body) = forged.split_at_mut(HS_NOTE_CT);
        aead::seal(
            &note_key(&channel.message(0).key, &leaf),
            &head[..HS_OUT_CT],
            &note_of(999_999).encode(),
            body,
        );
    }
    assert_eq!(
        handshake::open(&root(2).kem_key(0), &leaf, &forged)
            .unwrap()
            .note,
        note_of(999_999)
    );
    assert!(handshake::open_outgoing(&out, &leaf, &forged).is_none());
}
