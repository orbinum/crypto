//! `path_for`: a depth-20 path with seeded siblings, its directions the bits of
//! `index`.

use orbinum_primitives::merkle::{PathStep, TREE_DEPTH};

use crate::support::digest;

pub fn path_for(index: u32) -> Vec<PathStep> {
    (0..TREE_DEPTH)
        .map(|l| PathStep {
            sibling: digest(1000 + l as u32),
            right: (index >> l) & 1 == 1,
        })
        .collect()
}
