//! `merkle_input`: the input of one tree level: `(cur, sibling)`, or
//! `(sibling, cur)` when the current node is the right child.

use orbinum_primitives::merkle::PathStep;
use orbinum_primitives::{Digest, F};

use super::concat::concat;
use crate::common::permutation::WIDTH;

pub fn merkle_input(cur: &Digest, step: &PathStep) -> [F; WIDTH] {
    if step.right {
        concat(&step.sibling, cur)
    } else {
        concat(cur, &step.sibling)
    }
}
