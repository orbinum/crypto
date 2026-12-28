//! `cm`: the commitment of `note` to `owner`, the one the sealers bind a memo to and
//! the one the leaf of that note holds.

use orbinum_memo::NotePlaintext;
use orbinum_primitives::{Digest, DIGEST_BYTES};

use super::hasher::hasher;

pub fn cm(owner: &Digest, note: &NotePlaintext) -> [u8; DIGEST_BYTES] {
    note.commitment(hasher(), owner)
        .expect("a note a leaf can hold")
}
