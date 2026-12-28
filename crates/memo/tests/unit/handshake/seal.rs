//! `seal` lays a handshake out as `0x12 ‖ ct_xwing ‖ out_tag ‖ out_ct ‖ note_ct`: the
//! X-Wing ciphertext decapsulates to the secret that starts the returned channel, the
//! note opens as message 0 under `note_key(mk_0, cm)` with the header as aad, `cm` the
//! commitment of the note to the recipient's owner, and the outgoing tag is the one of
//! the index's outgoing secret. The same root, account, index, recipient and note give
//! the same memo, while another index gives another X-Wing ciphertext and outgoing tag.
//! An index the sender repeats for another recipient shows the same outgoing tag but
//! seals the recovery block under another key: the two blocks share no keystream. A
//! note with no commitment seals nothing, and a recipient whose owner is not the one
//! the leaf commits to gets a memo that opens only under that other owner's commitment.

use orbinum_keys::address::Bundle;
use orbinum_memo::kdf::note_key;
use orbinum_memo::layout::*;
use orbinum_memo::{account, aead, handshake, ChainKey};

use crate::support::{bundle, cm, hasher, note_of, owner_bytes, root, sent_handshake};

const OUT: core::ops::Range<usize> = HS_OUT_CT..HS_NOTE_CT;

#[test]
fn every_part_is_where_the_layout_puts_it() {
    let (memo, channel, out, leaf) = sent_handshake(21);
    assert_eq!(memo.len(), HANDSHAKE_LEN);
    assert_eq!(memo[0], FORMAT_HANDSHAKE);
    assert_eq!(format_of(&memo), Some(Format::Handshake));
    let kem_ct: &[u8; KEM_CT_LEN] = memo[HS_KEM..HS_OUT_TAG].try_into().unwrap();
    let ss = root(2).kem_key(0).decapsulate(kem_ct);
    assert_eq!(ChainKey::open(&ss).0, channel.0);
    assert_eq!(
        memo[HS_OUT_TAG..HS_OUT_CT],
        handshake::outgoing_tag(&account::outgoing_secret(&root(1), 0, 7))
    );
    assert_eq!(*out, *account::outgoing_secret(&root(1), 0, 7));
    let plain: [u8; PLAINTEXT_LEN] = aead::open(
        &note_key(&channel.message(0).key, &leaf),
        &memo[..HS_OUT_CT],
        &memo[HS_NOTE_CT..],
    )
    .unwrap();
    assert_eq!(plain, note_of(21).encode());
    assert_eq!(leaf, cm(&bundle(&root(2), 0).owner, &note_of(21)));
}

#[test]
fn the_same_inputs_seal_the_same_memo() {
    let (alice, b) = (root(1), bundle(&root(2), 0));
    let (memo, channel) = handshake::seal(hasher(), &alice, 0, 7, &b, &note_of(21)).unwrap();
    let (again, again_channel) =
        handshake::seal(hasher(), &root(1), 0, 7, &b, &note_of(21)).unwrap();
    assert_eq!(memo, again);
    assert_eq!(channel.0, again_channel.0);
    let (other, other_channel) = handshake::seal(hasher(), &alice, 0, 8, &b, &note_of(21)).unwrap();
    assert_ne!(memo[HS_KEM..HS_OUT_TAG], other[HS_KEM..HS_OUT_TAG]);
    assert_ne!(channel.0, other_channel.0);
    assert_ne!(memo[HS_OUT_TAG..HS_OUT_CT], other[HS_OUT_TAG..HS_OUT_CT]);
    let (account_1, _) = handshake::seal(hasher(), &alice, 1, 7, &b, &note_of(21)).unwrap();
    assert_ne!(memo[HS_KEM..HS_OUT_TAG], account_1[HS_KEM..HS_OUT_TAG]);
    assert_ne!(
        memo[HS_OUT_TAG..HS_OUT_CT],
        account_1[HS_OUT_TAG..HS_OUT_CT]
    );
}

#[test]
fn an_index_repeated_for_another_recipient_reuses_no_key() {
    let (memo, _, out, leaf) = sent_handshake(21);
    let carol = bundle(&root(3), 0);
    let (other, _) = handshake::seal(hasher(), &root(1), 0, 7, &carol, &note_of(21)).unwrap();
    assert_eq!(memo[HS_OUT_TAG..HS_OUT_CT], other[HS_OUT_TAG..HS_OUT_CT]);
    let to_bob = handshake::open_outgoing(&out, &leaf, &memo).expect("Bob's");
    let to_carol =
        handshake::open_outgoing(&out, &cm(&carol.owner, &note_of(21)), &other).expect("Carol's");
    assert_eq!(to_carol.owner, owner_bytes(&root(3), 0));
    let xor = |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(x, y)| x ^ y).collect::<Vec<u8>>();
    let plain_bob = [&to_bob.channel.0[..], &to_bob.owner[..]].concat();
    let plain_carol = [&to_carol.channel.0[..], &to_carol.owner[..]].concat();
    assert_ne!(
        xor(
            &memo[OUT][..OUT_PLAINTEXT_LEN],
            &other[OUT][..OUT_PLAINTEXT_LEN]
        ),
        xor(&plain_bob, &plain_carol)
    );
}

#[test]
fn a_note_with_no_commitment_seals_nothing() {
    let mut note = note_of(1);
    note.asset = 0x7f00_0001;
    assert!(handshake::seal(hasher(), &root(1), 0, 0, &bundle(&root(2), 0), &note).is_none());
}

#[test]
fn the_memo_is_bound_to_the_commitment_to_the_bundles_owner() {
    let bob = bundle(&root(2), 0);
    let swapped = Bundle {
        owner: bundle(&root(3), 0).owner,
        kem: bob.kem.clone(),
    };
    let (memo, _) = handshake::seal(hasher(), &root(1), 0, 7, &swapped, &note_of(5)).unwrap();
    let sk = root(2).kem_key(0);
    assert!(handshake::open(&sk, &cm(&swapped.owner, &note_of(5)), &memo).is_some());
    assert!(handshake::open(&sk, &cm(&bob.owner, &note_of(5)), &memo).is_none());
}
