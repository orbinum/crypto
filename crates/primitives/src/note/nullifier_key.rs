//! `nk = C(tag(NK), sk)`: the key a note's nullifier is computed from. Whoever holds
//! it sees which of the spending key's notes are spent, and cannot spend them: the
//! spend AIRs derive it from `sk` itself, and `sk` stays behind a one-way hash.

use crate::digest::Digest;
use crate::hasher::{tag_block, Hasher};
use crate::tags;

pub fn nullifier_key(h: &Hasher, sk: &Digest) -> Digest {
    h.compress(&tag_block(tags::NULLIFIER_KEY), sk)
}
