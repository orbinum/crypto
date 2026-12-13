//! `open`: the note of a tagged memo sealed as `message`; `None` for a memo that is not
//! this message's.

use super::tag_of::tag_of;
use crate::aead;
use crate::channel::Message;
use crate::layout::TAG_LEN;
use crate::plaintext::NotePlaintext;

pub fn open(message: &Message, memo: &[u8]) -> Option<NotePlaintext> {
    if tag_of(memo)? != message.tag {
        return None;
    }
    let plaintext = aead::open(&message.key, &memo[..1 + TAG_LEN], &memo[1 + TAG_LEN..])?;
    NotePlaintext::decode(&plaintext)
}
