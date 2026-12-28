//! `note_cm`: the commitment of `note` to `owner`, as the 48 bytes every key that seals
//! the note is bound to: `NotePlaintext::commitment` under the module's one hasher.
//! `None` for a note no leaf could hold. The openers compare it with the leaf's
//! commitment before they return a note; the sealers compute it inside the memo crate,
//! never taking one from their caller.

use orbinum_memo::NotePlaintext;
use orbinum_primitives::{Digest, DIGEST_BYTES};

use crate::api::hash::hasher;

pub fn note_cm(note: &NotePlaintext, owner: &Digest) -> Option<[u8; DIGEST_BYTES]> {
    note.commitment(hasher(), owner)
}
