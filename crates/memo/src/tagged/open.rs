//! `open`: the note of a tagged memo sealed as `message` for the note committed to as
//! `cm`, the commitment of the leaf the memo came with; `None` for a memo that is not
//! this message's, or not this commitment's. The note is only what its sealer wrote: the
//! caller recomputes its commitment under the owner it expects before trusting it. The
//! tag is compared in constant time, and the note key and the plaintext are wiped.

use orbinum_primitives::DIGEST_BYTES;
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

use super::tag_of::tag_of;
use crate::aead;
use crate::channel::Message;
use crate::kdf::note_key;
use crate::layout::TAG_LEN;
use crate::plaintext::NotePlaintext;

pub fn open(message: &Message, cm: &[u8; DIGEST_BYTES], memo: &[u8]) -> Option<NotePlaintext> {
    if !bool::from(tag_of(memo)?.as_slice().ct_eq(message.tag.as_slice())) {
        return None;
    }
    let plaintext = Zeroizing::new(aead::open(
        &Zeroizing::new(note_key(&message.key, cm)),
        &memo[..1 + TAG_LEN],
        &memo[1 + TAG_LEN..],
    )?);
    NotePlaintext::decode(&plaintext)
}
