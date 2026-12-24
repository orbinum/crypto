//! `note_cm`: the commitment of `note` to `owner`, as the 48 bytes every key that seals
//! the note is bound to. A sealer never takes a commitment from its caller: computed
//! here, it is the one the chain will hold for that note, so a memo always opens under
//! its leaf's commitment.

use orbinum_memo::NotePlaintext;
use orbinum_primitives::{digest_from_bytes, digest_to_bytes, note, Digest, DIGEST_BYTES};

use crate::api::error::{err, Result};
use crate::api::hash::hasher;

pub fn note_cm(note: &NotePlaintext, owner: &Digest) -> Result<[u8; DIGEST_BYTES]> {
    let blinding = digest_from_bytes(&note.blinding).map_err(|e| err("note blinding", e))?;
    let cm = note::commitment(hasher(), note.value, note.asset, owner, &blinding)
        .map_err(|e| err("note", e))?;
    Ok(digest_to_bytes(&cm))
}
