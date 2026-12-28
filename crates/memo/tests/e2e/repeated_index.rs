//! A message index or a handshake index that a wallet repeats, as two devices restored
//! from one mnemonic do before either sees the other's memo, sealing two different
//! notes. Every key that seals a note is bound to its commitment, which the sealers
//! compute and which fixes everything the plaintext carries: the two memos share no
//! keystream (their ciphertexts' XOR is not their plaintexts'), and each opens only
//! under its own commitment, for the recipient and for the sender's recovery alike. One
//! note sealed twice under one index, as at two leaves with one commitment, gives the
//! same bytes: nothing new is encrypted.

use orbinum_memo::layout::{HS_KEM, HS_NOTE_CT, HS_OUT_CT, HS_OUT_TAG, TAG_LEN};
use orbinum_memo::{account, handshake, tagged};

use crate::support::{bundle, cm, hasher, note_of, root};

fn xor(a: &[u8], b: &[u8]) -> Vec<u8> {
    a.iter().zip(b).map(|(x, y)| x ^ y).collect()
}

#[test]
fn a_repeated_tagged_index_reuses_no_keystream() {
    let message = account::self_channel(&root(1), 0).message(5);
    let owner = bundle(&root(1), 0).owner;
    let (a, b) = (note_of(1_000), note_of(2_000));
    let (cm_a, cm_b) = (cm(&owner, &a), cm(&owner, &b));
    let memo_a = tagged::seal(hasher(), &message, &owner, &a).unwrap();
    let memo_b = tagged::seal(hasher(), &message, &owner, &b).unwrap();
    assert_eq!(memo_a[1..1 + TAG_LEN], memo_b[1..1 + TAG_LEN]);
    let body = 1 + TAG_LEN..1 + TAG_LEN + a.encode().len();
    assert_ne!(
        xor(&memo_a[body.clone()], &memo_b[body]),
        xor(&a.encode(), &b.encode())
    );
    assert_eq!(tagged::open(&message, &cm_a, &memo_a), Some(a));
    assert_eq!(tagged::open(&message, &cm_b, &memo_b), Some(b));
    assert_eq!(tagged::open(&message, &cm_b, &memo_a), None);
    assert_eq!(tagged::open(&message, &cm_a, &memo_b), None);
}

#[test]
fn one_note_sealed_twice_under_one_index_is_the_same_memo() {
    let message = account::self_channel(&root(1), 0).message(5);
    let owner = bundle(&root(1), 0).owner;
    let note = note_of(1_000);
    assert_eq!(
        tagged::seal(hasher(), &message, &owner, &note),
        tagged::seal(hasher(), &message, &owner, &note)
    );
}

#[test]
fn a_repeated_handshake_index_reuses_no_key() {
    let (alice, bob) = (root(1), root(2));
    let b = bundle(&bob, 0);
    let out = account::outgoing_secret(&alice, 0, 3);
    let (a, c) = (note_of(10), note_of(20));
    let (cm_a, cm_b) = (cm(&b.owner, &a), cm(&b.owner, &c));
    let (memo_a, channel_a) = handshake::seal(hasher(), &alice, 0, 3, &b, &a).unwrap();
    let (memo_b, channel_b) = handshake::seal(hasher(), &alice, 0, 3, &b, &c).unwrap();

    assert_eq!(memo_a[HS_KEM..HS_OUT_TAG], memo_b[HS_KEM..HS_OUT_TAG]);
    assert_eq!(channel_a.0, channel_b.0);
    assert_ne!(
        xor(&memo_a[HS_NOTE_CT..], &memo_b[HS_NOTE_CT..]),
        xor(&a.encode(), &c.encode())
    );
    assert_ne!(memo_a[HS_OUT_CT..HS_NOTE_CT], memo_b[HS_OUT_CT..HS_NOTE_CT]);

    let sk = bob.kem_key(0);
    assert_eq!(
        handshake::open(&sk, &cm_a, &memo_a).map(|o| o.note),
        Some(a)
    );
    assert_eq!(
        handshake::open(&sk, &cm_b, &memo_b).map(|o| o.note),
        Some(c)
    );
    assert!(handshake::open(&sk, &cm_b, &memo_a).is_none());

    let sent = handshake::open_outgoing(&out, &cm_a, &memo_a).expect("Alice's");
    assert_eq!(handshake::open_sent_note(&sent, &cm_a, &memo_a), Some(a));
    assert!(handshake::open_outgoing(&out, &cm_b, &memo_a).is_none());
    assert_eq!(handshake::open_sent_note(&sent, &cm_b, &memo_a), None);
}
