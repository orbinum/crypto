//! `merkle_input`: `(cur, sibling)` for a left child and `(sibling, cur)` for a right
//! one, so its permutation is the primitives' tree step either way.

use orbinum_air::common::{concat, merkle_input};
use orbinum_primitives::merkle::{self, PathStep};
use orbinum_primitives::{Hasher, DIGEST_ELEMS as DIGEST};

use crate::support::digest;

#[test]
fn it_orders_the_halves_by_the_direction() {
    let (cur, sibling) = (digest(1), digest(2));
    let left = PathStep {
        sibling,
        right: false,
    };
    let right = PathStep {
        sibling,
        right: true,
    };
    assert_eq!(merkle_input(&cur, &left), concat(&cur, &sibling));
    assert_eq!(merkle_input(&cur, &right), concat(&sibling, &cur));
}

#[test]
fn its_permutation_is_the_tree_step() {
    let h = Hasher::new();
    let cur = digest(5);
    for right in [false, true] {
        let step = PathStep {
            sibling: digest(6),
            right,
        };
        assert_eq!(
            h.permute(merkle_input(&cur, &step))[..DIGEST],
            merkle::step(&h, &cur, &step)
        );
    }
}
