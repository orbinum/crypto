//! `root` folds `step` over a path of exactly `TREE_DEPTH` levels and refuses any
//! other length; one flipped direction changes the root.
//!
//! `random_path`: a full-depth path from `rng`, direction bits from `index`.

use orbinum_primitives::merkle::{root, step, PathStep, TREE_DEPTH};
use orbinum_primitives::{Error, Hasher};

use crate::support::Rng;

fn random_path(rng: &mut Rng, index: u32) -> Vec<PathStep> {
    (0..TREE_DEPTH)
        .map(|l| PathStep {
            sibling: rng.digest(),
            right: (index >> l) & 1 == 1,
        })
        .collect()
}

#[test]
fn the_fold_of_the_steps() {
    assert_eq!(TREE_DEPTH, 20);
    let h = Hasher::new();
    let mut rng = Rng(1500);
    let leaf = rng.digest();
    let path = random_path(&mut rng, 0b1011_0010);
    let mut cur = leaf;
    for s in &path {
        cur = step(&h, &cur, s);
    }
    assert_eq!(root(&h, &leaf, &path), Ok(cur));
}

#[test]
fn a_flipped_direction_changes_the_root() {
    let h = Hasher::new();
    let mut rng = Rng(1501);
    let leaf = rng.digest();
    let path = random_path(&mut rng, 5);
    let mut flipped = path.clone();
    flipped[7].right = !flipped[7].right;
    assert_ne!(root(&h, &leaf, &path), root(&h, &leaf, &flipped));
}

#[test]
fn paths_of_the_wrong_length_are_refused() {
    let h = Hasher::new();
    let mut rng = Rng(1502);
    let leaf = rng.digest();
    let mut path = random_path(&mut rng, 0);
    path.push(path[0]);
    for len in [0, 1, TREE_DEPTH - 1, TREE_DEPTH + 1] {
        assert_eq!(root(&h, &leaf, &path[..len]), Err(Error::WrongPathLength));
    }
}
