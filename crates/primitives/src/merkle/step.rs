//! `step`: one level up the tree: `C(cur, sibling)` when the current node is the
//! left child, `C(sibling, cur)` when it is the right one.

use super::path_step::PathStep;
use crate::digest::Digest;
use crate::hasher::Hasher;

pub fn step(h: &Hasher, cur: &Digest, s: &PathStep) -> Digest {
    if s.right {
        h.compress(&s.sibling, cur)
    } else {
        h.compress(cur, &s.sibling)
    }
}
