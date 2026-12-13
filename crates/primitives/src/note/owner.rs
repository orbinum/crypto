//! `owner = C(tag(OWNER), sk)`: the public receiving identity of a spending key.

use crate::digest::Digest;
use crate::hasher::{tag_block, Hasher};
use crate::tags;

pub fn owner(h: &Hasher, sk: &Digest) -> Digest {
    h.compress(&tag_block(tags::OWNER), sk)
}
