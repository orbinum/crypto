//! `seal`: `note`, whose commitment is `cm`, as the memo of `message`:
//! `0x11 ‖ tag_n ‖ AEAD(note_key(mk_n, cm), plaintext)`, the format byte and the tag as
//! additional data. The note key and the plaintext are wiped.

use orbinum_primitives::DIGEST_BYTES;
use zeroize::Zeroizing;

use crate::aead;
use crate::channel::Message;
use crate::kdf::note_key;
use crate::layout::{FORMAT_TAGGED, TAGGED_LEN, TAG_LEN};
use crate::plaintext::NotePlaintext;

pub fn seal(message: &Message, cm: &[u8; DIGEST_BYTES], note: &NotePlaintext) -> [u8; TAGGED_LEN] {
    let mut memo = [0u8; TAGGED_LEN];
    memo[0] = FORMAT_TAGGED;
    memo[1..1 + TAG_LEN].copy_from_slice(&message.tag);
    let (head, body) = memo.split_at_mut(1 + TAG_LEN);
    aead::seal(
        &Zeroizing::new(note_key(&message.key, cm)),
        head,
        &Zeroizing::new(note.encode()),
        body,
    );
    memo
}
