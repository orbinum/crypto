//! `open`: the recipient's side: decapsulates, opens the channel and message 0 under
//! `note_key(mk_0, cm)`, `cm` the commitment of the leaf the memo came with; its
//! additional data is the header. `None` when the memo is not addressed to `sk`
//! (implicit rejection gives a secret the MAC refuses) or not to this commitment. The
//! note is only what its sealer wrote: the caller recomputes its commitment under the
//! recipient's owner (`NotePlaintext::commitment`) and compares it with `cm` before
//! trusting it. The shared secret, the note key and the plaintext are wiped.

use orbinum_keys::xwing::SecretKey;
use orbinum_primitives::DIGEST_BYTES;
use zeroize::Zeroizing;

use super::opened::Opened;
use crate::aead;
use crate::channel::ChainKey;
use crate::kdf::note_key;
use crate::layout::{format_of, Format, HS_KEM, HS_NOTE_CT, HS_OUT_CT, HS_OUT_TAG, KEM_CT_LEN};
use crate::plaintext::NotePlaintext;

pub fn open(sk: &SecretKey, cm: &[u8; DIGEST_BYTES], memo: &[u8]) -> Option<Opened> {
    if format_of(memo)? != Format::Handshake {
        return None;
    }
    let kem_ct: &[u8; KEM_CT_LEN] = memo[HS_KEM..HS_OUT_TAG].try_into().ok()?;
    let channel = ChainKey::open(&Zeroizing::new(sk.decapsulate(kem_ct)));
    let message = channel.message(0);
    let plain = Zeroizing::new(aead::open(
        &Zeroizing::new(note_key(&message.key, cm)),
        &memo[..HS_OUT_CT],
        &memo[HS_NOTE_CT..],
    )?);
    Some(Opened {
        channel,
        note: NotePlaintext::decode(&plain)?,
    })
}
