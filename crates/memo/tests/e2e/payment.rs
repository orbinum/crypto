//! A payment between two wallets, from their roots. The first memo is a handshake the
//! node accepts by its layout; the recipient opens it with its own key and only its
//! own; the memos that follow are tagged messages along the channel it opened, which the
//! recipient finds by their tags; the sender recovers the channel, the recipient's owner
//! and what it sent from its root alone, by trying its outgoing secrets (Alice's payment
//! to Bob from her index 7 is `support::sent_handshake`).

use orbinum_memo::layout::*;
use orbinum_memo::{account, handshake, tagged};

use crate::support::{bundle, note_of, owner_bytes, root, sent_handshake, CM};

#[test]
fn a_handshake_opens_for_its_recipient_and_the_sender_recovers_it() {
    let (alice, bob) = (root(1), root(2));
    let bob_bundle = bundle(&bob, 0);
    let eseed = alice.encapsulation_seed(0, 7, &bob_bundle.kem);
    let out = account::outgoing_secret(&alice, 0, 7);
    let (memo, channel) = handshake::seal(
        &bob_bundle.kem,
        &owner_bytes(&bob, 0),
        &eseed,
        &out,
        &CM,
        &note_of(9),
    );
    assert_eq!(memo.len(), HANDSHAKE_LEN);
    assert_eq!(format_of(&memo), Some(Format::Handshake));

    let opened = handshake::open(&bob.kem_key(0), &CM, &memo).expect("Bob's");
    assert!(opened.channel == channel);
    assert_eq!(opened.note, note_of(9));
    assert!(handshake::open(&root(3).kem_key(0), &CM, &memo).is_none());
    assert!(handshake::open(&bob.kem_key(1), &CM, &memo).is_none());

    let sent = handshake::open_outgoing(&out, &CM, &memo).expect("Alice's");
    assert!(sent.channel == channel);
    assert_eq!(sent.owner, owner_bytes(&bob, 0));
    assert_eq!(
        handshake::open_sent_note(&sent, &CM, &memo),
        Some(note_of(9))
    );
    assert!(
        handshake::open_outgoing(&account::outgoing_secret(&alice, 0, 8), &CM, &memo).is_none()
    );
    assert!(handshake::open_outgoing(&account::outgoing_secret(&bob, 0, 7), &CM, &memo).is_none());

    let next = tagged::seal(&channel.message(1), &CM, &note_of(10));
    assert_eq!(
        tagged::open(&opened.channel.message(1), &CM, &next),
        Some(note_of(10))
    );
}

#[test]
fn a_payment_runs_from_its_handshake_along_the_channel_and_back_to_the_sender() {
    let (alice, bob) = (root(1), root(2));
    let (first, channel, _) = sent_handshake(100);
    let following: Vec<_> = (1..=4)
        .map(|n| tagged::seal(&channel.message(n), &CM, &note_of(100 + n as u128)))
        .collect();

    let chain: Vec<&[u8]> = core::iter::once(&first[..])
        .chain(following.iter().map(|memo| &memo[..]))
        .collect();
    assert_eq!(format_of(chain[0]), Some(Format::Handshake));
    for memo in &chain {
        assert!(memo.len() <= MAX_MEMO_LEN);
    }
    for memo in &chain[1..] {
        assert_eq!(format_of(memo), Some(Format::Tagged));
    }

    let opened = handshake::open(&bob.kem_key(0), &CM, chain[0]).expect("Bob's");
    assert_eq!(opened.note, note_of(100));
    let window = opened.channel.messages(1, 8);
    let mut received = Vec::new();
    for memo in &chain[1..] {
        let tag = tagged::tag_of(memo).expect("a tagged memo");
        let message = window
            .iter()
            .find(|m| m.tag == tag)
            .expect("a tag Bob scans for");
        received.push(tagged::open(message, &CM, memo).expect("Bob's message"));
    }
    assert_eq!(received, (101..=104).map(note_of).collect::<Vec<_>>());

    let recovered: Vec<_> = (0..8)
        .filter_map(|i| {
            handshake::open_outgoing(&account::outgoing_secret(&alice, 0, i), &CM, chain[0])
        })
        .collect();
    assert_eq!(recovered.len(), 1);
    let sent = &recovered[0];
    assert!(sent.channel == opened.channel);
    assert_eq!(sent.owner, owner_bytes(&bob, 0));
    assert_eq!(
        handshake::open_sent_note(sent, &CM, chain[0]),
        Some(note_of(100))
    );
    for (n, memo) in chain[1..].iter().enumerate() {
        assert_eq!(
            tagged::open(&sent.channel.message(n as u32 + 1), &CM, memo),
            Some(note_of(101 + n as u128))
        );
    }
}
