//! `position`: the leaf index an authentication path starts from, bit `l` its step
//! `l`'s `right`. Only a tree's `TREE_DEPTH` steps count: a longer path is not one of its
//! paths, and reading past them would shift a bit out of the index.

use super::depth::TREE_DEPTH;
use super::path_step::PathStep;

pub fn position(path: &[PathStep]) -> u32 {
    path.iter()
        .take(TREE_DEPTH)
        .enumerate()
        .fold(0, |pos, (l, s)| pos | (u32::from(s.right) << l))
}
