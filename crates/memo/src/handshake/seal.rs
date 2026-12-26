//! `seal`: encapsulates to the recipient's checked key with `eseed`, opens the channel
//! on the shared secret, seals the note, whose commitment is `cm`, as message 0 under
//! `note_key(mk_0, cm)` with the header (format byte, X-Wing ciphertext, outgoing tag)
//! as additional data, then seals `ss ‖ owner_dest` under the sender's outgoing key,
//! bound to `cm` as well, with the header and the sealed note as additional data, so the
//! sender can recover the channel, and its note, later. A repeated `eseed` reuses no key
//! unless the note repeats too. The shared secret, the keys and the plaintexts are wiped.

use orbinum_keys::xwing::PublicKey1216;
use orbinum_primitives::DIGEST_BYTES;
use zeroize::Zeroizing;

use super::outgoing_key::outgoing_key;
use super::outgoing_tag::outgoing_tag;
use super::recovery_aad::recovery_aad;
use crate::aead;
use crate::channel::ChainKey;
use crate::kdf::note_key;
use crate::layout::{
    FORMAT_HANDSHAKE, HANDSHAKE_LEN, HS_KEM, HS_NOTE_CT, HS_OUT_CT, HS_OUT_TAG, OUT_PLAINTEXT_LEN,
};
use crate::plaintext::NotePlaintext;

pub fn seal(
    recipient: &PublicKey1216,
    recipient_owner: &[u8; DIGEST_BYTES],
    eseed: &[u8; 64],
    outgoing_secret: &[u8; 32],
    cm: &[u8; DIGEST_BYTES],
    note: &NotePlaintext,
) -> ([u8; HANDSHAKE_LEN], ChainKey) {
    let (kem_ct, ss) = recipient.encapsulate(eseed);
    let ss = Zeroizing::new(ss);
    let channel = ChainKey::open(&ss);
    let mut memo = [0u8; HANDSHAKE_LEN];
    memo[0] = FORMAT_HANDSHAKE;
    memo[HS_KEM..HS_OUT_TAG].copy_from_slice(&kem_ct);
    memo[HS_OUT_TAG..HS_OUT_CT].copy_from_slice(&outgoing_tag(outgoing_secret));
    let message = channel.message(0);
    {
        let (head, body) = memo.split_at_mut(HS_NOTE_CT);
        aead::seal(
            &Zeroizing::new(note_key(&message.key, cm)),
            &head[..HS_OUT_CT],
            &Zeroizing::new(note.encode()),
            body,
        );
    }
    let mut out_plain = Zeroizing::new([0u8; OUT_PLAINTEXT_LEN]);
    out_plain[..32].copy_from_slice(ss.as_slice());
    out_plain[32..].copy_from_slice(recipient_owner);
    let aad = recovery_aad(&memo);
    aead::seal(
        &Zeroizing::new(outgoing_key(outgoing_secret, &kem_ct, cm)),
        &aad,
        &out_plain,
        &mut memo[HS_OUT_CT..HS_NOTE_CT],
    );
    (memo, channel)
}
