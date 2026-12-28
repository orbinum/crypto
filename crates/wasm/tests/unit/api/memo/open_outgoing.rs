//! `open_outgoing` returns `{ channel, owner, note }` to the sender at the index it
//! sealed with: the channel, the recipient's owner and the note; nothing at another
//! index, under another commitment, to anyone else, or when its note does not commit
//! to that leaf under the recipient's owner.
//!
//! `forged_handshake`: a handshake from Alice's account 2 at index 4 to the bundle,
//! laid out by hand from the memo crate's parts, every key bound to `leaf` and the
//! recovery block naming the bundle's owner, but carrying a note of `value` that does
//! not commit to `leaf`: what a sender's software that skips the commitment seals. The
//! memo crate's sealer computes the commitment itself, so it cannot build this memo.

use orbinum_keys::address::Bundle;
use orbinum_keys::derive::WalletRoot;
use orbinum_memo::kdf::{kdf, labels, note_key};
use orbinum_memo::layout::{
    FORMAT_HANDSHAKE, HANDSHAKE_LEN, HS_KEM, HS_NOTE_CT, HS_OUT_CT, HS_OUT_TAG, OUT_PLAINTEXT_LEN,
};
use orbinum_memo::{account, aead, handshake, ChainKey, NotePlaintext};
use orbinum_primitives::digest_to_bytes;
use orbinum_wasm::api;
use serde_json::json;

use crate::support::{cm, note, parse, ALICE, BOB};

fn forged_handshake(bundle_hex: &str, leaf: &str, value: u128) -> Vec<u8> {
    let r = WalletRoot::from_bytes(ALICE);
    let bundle = Bundle::from_bytes(&hex::decode(bundle_hex).unwrap()).unwrap();
    let leaf: [u8; 48] = hex::decode(leaf).unwrap().try_into().unwrap();
    let out = account::outgoing_secret(&r, 2, 4);
    let (kem_ct, ss) = bundle
        .kem
        .encapsulate(&r.encapsulation_seed(2, 4, &bundle.kem));
    let note = NotePlaintext {
        value,
        asset: 0,
        blinding: [0x11; 48],
    };
    let mut memo = [0u8; HANDSHAKE_LEN];
    memo[0] = FORMAT_HANDSHAKE;
    memo[HS_KEM..HS_OUT_TAG].copy_from_slice(&kem_ct);
    memo[HS_OUT_TAG..HS_OUT_CT].copy_from_slice(&handshake::outgoing_tag(&out));
    {
        let (head, body) = memo.split_at_mut(HS_NOTE_CT);
        aead::seal(
            &note_key(&ChainKey::open(&ss).message(0).key, &leaf),
            &head[..HS_OUT_CT],
            &note.encode(),
            body,
        );
    }
    let mut plain = [0u8; OUT_PLAINTEXT_LEN];
    plain[..32].copy_from_slice(&ss);
    plain[32..].copy_from_slice(&digest_to_bytes(&bundle.owner));
    let aad = [&memo[..HS_OUT_CT], &memo[HS_NOTE_CT..]].concat();
    let key = note_key(&kdf(labels::OUTGOING_KEY, &[&*out, &kem_ct]), &leaf);
    aead::seal(&key, &aad, &plain, &mut memo[HS_OUT_CT..HS_NOTE_CT]);
    memo.to_vec()
}

#[test]
fn the_sender_recovers_it_at_its_index_only() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let sealed = parse(
        &api::seal_handshake(
            &ALICE,
            2,
            4,
            bob["address"].as_str().unwrap(),
            bob["bundle"].as_str().unwrap(),
            &note("12"),
        )
        .unwrap(),
    );
    let memo = hex::decode(sealed["memo"].as_str().unwrap()).unwrap();
    let leaf = cm(bob["owner"].as_str().unwrap(), "12");
    assert_eq!(
        parse(
            &api::open_outgoing(&ALICE, 2, 4, &leaf, &memo)
                .unwrap()
                .unwrap()
        ),
        json!({
            "channel": sealed["channel"],
            "owner": bob["owner"],
            "note": parse(&note("12")),
        })
    );
    assert_eq!(
        api::open_outgoing(&ALICE, 2, 5, &leaf, &memo).unwrap(),
        None
    );
    assert_eq!(
        api::open_outgoing(&ALICE, 0, 4, &leaf, &memo).unwrap(),
        None
    );
    assert_eq!(api::open_outgoing(&BOB, 0, 4, &leaf, &memo).unwrap(), None);
    let other = cm(bob["owner"].as_str().unwrap(), "13");
    assert_eq!(
        api::open_outgoing(&ALICE, 2, 4, &other, &memo).unwrap(),
        None
    );
}

#[test]
fn a_note_that_does_not_commit_to_its_leaf_is_not_recovered() {
    let bob = parse(&api::account_address(&BOB, 0).unwrap());
    let leaf = cm(bob["owner"].as_str().unwrap(), "12");
    let memo = forged_handshake(bob["bundle"].as_str().unwrap(), &leaf, 9_999);
    let leaf_bytes: [u8; 48] = hex::decode(&leaf).unwrap().try_into().unwrap();
    let out = account::outgoing_secret(&WalletRoot::from_bytes(ALICE), 2, 4);
    let sent = handshake::open_outgoing(&out, &leaf_bytes, &memo).expect("bound to the leaf");
    assert!(handshake::open_sent_note(&sent, &leaf_bytes, &memo).is_some());
    assert_eq!(
        api::open_outgoing(&ALICE, 2, 4, &leaf, &memo).unwrap(),
        None
    );
}
