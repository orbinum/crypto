//! `outgoing_key`, seen through the recovery block: it opens under
//! `note_key(kdf(OUTGOING_KEY, secret ‖ kem_ct), cm)` to the shared secret that starts
//! the channel and the recipient's owner, and under no other key: the secret's alone,
//! and the same key not bound to the commitment, included.

use orbinum_memo::kdf::{kdf, labels, note_key};
use orbinum_memo::layout::{HS_KEM, HS_NOTE_CT, HS_OUT_CT, HS_OUT_TAG, OUT_PLAINTEXT_LEN};
use orbinum_memo::{aead, ChainKey};

use crate::support::{owner_bytes, root, sent_handshake};

fn aad(memo: &[u8]) -> Vec<u8> {
    [&memo[..HS_OUT_CT], &memo[HS_NOTE_CT..]].concat()
}

#[test]
fn the_recovery_block_opens_under_the_outgoing_key() {
    let (memo, channel, out, leaf) = sent_handshake(1);
    let key = note_key(
        &kdf(labels::OUTGOING_KEY, &[&*out, &memo[HS_KEM..HS_OUT_TAG]]),
        &leaf,
    );
    let plain: [u8; OUT_PLAINTEXT_LEN] =
        aead::open(&key, &aad(&memo), &memo[HS_OUT_CT..HS_NOTE_CT]).unwrap();
    let ss: [u8; 32] = plain[..32].try_into().unwrap();
    assert_eq!(ChainKey::open(&ss).0, channel.0);
    assert_eq!(plain[32..], owner_bytes(&root(2), 0));
}

#[test]
fn no_other_key_opens_it() {
    let (memo, _, out, leaf) = sent_handshake(1);
    let out = *out;
    for key in [
        kdf::<32>(labels::OUTGOING_TAG, &[&out]),
        kdf::<32>(labels::OUTGOING_KEY, &[&out]),
        kdf::<32>(labels::OUTGOING_KEY, &[&out, &memo[HS_KEM..HS_OUT_TAG]]),
        note_key(
            &kdf(labels::OUTGOING_KEY, &[&out, &memo[HS_KEM..HS_OUT_TAG]]),
            &{
                let mut other = leaf;
                other[0] ^= 1;
                other
            },
        ),
        kdf::<32>(
            labels::OUTGOING_KEY,
            &[&[0u8; 32], &memo[HS_KEM..HS_OUT_TAG]],
        ),
        out,
    ] {
        let opened: Option<[u8; OUT_PLAINTEXT_LEN]> =
            aead::open(&key, &aad(&memo), &memo[HS_OUT_CT..HS_NOTE_CT]);
        assert!(opened.is_none());
    }
}
