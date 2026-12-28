//! `open_sent_note`: the note of a handshake the sender recovered with `open_outgoing`,
//! opened as message 0 of the recovered channel under the same `cm`. `None` for a memo
//! that is not a handshake, or not this commitment's. The recovery block binds the
//! sealed note, so a memo that `open_outgoing` accepted carries the note its sender
//! sealed; the caller still recomputes its commitment under the recovered owner
//! (`NotePlaintext::commitment`) and compares it with `cm` before trusting it. The note
//! key and the plaintext are wiped.

use orbinum_primitives::DIGEST_BYTES;
use zeroize::Zeroizing;

use super::outgoing::Outgoing;
use crate::aead;
use crate::kdf::note_key;
use crate::layout::{format_of, Format, HS_NOTE_CT, HS_OUT_CT};
use crate::plaintext::NotePlaintext;

pub fn open_sent_note(
    outgoing: &Outgoing,
    cm: &[u8; DIGEST_BYTES],
    memo: &[u8],
) -> Option<NotePlaintext> {
    if format_of(memo)? != Format::Handshake {
        return None;
    }
    let message = outgoing.channel.message(0);
    let plain = Zeroizing::new(aead::open(
        &Zeroizing::new(note_key(&message.key, cm)),
        &memo[..HS_OUT_CT],
        &memo[HS_NOTE_CT..],
    )?);
    NotePlaintext::decode(&plain)
}
