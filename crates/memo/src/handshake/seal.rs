//! `seal`: the `index`-th handshake of `root`'s `account` to `recipient`, carrying
//! `note`. It derives from that one index both the encapsulation seed (bound to the
//! recipient's key) and the outgoing secret, so no caller can pair the seed of one
//! index with the secret of another: the same `mk_0` under another outgoing tag in the
//! additional data would reuse the note's key and nonce and give away the Poly1305
//! one-time key. It computes `cm`, the commitment of the note to the recipient's owner
//! (`NotePlaintext::commitment`), encapsulates to the recipient's checked key, opens
//! the channel on the shared secret, seals the note as message 0 under `note_key(mk_0,
//! cm)` with the header (format byte, X-Wing ciphertext, outgoing tag) as additional
//! data, then seals `ss ‖ owner_dest` under the sender's outgoing key, bound to `cm` as
//! well, with the header and the sealed note as additional data, so the sender can
//! recover the channel, and its note, later. A repeated index reuses no key unless the
//! recipient and the note repeat too, and then the memo repeats byte for byte. `None`
//! for a note with no commitment. The seed, the outgoing secret, the shared secret, the
//! keys and the encoded plaintexts are wiped; the note and the owner are `Copy` values
//! and are not.

use orbinum_keys::address::Bundle;
use orbinum_keys::derive::WalletRoot;
use orbinum_primitives::{digest_to_bytes, Hasher};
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
    h: &Hasher,
    root: &WalletRoot,
    account: u32,
    index: u64,
    recipient: &Bundle,
    note: &NotePlaintext,
) -> Option<([u8; HANDSHAKE_LEN], ChainKey)> {
    let cm = note.commitment(h, &recipient.owner)?;
    let eseed = root.encapsulation_seed(account, index, &recipient.kem);
    let out = root.outgoing_secret(account, index);
    let (kem_ct, ss) = recipient.kem.encapsulate(&eseed);
    let ss = Zeroizing::new(ss);
    let channel = ChainKey::open(&ss);
    let mut memo = [0u8; HANDSHAKE_LEN];
    memo[0] = FORMAT_HANDSHAKE;
    memo[HS_KEM..HS_OUT_TAG].copy_from_slice(&kem_ct);
    memo[HS_OUT_TAG..HS_OUT_CT].copy_from_slice(&outgoing_tag(&out));
    let message = channel.message(0);
    {
        let (head, body) = memo.split_at_mut(HS_NOTE_CT);
        aead::seal(
            &Zeroizing::new(note_key(&message.key, &cm)),
            &head[..HS_OUT_CT],
            &Zeroizing::new(note.encode()),
            body,
        );
    }
    let mut out_plain = Zeroizing::new([0u8; OUT_PLAINTEXT_LEN]);
    out_plain[..32].copy_from_slice(ss.as_slice());
    out_plain[32..].copy_from_slice(&digest_to_bytes(&recipient.owner));
    let aad = recovery_aad(&memo);
    aead::seal(
        &Zeroizing::new(outgoing_key(&out, &kem_ct, &cm)),
        &aad,
        &out_plain,
        &mut memo[HS_OUT_CT..HS_NOTE_CT],
    );
    Some((memo, channel))
}
