//! `step` puts the sibling on the right of a left child and on the left of a right one.

use orbinum_primitives::merkle::{step, PathStep};
use orbinum_primitives::Hasher;

use crate::support::Rng;

#[test]
fn a_left_child_goes_first() {
    let h = Hasher::new();
    let mut rng = Rng(1400);
    let (cur, sibling) = (rng.digest(), rng.digest());
    let s = PathStep {
        sibling,
        right: false,
    };
    assert_eq!(step(&h, &cur, &s), h.compress(&cur, &sibling));
}

#[test]
fn a_right_child_goes_second() {
    let h = Hasher::new();
    let mut rng = Rng(1401);
    let (cur, sibling) = (rng.digest(), rng.digest());
    let s = PathStep {
        sibling,
        right: true,
    };
    assert_eq!(step(&h, &cur, &s), h.compress(&sibling, &cur));
    assert_ne!(
        step(&h, &cur, &s),
        step(
            &h,
            &cur,
            &PathStep {
                sibling,
                right: false
            }
        )
    );
}
