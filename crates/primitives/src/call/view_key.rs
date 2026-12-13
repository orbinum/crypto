//! `view_key = C(tag(VIEW), sk)`: what a watch-only wallet holds. It derives every
//! call account of the spending key, so it can rebuild their history, and it
//! cannot spend: the call AIR derives it from `sk` itself.

use crate::digest::Digest;
use crate::hasher::{tag_block, Hasher};
use crate::tags;

pub fn view_key(h: &Hasher, sk: &Digest) -> Digest {
    h.compress(&tag_block(tags::VIEW), sk)
}
