//! `seal`: `note` as the memo of `message`: `0x11 ‖ tag_n ‖ AEAD(mk_n, plaintext)`, the
//! format byte and the tag as additional data.

use crate::aead;
use crate::channel::Message;
use crate::layout::{FORMAT_TAGGED, TAGGED_LEN, TAG_LEN};
use crate::plaintext::NotePlaintext;

pub fn seal(message: &Message, note: &NotePlaintext) -> [u8; TAGGED_LEN] {
    let mut memo = [0u8; TAGGED_LEN];
    memo[0] = FORMAT_TAGGED;
    memo[1..1 + TAG_LEN].copy_from_slice(&message.tag);
    let (head, body) = memo.split_at_mut(1 + TAG_LEN);
    aead::seal(&message.key, head, &note.encode(), body);
    memo
}
