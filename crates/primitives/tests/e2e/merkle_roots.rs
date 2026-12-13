//! A sparse tree holding two notes, at leaves 0 and 5, every other leaf zero: the
//! root built level by level from the leaves equals the root each note reaches
//! through its own authentication path.
//!
//! `zeros`: the root of an all-zero subtree at each height.
//! `path_of`: a leaf's authentication path in the two-leaf tree.

use orbinum_primitives::merkle::{self, PathStep, TREE_DEPTH};
use orbinum_primitives::{Digest, Hasher, DIGEST_ELEMS, F};
use p3_field::PrimeCharacteristicRing;

use crate::support::Rng;

fn zeros(h: &Hasher) -> Vec<Digest> {
    let mut z = vec![[F::ZERO; DIGEST_ELEMS]];
    for _ in 0..TREE_DEPTH {
        let below = z[z.len() - 1];
        z.push(h.compress(&below, &below));
    }
    z
}

fn path_of(h: &Hasher, index: u32, leaves: &[(u32, Digest)]) -> Vec<PathStep> {
    let z = zeros(h);
    let mut level: Vec<(u32, Digest)> = leaves.to_vec();
    let mut path = Vec::new();
    let mut i = index;
    for zero in z.iter().take(TREE_DEPTH) {
        let sibling = level
            .iter()
            .find(|(j, _)| *j == i ^ 1)
            .map(|(_, d)| *d)
            .unwrap_or(*zero);
        path.push(PathStep {
            sibling,
            right: i & 1 == 1,
        });
        let mut next: Vec<(u32, Digest)> = Vec::new();
        for (j, d) in &level {
            if next.iter().any(|(k, _)| *k == j >> 1) {
                continue;
            }
            let other = level
                .iter()
                .find(|(k, _)| *k == j ^ 1)
                .map(|(_, d)| *d)
                .unwrap_or(*zero);
            let parent = if j & 1 == 0 {
                h.compress(d, &other)
            } else {
                h.compress(&other, d)
            };
            next.push((j >> 1, parent));
        }
        level = next;
        i >>= 1;
    }
    path
}

#[test]
fn two_leaves_of_one_tree_reach_the_same_root() {
    let h = Hasher::new();
    let mut rng = Rng(20);
    let leaves = [(0u32, rng.digest()), (5u32, rng.digest())];
    let root_a = merkle::root(&h, &leaves[0].1, &path_of(&h, 0, &leaves)).unwrap();
    let root_b = merkle::root(&h, &leaves[1].1, &path_of(&h, 5, &leaves)).unwrap();
    assert_eq!(root_a, root_b);
    assert_ne!(root_a, zeros(&h)[TREE_DEPTH]);
}

#[test]
fn an_empty_tree_has_the_zero_root() {
    let h = Hasher::new();
    let z = zeros(&h);
    let path: Vec<PathStep> = (0..TREE_DEPTH)
        .map(|l| PathStep {
            sibling: z[l],
            right: false,
        })
        .collect();
    assert_eq!(merkle::root(&h, &z[0], &path), Ok(z[TREE_DEPTH]));
}
