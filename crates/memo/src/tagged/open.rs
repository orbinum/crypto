//! `open`: the note of a tagged memo sealed as `message` under `cm`, the commitment of
//! the leaf the memo came with; `None` for a message below `FIRST_TAGGED` (message 0 is
//! a handshake's), and for a memo that is not this message's or not this commitment's.
//! Opening under `cm` proves only that the sealer bound the memo to that commitment,
//! not that the note commits to it: the note is only what its sealer wrote, and the
//! caller recomputes its commitment (`NotePlaintext::commitment`) under the owner it
//! expects and compares it with `cm` before trusting it. The tag is compared in
//! constant time, and the note key and the plaintext are wiped.

use orbinum_primitives::DIGEST_BYTES;
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

use super::tag_of::tag_of;
use crate::aead;
use crate::channel::{Message, FIRST_TAGGED};
use crate::kdf::note_key;
use crate::layout::TAG_LEN;
use crate::plaintext::NotePlaintext;

pub fn open(message: &Message, cm: &[u8; DIGEST_BYTES], memo: &[u8]) -> Option<NotePlaintext> {
    if message.index < FIRST_TAGGED {
        return None;
    }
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
