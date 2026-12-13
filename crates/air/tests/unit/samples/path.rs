//! `samples::path`: a path of the tree's depth whose level-l sibling is
//! `digest(100·seed + l)` and which turns right when `seed + l` is a multiple of 3.

use orbinum_air::samples::{digest, path};
use orbinum_primitives::merkle::TREE_DEPTH;

#[test]
fn it_is_the_seeded_path() {
    let p = path(3);
    assert_eq!(p.len(), TREE_DEPTH);
    for (l, step) in p.iter().enumerate() {
        assert_eq!(step.sibling, digest(300 + l as u32));
        assert_eq!(step.right, (3 + l) % 3 == 0);
    }
}
