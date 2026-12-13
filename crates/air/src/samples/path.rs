//! `path`: a depth-20 path with seeded siblings.

use alloc::vec::Vec;

use orbinum_primitives::merkle::{PathStep, TREE_DEPTH};

use super::digest::digest;

pub fn path(seed: u32) -> Vec<PathStep> {
    (0..TREE_DEPTH as u32)
        .map(|l| PathStep {
            sibling: digest(seed * 100 + l),
            right: (seed + l).is_multiple_of(3),
        })
        .collect()
}
