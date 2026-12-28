//! `recovery_aad`, seen through the recovery block: the block opens with the header
//! and the sealed note as aad, its own bytes left out, and not with the bytes before it
//! alone, as an older layout bound.

use orbinum_memo::aead;
use orbinum_memo::kdf::{kdf, labels, note_key};
use orbinum_memo::layout::{HS_KEM, HS_NOTE_CT, HS_OUT_CT, HS_OUT_TAG, OUT_PLAINTEXT_LEN};

use crate::support::sent_handshake;

#[test]
fn the_recovery_block_binds_the_header_and_the_sealed_note() {
    let (memo, _, out, leaf) = sent_handshake(4);
    let key = note_key(
        &kdf(labels::OUTGOING_KEY, &[&*out, &memo[HS_KEM..HS_OUT_TAG]]),
        &leaf,
    );
    let block = &memo[HS_OUT_CT..HS_NOTE_CT];
    let aad = [&memo[..HS_OUT_CT], &memo[HS_NOTE_CT..]].concat();
    assert_eq!(aad.len(), memo.len() - block.len());
    let opened: Option<[u8; OUT_PLAINTEXT_LEN]> = aead::open(&key, &aad, block);
    assert!(opened.is_some());
    let header_only: Option<[u8; OUT_PLAINTEXT_LEN]> = aead::open(&key, &memo[..HS_OUT_CT], block);
    assert!(header_only.is_none());
}
