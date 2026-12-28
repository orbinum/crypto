//! `seal`: `note` to `owner` as the memo of `message`: `0x11 ‖ tag_n ‖
//! AEAD(note_key(mk_n, cm), plaintext)`, the format byte and the tag as additional
//! data, `cm` the commitment of the note to the owner, computed here
//! (`NotePlaintext::commitment`) so the memo is bound to the commitment the chain holds
//! for it. `None` for a message below `FIRST_TAGGED`, since message 0 of a channel is
//! its handshake's and sealing there would reuse the handshake note's key and nonce
//! under other additional data, giving away the Poly1305 one-time key; and `None` for a
//! note with no commitment. The note key and the encoded plaintext are wiped; the note
//! itself is a `Copy` value and is not.

use orbinum_primitives::{Digest, Hasher};
use zeroize::Zeroizing;

use crate::aead;
use crate::channel::{Message, FIRST_TAGGED};
use crate::kdf::note_key;
use crate::layout::{FORMAT_TAGGED, TAGGED_LEN, TAG_LEN};
use crate::plaintext::NotePlaintext;

pub fn seal(
    h: &Hasher,
    message: &Message,
    owner: &Digest,
    note: &NotePlaintext,
) -> Option<[u8; TAGGED_LEN]> {
    if message.index < FIRST_TAGGED {
        return None;
    }
    let cm = note.commitment(h, owner)?;
    let mut memo = [0u8; TAGGED_LEN];
    memo[0] = FORMAT_TAGGED;
    memo[1..1 + TAG_LEN].copy_from_slice(&message.tag);
    let (head, body) = memo.split_at_mut(1 + TAG_LEN);
    aead::seal(
        &Zeroizing::new(note_key(&message.key, &cm)),
        head,
        &Zeroizing::new(note.encode()),
        body,
    );
    Some(memo)
}
