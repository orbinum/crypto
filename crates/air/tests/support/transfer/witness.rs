//! `witness`: a transfer of `shape`: `ins` and `outs` first, value-0 notes after;
//! asset 0 and a memo hash of `0x5a` bytes.
//!
//! `path`: a path with seeded siblings, its directions the bits of `index`.
//! `input`, `output`: a note of `value` with keys and blinding from `seed`; an input
//! sits in tree `seed`.

use orbinum_air::transfer::{InputNote, OutputNote, Shape, TransferWitness};
use orbinum_primitives::merkle::{PathStep, TREE_DEPTH};
use orbinum_primitives::{note, Hasher};

use crate::support::digest;

fn path(seed: u32, index: u32) -> Vec<PathStep> {
    (0..TREE_DEPTH)
        .map(|l| PathStep {
            sibling: digest(seed + l as u32),
            right: (index >> l) & 1 == 1,
        })
        .collect()
}

fn input(value: u128, seed: u32) -> InputNote {
    InputNote {
        value,
        sk: digest(seed),
        blinding: digest(seed + 1),
        path: path(1000 * seed, seed),
        tree: seed,
    }
}

fn output(value: u128, seed: u32) -> OutputNote {
    OutputNote {
        value,
        owner: note::owner(&Hasher::new(), &digest(seed)),
        blinding: digest(seed + 1),
    }
}

pub fn witness(shape: Shape, ins: &[u128], outs: &[u128], fee: u128) -> TransferWitness {
    let n = shape.notes();
    let at = |v: &[u128], k: usize| v.get(k).copied().unwrap_or(0);
    TransferWitness {
        inputs: (0..n)
            .map(|i| input(at(ins, i), 10 * (i as u32 + 1)))
            .collect(),
        outputs: (0..n)
            .map(|j| output(at(outs, j), 500 + 10 * j as u32))
            .collect(),
        asset: 0,
        fee,
        memo_hash: [0x5a; 32],
    }
}
