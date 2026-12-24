//! `open_sent_note` opens the note the sender sent as message 0 of the channel it
//! recovered, and nothing with another channel.

use orbinum_memo::handshake::{self, Outgoing};
use orbinum_memo::ChainKey;

use crate::support::{note_of, sent_handshake, CM};

#[test]
fn the_sender_reads_the_note_it_sent() {
    let (memo, _, out) = sent_handshake(55);
    let sent = handshake::open_outgoing(&out, &CM, &memo).expect("Alice's");
    assert_eq!(
        handshake::open_sent_note(&sent, &CM, &memo),
        Some(note_of(55))
    );
}

#[test]
fn another_channel_reads_nothing() {
    let (memo, _, out) = sent_handshake(55);
    let sent = handshake::open_outgoing(&out, &CM, &memo).expect("Alice's");
    let other = Outgoing {
        channel: ChainKey::open(&[0u8; 32]),
        owner: sent.owner,
    };
    assert_eq!(handshake::open_sent_note(&other, &CM, &memo), None);
}
