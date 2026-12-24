//! `seal` lays a handshake out as `0x12 ‖ ct_xwing ‖ out_tag ‖ out_ct ‖ note_ct`: the
//! X-Wing ciphertext decapsulates to the secret that starts the returned channel, the
//! note opens as message 0 under `note_key(mk_0, cm)` with the header as aad, and the same inputs give the same
//! memo while another encapsulation seed gives another. An index the sender repeats for
//! another recipient shows the same outgoing tag but seals the recovery block under
//! another key: the two blocks share no keystream.

use orbinum_memo::kdf::note_key;
use orbinum_memo::layout::*;
use orbinum_memo::{account, aead, handshake, ChainKey};

use crate::support::{bundle, note_of, owner_bytes, root, sent_handshake, CM};

const OUT: core::ops::Range<usize> = HS_OUT_CT..HS_NOTE_CT;

#[test]
fn every_part_is_where_the_layout_puts_it() {
    let (memo, channel, _) = sent_handshake(21);
    assert_eq!(memo.len(), HANDSHAKE_LEN);
    assert_eq!(memo[0], FORMAT_HANDSHAKE);
    assert_eq!(format_of(&memo), Some(Format::Handshake));
    let kem_ct: &[u8; KEM_CT_LEN] = memo[HS_KEM..HS_OUT_TAG].try_into().unwrap();
    let ss = root(2).kem_key(0).decapsulate(kem_ct);
    assert!(ChainKey::open(&ss) == channel);
    let plain: [u8; PLAINTEXT_LEN] = aead::open(
        &note_key(&channel.message(0).key, &CM),
        &memo[..HS_OUT_CT],
        &memo[HS_NOTE_CT..],
    )
    .unwrap();
    assert_eq!(plain, note_of(21).encode());
}

#[test]
fn the_same_inputs_seal_the_same_memo() {
    let (memo, channel, out) = sent_handshake(21);
    let (again, again_channel, _) = sent_handshake(21);
    assert_eq!(memo, again);
    assert!(channel == again_channel);
    let b = bundle(&root(2), 0);
    let (other, other_channel) = handshake::seal(
        &b.kem,
        &owner_bytes(&root(2), 0),
        &root(1).encapsulation_seed(0, 8, &b.kem),
        &out,
        &CM,
        &note_of(21),
    );
    assert_ne!(memo[HS_KEM..HS_OUT_TAG], other[HS_KEM..HS_OUT_TAG]);
    assert!(channel != other_channel);
    assert_eq!(memo[HS_OUT_TAG..HS_OUT_CT], other[HS_OUT_TAG..HS_OUT_CT]);
    assert_ne!(out, account::outgoing_secret(&root(1), 0, 8));
}

#[test]
fn an_index_repeated_for_another_recipient_reuses_no_key() {
    let (memo, _, out) = sent_handshake(21);
    let carol = bundle(&root(3), 0);
    let (other, _) = handshake::seal(
        &carol.kem,
        &owner_bytes(&root(3), 0),
        &root(1).encapsulation_seed(0, 7, &carol.kem),
        &out,
        &CM,
        &note_of(21),
    );
    assert_eq!(memo[HS_OUT_TAG..HS_OUT_CT], other[HS_OUT_TAG..HS_OUT_CT]);
    let to_bob = handshake::open_outgoing(&out, &CM, &memo).expect("Bob's");
    let to_carol = handshake::open_outgoing(&out, &CM, &other).expect("Carol's");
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
