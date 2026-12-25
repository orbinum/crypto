//! `position` reads the leaf index back from a path's directions, bit `l` from step
//! `l`; a path longer than the tree reads only its first `TREE_DEPTH` steps.

use orbinum_primitives::merkle::{position, PathStep, TREE_DEPTH};

use crate::support::Rng;

fn path(rng: &mut Rng, index: u32) -> Vec<PathStep> {
    (0..TREE_DEPTH)
        .map(|l| PathStep {
            sibling: rng.digest(),
            right: (index >> l) & 1 == 1,
        })
        .collect()
}

#[test]
fn the_index_the_directions_spell() {
    let mut rng = Rng(1502);
    for index in [0u32, 1, 5, 0b1011_0010, (1 << TREE_DEPTH) - 1] {
        assert_eq!(position(&path(&mut rng, index)), index);
    }
}

#[test]
fn a_longer_path_reads_only_the_tree_s_steps() {
    let mut rng = Rng(1503);
    let mut long = path(&mut rng, 0b101);
    long.extend((0..40).map(|_| PathStep {
        sibling: rng.digest(),
        right: true,
    }));
    assert_eq!(position(&long), 0b101);
}
