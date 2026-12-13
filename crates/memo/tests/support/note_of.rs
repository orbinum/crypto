//! `note_of`: a note plaintext of `value`, asset 0 and a fixed canonical blinding.

use orbinum_memo::NotePlaintext;
use orbinum_primitives::DIGEST_BYTES;

pub fn note_of(value: u128) -> NotePlaintext {
    NotePlaintext {
        value,
        asset: 0,
        blinding: [0x11; DIGEST_BYTES],
    }
}
