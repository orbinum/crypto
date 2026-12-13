//! `nf = C(C(tag(NF), cm), sk)`: only the owner can compute it, and it is the
//! same every time, so a note can be spent once.

use crate::digest::Digest;
use crate::hasher::{tag_block, Hasher};
use crate::tags;

pub fn nullifier(h: &Hasher, cm: &Digest, sk: &Digest) -> Digest {
    h.compress(&h.compress(&tag_block(tags::NULLIFIER), cm), sk)
}
